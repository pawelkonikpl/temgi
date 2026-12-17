//! Keycloak Admin REST API, read-only, through a service account (client credentials):
//! the group and user search behind the admin panel's access-rule picker.

mod admin_api;

pub use admin_api::KeycloakDirectory;

/// The service account Temgi signs in with, and where the realm is.
#[derive(Debug, Clone)]
pub struct DirectorySettings {
    /// Realm URL Temgi itself reaches, e.g. `http://keycloak:8080/realms/temgi`.
    pub realm_url: String,
    pub client_id: String,
    pub client_secret: String,
}

impl DirectorySettings {
    pub fn token_url(&self) -> String {
        format!("{}/protocol/openid-connect/token", self.realm_url)
    }

    /// `http://host/realms/temgi` → `http://host/admin/realms/temgi`.
    pub fn admin_url(&self) -> Option<String> {
        let (base, realm) = self.realm_url.rsplit_once("/realms/")?;
        Some(format!("{base}/admin/realms/{realm}"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn admin_url_sits_next_to_the_realm() {
        let s = DirectorySettings {
            realm_url: "http://keycloak:8080/realms/temgi".into(),
            client_id: "c".into(),
            client_secret: "s".into(),
        };
        assert_eq!(
            s.admin_url().as_deref(),
            Some("http://keycloak:8080/admin/realms/temgi")
        );
        assert_eq!(
            s.token_url(),
            "http://keycloak:8080/realms/temgi/protocol/openid-connect/token"
        );
    }
}
