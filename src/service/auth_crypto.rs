//! Random tokens, PKCE and the `return_to` check of the login flow.

use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use sha2::{Digest, Sha256};

const DEFAULT_RETURN_TO: &str = "/";

/// 32 random bytes, base64url: session ids, `state`, `nonce` and the PKCE verifier.
pub fn random_token() -> String {
    let mut bytes = [0u8; 32];
    getrandom::fill(&mut bytes).expect("the OS random source is available");
    URL_SAFE_NO_PAD.encode(bytes)
}

/// RFC 7636 S256: base64url(SHA-256(verifier)).
pub fn code_challenge_s256(verifier: &str) -> String {
    URL_SAFE_NO_PAD.encode(Sha256::digest(verifier.as_bytes()))
}

/// Accepts only a path on our own origin, so login is never an open redirector.
/// Browsers drop tabs and newlines and read `\` as `/`, so those are refused too.
pub fn sanitize_return_to(value: Option<&str>) -> String {
    let Some(value) = value else {
        return DEFAULT_RETURN_TO.into();
    };
    let safe = value.starts_with('/')
        && !value.starts_with("//")
        && !value.contains('\\')
        && !value.chars().any(|c| c <= ' ' || c == '\u{7f}');
    if safe {
        value.to_string()
    } else {
        DEFAULT_RETURN_TO.into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn return_to_keeps_own_paths() {
        assert_eq!(
            sanitize_return_to(Some("/#/boards/default")),
            "/#/boards/default"
        );
        assert_eq!(sanitize_return_to(Some("/")), "/");
    }

    #[test]
    fn return_to_refuses_other_origins() {
        for bad in [
            "//evil.example",
            "https://evil.example",
            "/\\evil.example",
            "/\t/evil.example",
            "evil",
            "",
        ] {
            assert_eq!(sanitize_return_to(Some(bad)), "/", "{bad:?}");
        }
        assert_eq!(sanitize_return_to(None), "/");
    }

    #[test]
    fn pkce_matches_rfc_7636_example() {
        let verifier = "dBjftJeZ4CVP-mB92K27uhbUJU1p1r_wW1gFWFOEjXk";
        assert_eq!(
            code_challenge_s256(verifier),
            "E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM"
        );
    }

    #[test]
    fn tokens_are_random_and_url_safe() {
        let (a, b) = (random_token(), random_token());
        assert_ne!(a, b);
        assert_eq!(a.len(), 43);
        assert!(
            a.chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
        );
    }
}
