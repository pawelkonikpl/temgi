//! Login, session lookup and logout: the OIDC client side of Temgi (a port of agent-factory's BFF).

use std::sync::Arc;

use chrono::{DateTime, Duration, Utc};

use super::auth_crypto::{code_challenge_s256, random_token, sanitize_return_to};
use crate::domain::{
    AuthError, Clock, CurrentUser, DEFAULT_ADMIN_ROLE, IdentityProvider, LoginTransaction, Session,
    SessionStore, TokenVerifier, constant_time_eq,
};

/// How long sessions and logins live. Defaults mirror the Keycloak realm's SSO limits.
#[derive(Debug, Clone, Copy)]
pub struct SessionPolicy {
    pub idle: Duration,
    pub absolute: Duration,
    pub login: Duration,
}

impl Default for SessionPolicy {
    fn default() -> Self {
        Self {
            idle: Duration::minutes(30),
            absolute: Duration::hours(8),
            login: Duration::minutes(10),
        }
    }
}

/// Query parameters of the authorization response.
#[derive(Debug, Default)]
pub struct CallbackParams {
    pub code: Option<String>,
    pub state: Option<String>,
    pub iss: Option<String>,
    pub error: Option<String>,
}

/// A finished login: the new session id and where to send the browser.
#[derive(Debug)]
pub struct LoginResult {
    pub session_id: String,
    pub return_to: String,
}

#[derive(Clone)]
pub struct AuthService {
    provider: Arc<dyn IdentityProvider>,
    verifier: Arc<dyn TokenVerifier>,
    store: Arc<dyn SessionStore>,
    clock: Arc<dyn Clock>,
    policy: SessionPolicy,
    admin_role: String,
}

impl AuthService {
    pub fn new(
        provider: Arc<dyn IdentityProvider>,
        verifier: Arc<dyn TokenVerifier>,
        store: Arc<dyn SessionStore>,
        clock: Arc<dyn Clock>,
        policy: SessionPolicy,
    ) -> Self {
        Self {
            provider,
            verifier,
            store,
            clock,
            policy,
            admin_role: DEFAULT_ADMIN_ROLE.into(),
        }
    }

    /// The realm role that makes a user an admin (`ADMIN_ROLE`); `admin` by default.
    pub fn with_admin_role(mut self, role: impl Into<String>) -> Self {
        self.admin_role = role.into();
        self
    }

    /// Creates a login transaction. Returns `(login_id, authorization_url)`.
    pub async fn start_login(
        &self,
        return_to: Option<&str>,
    ) -> Result<(String, String), AuthError> {
        let login = LoginTransaction {
            state: random_token(),
            nonce: random_token(),
            code_verifier: random_token(),
            return_to: sanitize_return_to(return_to),
            created_at: self.clock.now(),
        };
        let url = self
            .provider
            .authorization_url(
                &login.state,
                &login.nonce,
                &code_challenge_s256(&login.code_verifier),
            )
            .await?;
        self.prune();
        let login_id = random_token();
        self.store.insert_login(&login_id, login);
        Ok((login_id, url))
    }

    /// Completes the login started under `login_id`; every failure is `LoginFailed`
    /// (or `ProviderUnavailable`), and the login can't be used again either way.
    pub async fn finish_login(
        &self,
        login_id: Option<&str>,
        params: CallbackParams,
    ) -> Result<LoginResult, AuthError> {
        let login = login_id
            .and_then(|id| self.store.take_login(id))
            .ok_or(AuthError::LoginFailed("no_login"))?;
        if self.clock.now() - login.created_at > self.policy.login {
            return Err(AuthError::LoginFailed("login_expired"));
        }
        if !params
            .state
            .as_deref()
            .is_some_and(|s| constant_time_eq(s, &login.state))
        {
            return Err(AuthError::LoginFailed("state_mismatch"));
        }
        if params.error.is_some() {
            return Err(AuthError::LoginFailed("access_denied"));
        }
        if !self
            .provider
            .is_expected_issuer(params.iss.as_deref())
            .await?
        {
            return Err(AuthError::LoginFailed("issuer_mismatch"));
        }
        let code = params.code.ok_or(AuthError::LoginFailed("no_code"))?;
        let tokens = self
            .provider
            .exchange_code(&code, &login.code_verifier)
            .await?;
        let claims = self
            .provider
            .validate_id_token(&tokens.id_token, &login.nonce)
            .await?;
        let now = self.clock.now();
        let session_id = random_token();
        self.store.insert_session(
            &session_id,
            Session {
                user: CurrentUser::from_claims(claims, &self.admin_role),
                id_token: tokens.id_token,
                refresh_token: tokens.refresh_token,
                created_at: now,
                last_seen_at: now,
            },
        );
        Ok(LoginResult {
            session_id,
            return_to: login.return_to,
        })
    }

    /// The user of a live session; an expired one is removed. Each hit counts as activity.
    pub fn session_user(&self, session_id: &str) -> Option<CurrentUser> {
        let session = self.store.session(session_id)?;
        let now = self.clock.now();
        if !self.is_live(&session, now) {
            self.store.remove_session(session_id);
            return None;
        }
        self.store.touch_session(session_id, now);
        Some(session.user)
    }

    /// The user of a valid `Authorization: Bearer` access token.
    pub async fn bearer_user(&self, token: &str) -> Result<CurrentUser, AuthError> {
        let claims = self.verifier.verify_access_token(token).await?;
        Ok(CurrentUser::from_claims(claims, &self.admin_role))
    }

    /// Ends the session and returns where the browser goes next (the provider's logout page
    /// or `/`). Revocation failures are logged, not returned: the local session is gone anyway.
    pub async fn logout(&self, session_id: Option<&str>) -> String {
        let Some(session) = session_id.and_then(|id| self.store.remove_session(id)) else {
            return "/".into();
        };
        if let Some(refresh) = &session.refresh_token
            && let Err(e) = self.provider.revoke_refresh_token(refresh).await
        {
            tracing::warn!(error = %e, "could not revoke the refresh token");
        }
        match self.provider.end_session_url(&session.id_token).await {
            Ok(Some(url)) => url,
            Ok(None) => "/".into(),
            Err(e) => {
                tracing::warn!(error = %e, "no end-session URL");
                "/".into()
            }
        }
    }

    fn is_live(&self, session: &Session, now: DateTime<Utc>) -> bool {
        now - session.last_seen_at < self.policy.idle
            && now - session.created_at < self.policy.absolute
    }

    fn prune(&self) {
        let now = self.clock.now();
        let login_ttl = self.policy.login;
        self.store.retain(&|s| self.is_live(s, now), &|l| {
            now - l.created_at <= login_ttl
        });
    }
}
