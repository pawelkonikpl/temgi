//! The session and login cookies, as in agent-factory's BFF.

use axum::http::{HeaderMap, HeaderValue, header};

/// Session cookie lifetime: the absolute session limit (the server enforces idle expiry).
const SESSION_MAX_AGE_SECONDS: i64 = 8 * 60 * 60;
const LOGIN_MAX_AGE_SECONDS: i64 = 10 * 60;

#[derive(Debug, Clone)]
pub struct CookieSettings {
    /// `Secure` cookies; off only for plain-HTTP development on localhost.
    pub secure: bool,
}

impl CookieSettings {
    /// `__Host-` makes browsers refuse the cookie unless it is Secure, on `/`, without Domain.
    /// Such cookies must be Secure, so plain HTTP falls back to a bare name.
    pub fn session_name(&self) -> &'static str {
        if self.secure {
            "__Host-temgi-session"
        } else {
            "temgi-session"
        }
    }

    pub fn login_name(&self) -> &'static str {
        if self.secure {
            "__Host-temgi-login"
        } else {
            "temgi-login"
        }
    }

    /// `SameSite=Strict`: the browser never attaches the session to cross-site requests.
    pub fn session(&self, value: &str) -> HeaderValue {
        self.build(
            self.session_name(),
            value,
            SESSION_MAX_AGE_SECONDS,
            "Strict",
        )
    }

    pub fn clear_session(&self) -> HeaderValue {
        self.build(self.session_name(), "", 0, "Strict")
    }

    /// `SameSite=Lax`, not Strict: the callback is a top-level navigation coming from
    /// Keycloak's site, and Strict cookies are left out of it.
    pub fn login(&self, value: &str) -> HeaderValue {
        self.build(self.login_name(), value, LOGIN_MAX_AGE_SECONDS, "Lax")
    }

    pub fn clear_login(&self) -> HeaderValue {
        self.build(self.login_name(), "", 0, "Lax")
    }

    fn build(&self, name: &str, value: &str, max_age: i64, same_site: &str) -> HeaderValue {
        let secure = if self.secure { "; Secure" } else { "" };
        let cookie = format!(
            "{name}={value}; Path=/; Max-Age={max_age}; HttpOnly; SameSite={same_site}{secure}"
        );
        HeaderValue::from_str(&cookie).expect("cookie values are base64url tokens")
    }
}

/// The value of cookie `name` in the request's `Cookie` headers.
pub fn read(headers: &HeaderMap, name: &str) -> Option<String> {
    headers
        .get_all(header::COOKIE)
        .iter()
        .filter_map(|v| v.to_str().ok())
        .flat_map(|v| v.split(';'))
        .filter_map(|pair| pair.trim().split_once('='))
        .find(|(k, _)| *k == name)
        .map(|(_, v)| v.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_one_cookie_among_many() {
        let mut headers = HeaderMap::new();
        headers.insert(
            header::COOKIE,
            HeaderValue::from_static("a=1; temgi-session=abc; b=2"),
        );
        assert_eq!(read(&headers, "temgi-session").as_deref(), Some("abc"));
        assert_eq!(read(&headers, "temgi-login"), None);
    }

    #[test]
    fn secure_cookies_use_the_host_prefix() {
        let c = CookieSettings { secure: true };
        let v = c.session("x");
        let v = v.to_str().unwrap();
        assert!(v.starts_with("__Host-temgi-session=x;"));
        assert!(v.contains("HttpOnly") && v.contains("SameSite=Strict") && v.contains("Secure"));
        let plain = CookieSettings { secure: false }.login("y");
        assert!(plain.to_str().unwrap().starts_with("temgi-login=y;"));
        assert!(!plain.to_str().unwrap().contains("Secure"));
    }
}
