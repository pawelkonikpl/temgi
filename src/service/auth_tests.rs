//! Use-case tests of `AuthService` with a fake provider and clock (A11, A18, A19 of the plan).

use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use chrono::{DateTime, Duration, TimeZone, Utc};

use super::auth::{AuthService, CallbackParams, SessionPolicy};
use crate::domain::{AuthError, Clock, IdentityClaims, IdentityProvider, TokenSet, TokenVerifier};
use crate::infra::memory::MemorySessions;

struct FakeClock(Mutex<DateTime<Utc>>);

impl FakeClock {
    fn advance(&self, by: Duration) {
        *self.0.lock().unwrap() += by;
    }
}

impl Clock for FakeClock {
    fn now(&self) -> DateTime<Utc> {
        *self.0.lock().unwrap()
    }
}

/// Echoes `state` and `nonce` back through the URL and the ID token, like a real provider.
#[derive(Default)]
struct FakeProvider {
    nonce: Mutex<String>,
}

#[async_trait]
impl IdentityProvider for FakeProvider {
    async fn authorization_url(
        &self,
        state: &str,
        nonce: &str,
        _: &str,
    ) -> Result<String, AuthError> {
        *self.nonce.lock().unwrap() = nonce.to_string();
        Ok(format!("https://kc.example/auth?state={state}"))
    }
    async fn is_expected_issuer(&self, iss: Option<&str>) -> Result<bool, AuthError> {
        Ok(iss == Some("https://kc.example"))
    }
    async fn exchange_code(&self, code: &str, _: &str) -> Result<TokenSet, AuthError> {
        if code != "good" {
            return Err(AuthError::LoginFailed("token_error"));
        }
        Ok(TokenSet {
            id_token: "id".into(),
            refresh_token: None,
        })
    }
    async fn validate_id_token(&self, _: &str, nonce: &str) -> Result<IdentityClaims, AuthError> {
        assert_eq!(nonce, *self.nonce.lock().unwrap());
        Ok(IdentityClaims {
            sub: "u1".into(),
            name: Some("Ala".into()),
            preferred_username: Some("ala".into()),
            ..Default::default()
        })
    }
    async fn end_session_url(&self, _: &str) -> Result<Option<String>, AuthError> {
        Ok(Some("https://kc.example/logout".into()))
    }
    async fn revoke_refresh_token(&self, _: &str) -> Result<(), AuthError> {
        Ok(())
    }
}

#[async_trait]
impl TokenVerifier for FakeProvider {
    async fn verify_access_token(&self, _: &str) -> Result<IdentityClaims, AuthError> {
        Err(AuthError::NotAuthenticated)
    }
}

fn service() -> (AuthService, Arc<FakeClock>) {
    let clock = Arc::new(FakeClock(Mutex::new(
        Utc.with_ymd_and_hms(2026, 12, 15, 9, 0, 0).unwrap(),
    )));
    let provider = Arc::new(FakeProvider::default());
    let svc = AuthService::new(
        provider.clone(),
        provider,
        Arc::new(MemorySessions::new()),
        clock.clone(),
        SessionPolicy::default(),
    );
    (svc, clock)
}

async fn begin(svc: &AuthService) -> (String, String) {
    let (login_id, url) = svc.start_login(Some("/#/boards/x")).await.unwrap();
    let state = url.split("state=").nth(1).unwrap().to_string();
    (login_id, state)
}

fn params(state: &str, code: &str) -> CallbackParams {
    CallbackParams {
        code: Some(code.into()),
        state: Some(state.into()),
        iss: Some("https://kc.example".into()),
        error: None,
    }
}

#[tokio::test]
async fn login_creates_a_session_and_returns_to_the_page() {
    let (svc, _) = service();
    let (login_id, state) = begin(&svc).await;
    let done = svc
        .finish_login(Some(&login_id), params(&state, "good"))
        .await
        .unwrap();
    assert_eq!(done.return_to, "/#/boards/x");
    let user = svc.session_user(&done.session_id).unwrap();
    assert_eq!((user.id.as_str(), user.name.as_str()), ("u1", "Ala"));
}

#[tokio::test]
async fn wrong_state_wrong_issuer_and_reuse_fail() {
    let (svc, _) = service();
    let (login_id, state) = begin(&svc).await;
    let err = svc
        .finish_login(Some(&login_id), params("forged", "good"))
        .await
        .unwrap_err();
    assert_eq!(err, AuthError::LoginFailed("state_mismatch"));
    // The login was used up by the failed attempt.
    let err = svc
        .finish_login(Some(&login_id), params(&state, "good"))
        .await
        .unwrap_err();
    assert_eq!(err, AuthError::LoginFailed("no_login"));

    let (login_id, state) = begin(&svc).await;
    let mut p = params(&state, "good");
    p.iss = Some("https://evil.example".into());
    let err = svc.finish_login(Some(&login_id), p).await.unwrap_err();
    assert_eq!(err, AuthError::LoginFailed("issuer_mismatch"));
}

#[tokio::test]
async fn login_expires_after_ten_minutes() {
    let (svc, clock) = service();
    let (login_id, state) = begin(&svc).await;
    clock.advance(Duration::minutes(11));
    let err = svc
        .finish_login(Some(&login_id), params(&state, "good"))
        .await
        .unwrap_err();
    assert_eq!(err, AuthError::LoginFailed("login_expired"));
}

#[tokio::test]
async fn session_expires_after_idle_and_absolute_limits() {
    let (svc, clock) = service();
    let (login_id, state) = begin(&svc).await;
    let sid = svc
        .finish_login(Some(&login_id), params(&state, "good"))
        .await
        .unwrap()
        .session_id;
    // Activity every 29 minutes keeps it alive until the 8-hour limit.
    for _ in 0..16 {
        clock.advance(Duration::minutes(29));
        assert!(svc.session_user(&sid).is_some());
    }
    clock.advance(Duration::minutes(29));
    assert!(svc.session_user(&sid).is_none(), "8 h absolute limit");

    let (login_id, state) = begin(&svc).await;
    let sid = svc
        .finish_login(Some(&login_id), params(&state, "good"))
        .await
        .unwrap()
        .session_id;
    clock.advance(Duration::minutes(31));
    assert!(svc.session_user(&sid).is_none(), "30 min idle limit");
}

#[tokio::test]
async fn logout_removes_the_session() {
    let (svc, _) = service();
    let (login_id, state) = begin(&svc).await;
    let sid = svc
        .finish_login(Some(&login_id), params(&state, "good"))
        .await
        .unwrap()
        .session_id;
    assert_eq!(svc.logout(Some(&sid)).await, "https://kc.example/logout");
    assert!(svc.session_user(&sid).is_none());
    assert_eq!(svc.logout(Some(&sid)).await, "/");
}
