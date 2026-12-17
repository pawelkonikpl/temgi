use anyhow::Context;

use crate::config_speech::SpeechOptions;
use crate::config_turn::TurnConfig;
use crate::domain::DEFAULT_ADMIN_ROLE;
use crate::infra::keycloak::DirectorySettings;
use crate::infra::oidc::OidcSettings;

/// Runtime configuration read from environment variables.
pub struct Config {
    pub database_url: String,
    pub port: u16,
    /// Hosts accepted by the MCP endpoint (DNS rebinding protection).
    pub mcp_allowed_hosts: Vec<String>,
    /// Directory with the built web UI (`web/dist`, see web/README), served at `/`.
    pub web_dir: String,
    /// STUN/TURN URLs for calls (`ICE_SERVERS`, comma-separated).
    pub ice_servers: Vec<String>,
    pub auth: AuthConfig,
    pub speech: SpeechOptions,
    /// Embedded TURN server; `None` when `TURN_SECRET`/`TURN_PUBLIC_IP` are unset.
    pub turn: Option<TurnConfig>,
}

/// Login through an OpenID Connect provider (Keycloak).
pub struct AuthConfig {
    pub oidc: OidcSettings,
    /// Origin of the web UI (`APP_ORIGIN`), e.g. `http://localhost:3000`.
    pub app_origin: String,
    /// `Secure` cookies (`COOKIE_SECURE`, default true; false only for http://localhost).
    pub cookie_secure: bool,
    /// Realm role of admins (`ADMIN_ROLE`, default `admin`).
    pub admin_role: String,
    /// Service account for the admin panel's group and user search
    /// (`KEYCLOAK_ADMIN_CLIENT_ID`/`_SECRET`); `None` when not set.
    pub directory: Option<DirectorySettings>,
}

const DEFAULT_ICE_SERVERS: &str = "stun:stun.l.google.com:19302";

fn list_var(name: &str, default: &str) -> Vec<String> {
    std::env::var(name)
        .unwrap_or_else(|_| default.into())
        .split(',')
        .map(|h| h.trim().to_string())
        .filter(|h| !h.is_empty())
        .collect()
}

fn required(name: &str) -> anyhow::Result<String> {
    std::env::var(name)
        .ok()
        .map(|v| v.trim().to_string())
        .filter(|v| !v.is_empty())
        .with_context(|| format!("{name} must be set"))
}

fn optional(name: &str) -> Option<String> {
    std::env::var(name)
        .ok()
        .map(|v| v.trim().to_string())
        .filter(|v| !v.is_empty())
}

impl AuthConfig {
    pub fn from_env() -> anyhow::Result<Self> {
        let app_origin = required("APP_ORIGIN")?.trim_end_matches('/').to_string();
        let cookie_secure = match optional("COOKIE_SECURE").as_deref() {
            None | Some("true") => true,
            Some("false") => false,
            Some(other) => anyhow::bail!("COOKIE_SECURE must be true or false, not {other:?}"),
        };
        let oidc = OidcSettings {
            issuer: required("OIDC_ISSUER")?,
            internal_url: optional("OIDC_INTERNAL_URL"),
            client_id: required("OIDC_CLIENT_ID")?,
            client_secret: required("OIDC_CLIENT_SECRET")?,
            audience: optional("OIDC_AUDIENCE").unwrap_or_else(|| "temgi".into()),
            redirect_uri: format!("{app_origin}/auth/callback"),
            post_logout_redirect_uri: format!("{app_origin}/"),
        };
        let directory = directory_settings(&oidc)?;
        Ok(Self {
            oidc,
            app_origin,
            cookie_secure,
            admin_role: optional("ADMIN_ROLE").unwrap_or_else(|| DEFAULT_ADMIN_ROLE.into()),
            directory,
        })
    }
}

/// Both `KEYCLOAK_ADMIN_CLIENT_ID` and `_SECRET`, or neither. The realm is reached where
/// the OIDC client reaches it (`OIDC_INTERNAL_URL`, else `OIDC_ISSUER`).
fn directory_settings(oidc: &OidcSettings) -> anyhow::Result<Option<DirectorySettings>> {
    match (
        optional("KEYCLOAK_ADMIN_CLIENT_ID"),
        optional("KEYCLOAK_ADMIN_CLIENT_SECRET"),
    ) {
        (None, None) => Ok(None),
        (Some(client_id), Some(client_secret)) => Ok(Some(DirectorySettings {
            realm_url: oidc
                .internal_url
                .clone()
                .unwrap_or_else(|| oidc.issuer.clone())
                .trim_end_matches('/')
                .to_string(),
            client_id,
            client_secret,
        })),
        _ => anyhow::bail!(
            "set both KEYCLOAK_ADMIN_CLIENT_ID and KEYCLOAK_ADMIN_CLIENT_SECRET, or neither"
        ),
    }
}

impl Config {
    pub fn from_env() -> anyhow::Result<Self> {
        let database_url = required("DATABASE_URL")?;
        let port = std::env::var("PORT")
            .ok()
            .map(|p| p.parse())
            .transpose()?
            .unwrap_or(3000);
        let mcp_allowed_hosts = list_var("MCP_ALLOWED_HOSTS", "localhost,127.0.0.1,::1");
        let ice_servers = list_var("ICE_SERVERS", DEFAULT_ICE_SERVERS);
        let web_dir = std::env::var("WEB_DIR").unwrap_or_else(|_| "web/dist".into());
        Ok(Self {
            database_url,
            port,
            mcp_allowed_hosts,
            web_dir,
            ice_servers,
            auth: AuthConfig::from_env()?,
            speech: SpeechOptions::from_env()?,
            turn: TurnConfig::from_env()?,
        })
    }
}
