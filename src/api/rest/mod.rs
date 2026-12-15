//! REST API built on axum.

mod boards;
mod call_ws;
mod calls;
mod chat;
mod error;
mod tasks;

use axum::{
    Router,
    routing::{get, post, put},
};

use crate::service::Services;

pub fn router(services: Services) -> Router {
    Router::new()
        .route("/health", get(|| async { "ok" }))
        .route("/boards", get(boards::list).post(boards::create))
        .route("/boards/{slug}", get(boards::get).patch(boards::update))
        .route("/boards/{slug}/columns", put(boards::replace_columns))
        .route("/tasks", get(tasks::list).post(tasks::create))
        .route("/tasks/{key}", get(tasks::get).patch(tasks::update))
        .route("/tasks/{key}/pins", post(chat::pin))
        .route("/tasks/{key}/context", get(tasks::context))
        .route(
            "/channels",
            get(chat::list_channels).post(chat::create_channel),
        )
        .route("/channels/{name}/call", get(calls::participants))
        .route("/channels/{name}/call/ws", get(call_ws::upgrade))
        .route("/calls", get(calls::active))
        .route("/call-config", get(calls::config))
        .route(
            "/channels/{name}/messages",
            get(chat::list_messages).post(chat::post_message),
        )
        .with_state(services)
}
