//! REST API built on axum.

mod admin;
mod boards;
mod call_ws;
mod calls;
mod chat;
mod details;
mod error;
mod presence;
mod presence_ws;
mod sprints;
mod tasks;
mod transcripts;

use axum::{
    Router,
    routing::{get, post, put},
};

use crate::service::Services;

pub fn router(services: Services) -> Router {
    Router::new()
        .route(
            "/admin/boards",
            get(admin::list_boards).post(admin::create_board),
        )
        .route(
            "/admin/boards/{slug}",
            axum::routing::patch(admin::update_board),
        )
        .route("/admin/directory/groups", get(admin::groups))
        .route("/admin/directory/users", get(admin::users))
        .route("/boards", get(boards::list).post(boards::create))
        .route("/boards/{slug}", get(boards::get).patch(boards::update))
        .route("/boards/{slug}/columns", put(boards::replace_columns))
        .route(
            "/boards/{slug}/sprints",
            get(sprints::list).post(sprints::create),
        )
        .route("/sprints", get(sprints::list_all))
        .route("/sprints/{id}", get(sprints::get).patch(sprints::update))
        .route("/tasks", get(tasks::list).post(tasks::create))
        .route("/tasks/{key}", get(tasks::get).patch(tasks::update))
        .route("/tasks/{key}/pins", post(chat::pin))
        .route("/tasks/{key}/context", get(tasks::context))
        .route(
            "/tasks/{key}/criteria",
            get(details::list_criteria).post(details::add_criterion),
        )
        .route(
            "/tasks/{key}/criteria/{id}",
            axum::routing::patch(details::update_criterion).delete(details::delete_criterion),
        )
        .route(
            "/tasks/{key}/comments",
            get(details::list_comments).post(details::add_comment),
        )
        .route(
            "/channels",
            get(chat::list_channels).post(chat::create_channel),
        )
        .route("/channels/{name}/call", get(calls::participants))
        .route("/channels/{name}/call/ws", get(call_ws::upgrade))
        .route("/calls", get(calls::active))
        .route("/call-config", get(calls::config))
        .route(
            "/channels/{name}/call/transcript",
            post(transcripts::switch),
        )
        .route(
            "/channels/{name}/call/transcript/chunks",
            post(transcripts::chunk).layer(transcripts::chunk_body_limit()),
        )
        .route("/channels/{name}/transcripts", get(transcripts::list))
        .route("/transcripts/{id}", get(transcripts::get))
        .route(
            "/transcripts/{id}/summary",
            post(transcripts::retry_summary),
        )
        .route("/tasks/{key}/transcripts", post(transcripts::pin))
        .route("/presence", get(presence::list))
        .route("/presence/ws", get(presence_ws::upgrade))
        .route(
            "/channels/{name}/messages",
            get(chat::list_messages).post(chat::post_message),
        )
        .with_state(services)
}
