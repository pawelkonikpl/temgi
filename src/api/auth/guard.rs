//! The guard in front of every protected route: finds the user from a Bearer token or the
//! session cookie, refuses cross-site requests that ride on the cookie, and stores the user in
//! the request's extensions (`Extension<CurrentUser>` in handlers, `Parts` in MCP tools).

use axum::{
    Json,
    extract::{Request, State},
    http::{HeaderMap, HeaderValue, Method, StatusCode, header},
    middleware::Next,
    response::{IntoResponse, Response},
};
use serde_json::json;

use super::{AuthState, cookies};
use crate::domain::AuthError;

const CSRF_HEADER: &str = "x-csrf";

pub async fn require_user(State(auth): State<AuthState>, mut req: Request, next: Next) -> Response {
    let user = match bearer(req.headers()) {
        Some(token) => auth.service.bearer_user(token).await,
        None => {
            let id = cookies::read(req.headers(), auth.cookies.session_name());
            match id.and_then(|id| auth.service.session_user(&id)) {
                Some(user) => check_same_origin(&auth, req.method(), req.headers()).map(|()| user),
                None => Err(AuthError::NotAuthenticated),
            }
        }
    };
    match user {
        Ok(user) => {
            req.extensions_mut().insert(user);
            next.run(req).await
        }
        Err(e) => refusal(&auth, &e),
    }
}

fn bearer(headers: &HeaderMap) -> Option<&str> {
    let value = headers.get(header::AUTHORIZATION)?.to_str().ok()?;
    let (scheme, token) = value.split_once(' ')?;
    scheme
        .eq_ignore_ascii_case("bearer")
        .then_some(token.trim())
}

/// A cookie rides along with any request the browser makes, so a cookie-authenticated
/// request must prove it comes from our own page (CORS-based CSRF defense, as in the BFF):
/// state-changing requests carry `X-CSRF: 1`, which another origin can't add without a
/// preflight we never answer; WebSocket upgrades (no custom headers) must carry our Origin.
fn check_same_origin(
    auth: &AuthState,
    method: &Method,
    headers: &HeaderMap,
) -> Result<(), AuthError> {
    let origin = headers.get(header::ORIGIN).and_then(|v| v.to_str().ok());
    if origin.is_some_and(|o| o != auth.app_origin) {
        return Err(AuthError::Forbidden(format!(
            "unexpected Origin {}",
            origin.unwrap_or_default()
        )));
    }
    let fetch_site = headers.get("sec-fetch-site").and_then(|v| v.to_str().ok());
    if fetch_site.is_some_and(|s| s != "same-origin") {
        return Err(AuthError::Forbidden("cross-site request".into()));
    }
    if is_websocket_upgrade(headers) {
        return match origin {
            Some(_) => Ok(()),
            None => Err(AuthError::Forbidden(
                "WebSocket upgrade without Origin".into(),
            )),
        };
    }
    let safe = matches!(*method, Method::GET | Method::HEAD | Method::OPTIONS);
    if !safe && headers.get(CSRF_HEADER).is_none_or(|v| v != "1") {
        return Err(AuthError::Forbidden("missing X-CSRF header".into()));
    }
    Ok(())
}

fn is_websocket_upgrade(headers: &HeaderMap) -> bool {
    headers
        .get(header::UPGRADE)
        .and_then(|v| v.to_str().ok())
        .is_some_and(|v| v.eq_ignore_ascii_case("websocket"))
}

/// 401, 403 or 503 with a JSON body; 401s point MCP clients at the resource metadata.
pub fn refusal(auth: &AuthState, e: &AuthError) -> Response {
    let status = match e {
        AuthError::NotAuthenticated | AuthError::LoginFailed(_) => StatusCode::UNAUTHORIZED,
        AuthError::Forbidden(_) => StatusCode::FORBIDDEN,
        AuthError::ProviderUnavailable(_) => StatusCode::SERVICE_UNAVAILABLE,
    };
    let message = match e {
        AuthError::ProviderUnavailable(_) => "identity provider unavailable".to_string(),
        other => other.to_string(),
    };
    let mut response = (status, Json(json!({ "error": message }))).into_response();
    if status == StatusCode::UNAUTHORIZED {
        let challenge = format!(
            "Bearer resource_metadata=\"{}\"",
            auth.resource_metadata_url()
        );
        if let Ok(v) = HeaderValue::from_str(&challenge) {
            response.headers_mut().insert(header::WWW_AUTHENTICATE, v);
        }
    }
    response
}
