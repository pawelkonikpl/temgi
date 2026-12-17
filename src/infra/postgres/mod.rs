//! PostgreSQL implementations of `TaskRepo`, `ChatRepo` and `BoardRepo`.

mod board_access;
mod boards;
mod chat;
mod details;
mod sprints;
mod tasks;
mod transcripts;

use sqlx::postgres::{PgPool, PgPoolOptions};

pub use boards::PgBoardRepo;
pub use chat::PgChatRepo;
pub use details::PgTaskDetailsRepo;
pub use sprints::PgSprintRepo;
pub use tasks::PgTaskRepo;
pub use transcripts::PgTranscriptRepo;

use crate::domain::DomainError;

/// Connects and runs pending migrations.
pub async fn connect(database_url: &str) -> anyhow::Result<PgPool> {
    let pool = PgPoolOptions::new()
        .max_connections(10)
        .connect(database_url)
        .await?;
    sqlx::migrate!("./migrations").run(&pool).await?;
    Ok(pool)
}

const UNIQUE_VIOLATION: &str = "23505";

fn is_unique_violation(err: &sqlx::Error) -> bool {
    err.as_database_error()
        .and_then(|e| e.code())
        .is_some_and(|c| c == UNIQUE_VIOLATION)
}

fn internal(err: sqlx::Error) -> DomainError {
    tracing::error!(error = %err, "database error");
    DomainError::Internal("database error".into())
}
