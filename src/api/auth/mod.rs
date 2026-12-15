//! Authentication at the HTTP edge: the `/auth/*` routes, cookies and the guard that puts the
//! signed-in `CurrentUser` into every protected request (REST, WebSockets and MCP).

mod cookies;
mod guard;
mod routes;

pub use cookies::CookieSettings;
pub use guard::require_user;
pub use routes::router;

use crate::service::AuthService;

/// Everything the HTTP side of authentication needs, cloned into each request.
#[derive(Clone)]
pub struct AuthState {
    pub service: AuthService,
    pub cookies: CookieSettings,
    /// Origin of the web UI, e.g. `http://localhost:3000`; requests from other origins
    /// authenticated by cookie are refused.
    pub app_origin: String,
    /// The provider's public issuer URL, advertised in the protected resource metadata.
    pub issuer: String,
}

impl AuthState {
    /// RFC 9728 metadata URL, sent in `WWW-Authenticate` on 401s.
    pub fn resource_metadata_url(&self) -> String {
        format!("{}/.well-known/oauth-protected-resource", self.app_origin)
    }
}
