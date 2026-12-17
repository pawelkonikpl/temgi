use thiserror::Error;

/// Errors every service and repository may return.
#[derive(Debug, Error)]
pub enum DomainError {
    #[error("{0}")]
    Validation(String),
    #[error("{0} not found")]
    NotFound(String),
    #[error("{0}")]
    Conflict(String),
    /// The user is signed in but may not do this (e.g. not in the huddle).
    #[error("{0}")]
    Forbidden(String),
    /// An outside system this needs (e.g. the Keycloak directory) is not configured or down.
    #[error("{0}")]
    Unavailable(String),
    #[error("internal error: {0}")]
    Internal(String),
}

pub type DomainResult<T> = Result<T, DomainError>;
