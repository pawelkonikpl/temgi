//! `/auth/*` and the protected resource metadata: the public routes of the login flow.

use axum::{
    Extension, Json, Router,
    extract::{Query, State},
    http::{HeaderMap, StatusCode, header},
    middleware::from_fn_with_state,
    response::{IntoResponse, Redirect, Response},
    routing::{get, post},
};
use serde::Deserialize;
use serde_json::json;

use super::guard::{refusal, require_user};
use super::{AuthState, cookies};
use crate::domain::{AuthError, CurrentUser};
use crate::service::CallbackParams;

pub fn router(auth: AuthState) -> Router {
    let me = Router::new()
        .route("/auth/me", get(me))
        .layer(from_fn_with_state(auth.clone(), require_user));
    Router::new()
        .route("/auth/login", get(login))
        .route("/auth/callback", get(callback))
        .route("/auth/logout", post(logout))
        .route(
            "/.well-known/oauth-protected-resource",
            get(resource_metadata),
        )
        .merge(me)
        .with_state(auth)
}

#[derive(Deserialize)]
struct LoginQuery {
    return_to: Option<String>,
}

async fn login(State(auth): State<AuthState>, Query(q): Query<LoginQuery>) -> Response {
    match auth.service.start_login(q.return_to.as_deref()).await {
        Ok((login_id, url)) => {
            let mut response = Redirect::to(&url).into_response();
            response
                .headers_mut()
                .append(header::SET_COOKIE, auth.cookies.login(&login_id));
            response
        }
        Err(e) => refusal(&auth, &e),
    }
}

#[derive(Deserialize)]
struct CallbackQuery {
    code: Option<String>,
    state: Option<String>,
    iss: Option<String>,
    error: Option<String>,
}

async fn callback(
    State(auth): State<AuthState>,
    headers: HeaderMap,
    Query(q): Query<CallbackQuery>,
) -> Response {
    let login_id = cookies::read(&headers, auth.cookies.login_name());
    let params = CallbackParams {
        code: q.code,
        state: q.state,
        iss: q.iss,
        error: q.error,
    };
    let result = auth.service.finish_login(login_id.as_deref(), params).await;
    let mut response = match &result {
        Ok(done) => Redirect::to(&done.return_to).into_response(),
        Err(AuthError::LoginFailed(code)) => {
            tracing::info!(code, "login failed");
            Redirect::to(&format!("/?login_error={code}")).into_response()
        }
        Err(e) => return refusal(&auth, e),
    };
    let h = response.headers_mut();
    h.append(header::SET_COOKIE, auth.cookies.clear_login());
    if let Ok(done) = result {
        h.append(header::SET_COOKIE, auth.cookies.session(&done.session_id));
    }
    response
}

async fn me(Extension(user): Extension<CurrentUser>) -> Json<CurrentUser> {
    Json(user)
}

/// Needs `X-CSRF: 1`, so another site can't sign the user out.
async fn logout(State(auth): State<AuthState>, headers: HeaderMap) -> Response {
    if headers.get("x-csrf").is_none_or(|v| v != "1") {
        return refusal(&auth, &AuthError::Forbidden("missing X-CSRF header".into()));
    }
    let id = cookies::read(&headers, auth.cookies.session_name());
    let logout_url = auth.service.logout(id.as_deref()).await;
    let mut response = (StatusCode::OK, Json(json!({ "logout_url": logout_url }))).into_response();
    response
        .headers_mut()
        .append(header::SET_COOKIE, auth.cookies.clear_session());
    response
}

/// RFC 9728: tells OAuth-capable MCP clients which authorization server issues our tokens.
async fn resource_metadata(State(auth): State<AuthState>) -> Json<serde_json::Value> {
    Json(json!({
        "resource": auth.app_origin,
        "authorization_servers": [auth.issuer],
        "bearer_methods_supported": ["header"],
    }))
}
