//! Who is calling: the signed-in user, taken from Keycloak's tokens, never from the request body.

use chrono::{DateTime, Utc};
use serde::Serialize;
use thiserror::Error;

/// Longest display name kept, in characters (the same limit as huddle participants).
pub const MAX_USER_NAME: usize = 40;

/// The authenticated user. `id` (Keycloak's `sub`) is the only identifier; `name` is a label.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct CurrentUser {
    pub id: String,
    pub name: String,
    pub username: String,
}

/// The identity claims of an ID or access token.
#[derive(Debug, Clone, Default)]
pub struct IdentityClaims {
    pub sub: String,
    pub name: Option<String>,
    pub preferred_username: Option<String>,
}

impl CurrentUser {
    /// `name` is the `name` claim, else `preferred_username`, else `sub`; trimmed and cut to
    /// `MAX_USER_NAME` characters.
    pub fn from_claims(claims: IdentityClaims) -> Self {
        let username = non_blank(claims.preferred_username).unwrap_or_default();
        let name = non_blank(claims.name)
            .or_else(|| non_blank(Some(username.clone())))
            .unwrap_or_else(|| claims.sub.clone());
        Self {
            id: claims.sub,
            name: name.chars().take(MAX_USER_NAME).collect(),
            username,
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
        }
    }

    #[test]
    fn name_falls_back_to_username_then_sub() {
        assert_eq!(
            CurrentUser::from_claims(claims(Some(" Ala "), Some("ala"))).name,
            "Ala"
        );
        assert_eq!(
            CurrentUser::from_claims(claims(Some(""), Some("zed"))).name,
            "zed"
        );
        assert_eq!(CurrentUser::from_claims(claims(None, None)).name, "sub-1");
    }

    #[test]
    fn long_names_are_cut() {
        let long = "ż".repeat(300);
        let user = CurrentUser::from_claims(claims(Some(&long), None));
        assert_eq!(user.name.chars().count(), MAX_USER_NAME);
    }

    #[test]
    fn constant_time_eq_compares() {
        assert!(constant_time_eq("abc", "abc"));
        assert!(!constant_time_eq("abc", "abd"));
        assert!(!constant_time_eq("abc", "ab"));
    }
}
