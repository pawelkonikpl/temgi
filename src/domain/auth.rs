//! Who is calling: the signed-in user, taken from Keycloak's tokens, never from the request body.

use chrono::{DateTime, Utc};
use serde::Serialize;
use thiserror::Error;

/// Longest display name kept, in characters (the same limit as huddle participants).
pub const MAX_USER_NAME: usize = 40;

/// The authenticated user. `id` (Keycloak's `sub`) is the only identifier; `name` is a label.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct CurrentUser {
    pub id: String,
    pub name: String,
    pub username: String,
    /// Full paths of the user's Keycloak groups (`/developers`), from the token's `groups`.
    /// Never sent to the browser.
    #[serde(skip)]
    pub groups: Vec<String>,
    /// The token's realm roles contain the admin role (`ADMIN_ROLE`, default `admin`).
    pub is_admin: bool,
}

/// The identity claims of an ID or access token.
#[derive(Debug, Clone, Default)]
pub struct IdentityClaims {
    pub sub: String,
    pub name: Option<String>,
    pub preferred_username: Option<String>,
    /// The `groups` claim (group membership mapper, full paths); empty when absent.
    pub groups: Vec<String>,
    /// The `realm_access.roles` claim; empty when absent. Client roles do not count.
    pub roles: Vec<String>,
}

/// The realm role that opens the admin panel unless `ADMIN_ROLE` says otherwise.
pub const DEFAULT_ADMIN_ROLE: &str = "admin";

impl CurrentUser {
    /// `name` is the `name` claim, else `preferred_username`, else `sub`; trimmed and cut to
    /// `MAX_USER_NAME` characters. Admin when the realm roles contain `admin_role` exactly.
    pub fn from_claims(claims: IdentityClaims, admin_role: &str) -> Self {
        let is_admin = claims.roles.iter().any(|r| r == admin_role);
        let username = non_blank(claims.preferred_username).unwrap_or_default();
        let name = non_blank(claims.name)
            .or_else(|| non_blank(Some(username.clone())))
            .unwrap_or_else(|| claims.sub.clone());
        Self {
            id: claims.sub,
            name: name.chars().take(MAX_USER_NAME).collect(),
            username,
            groups: claims.groups,
            is_admin,
        }
    }
}

fn non_blank(value: Option<String>) -> Option<String> {
    value
        .map(|v| v.trim().to_string())
        .filter(|v| !v.is_empty())
}

/// Constant-time comparison, so a wrong `state` or `nonce` leaks nothing through timing.
pub fn constant_time_eq(a: &str, b: &str) -> bool {
    let (a, b) = (a.as_bytes(), b.as_bytes());
    a.len() == b.len() && a.iter().zip(b).fold(0u8, |acc, (x, y)| acc | (x ^ y)) == 0
}

/// A server-side session, found by the random id in the session cookie.
#[derive(Debug, Clone)]
pub struct Session {
    pub user: CurrentUser,
    /// Kept for RP-initiated logout (`id_token_hint`); never sent to the browser.
    pub id_token: String,
    /// Kept only to revoke it on logout.
    pub refresh_token: Option<String>,
    pub created_at: DateTime<Utc>,
    pub last_seen_at: DateTime<Utc>,
}

/// One login in progress, between `/auth/login` and `/auth/callback`.
#[derive(Debug, Clone)]
pub struct LoginTransaction {
    pub state: String,
    pub nonce: String,
    pub code_verifier: String,
    pub return_to: String,
    pub created_at: DateTime<Utc>,
}

/// Tokens returned by the token endpoint.
#[derive(Debug, Clone)]
pub struct TokenSet {
    pub id_token: String,
    pub refresh_token: Option<String>,
}

/// Why a request or a login was refused.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum AuthError {
    #[error("not authenticated")]
    NotAuthenticated,
    #[error("{0}")]
    Forbidden(String),
    /// The login callback failed; the code goes to `/?login_error=<code>`.
    #[error("login failed: {0}")]
    LoginFailed(&'static str),
    #[error("identity provider unavailable")]
    ProviderUnavailable(String),
}

#[cfg(test)]
mod tests {
    use super::*;

    fn claims(name: Option<&str>, username: Option<&str>) -> IdentityClaims {
        IdentityClaims {
            sub: "sub-1".into(),
            name: name.map(Into::into),
            preferred_username: username.map(Into::into),
            ..Default::default()
        }
    }

    #[test]
    fn name_falls_back_to_username_then_sub() {
        assert_eq!(
            CurrentUser::from_claims(claims(Some(" Ala "), Some("ala")), "admin").name,
            "Ala"
        );
        assert_eq!(
            CurrentUser::from_claims(claims(Some(""), Some("zed")), "admin").name,
            "zed"
        );
        assert_eq!(
            CurrentUser::from_claims(claims(None, None), "admin").name,
            "sub-1"
        );
    }

    #[test]
    fn long_names_are_cut() {
        let long = "ż".repeat(300);
        let user = CurrentUser::from_claims(claims(Some(&long), None), "admin");
        assert_eq!(user.name.chars().count(), MAX_USER_NAME);
    }

    #[test]
    fn admin_needs_the_exact_realm_role() {
        let with_roles = |roles: &[&str]| IdentityClaims {
            sub: "s".into(),
            roles: roles.iter().map(|r| r.to_string()).collect(),
            ..Default::default()
        };
        assert!(CurrentUser::from_claims(with_roles(&["user", "admin"]), "admin").is_admin);
        assert!(!CurrentUser::from_claims(with_roles(&["Admin", "temgi-admin"]), "admin").is_admin);
        assert!(!CurrentUser::from_claims(with_roles(&[]), "admin").is_admin);
    }

    #[test]
    fn constant_time_eq_compares() {
        assert!(constant_time_eq("abc", "abc"));
        assert!(!constant_time_eq("abc", "abd"));
        assert!(!constant_time_eq("abc", "ab"));
    }
}
