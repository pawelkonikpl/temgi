//! The identity provider's directory (Keycloak groups and users), read by the admin panel to
//! offer choices for access rules. Access checks never use it: they use token claims only.

use async_trait::async_trait;
use serde::Serialize;

use super::DomainResult;

/// Most entries one directory search returns.
pub const DIRECTORY_LIMIT: usize = 50;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct DirectoryGroup {
    /// Full path, as in the `groups` claim: `/developers`, `/developers/backend`.
    pub path: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct DirectoryUser {
    /// Keycloak user id, equal to the `sub` of the user's tokens.
    pub id: String,
    pub username: String,
    /// First and last name, or the username when both are empty.
    pub name: String,
}

/// Read-only search in the provider's directory.
#[async_trait]
pub trait IdentityDirectory: Send + Sync {
    /// Groups whose name contains `query` (all top-level groups when blank), sorted by path,
    /// at most `DIRECTORY_LIMIT`. `Unavailable` when the provider can't be reached.
    async fn groups(&self, query: &str) -> DomainResult<Vec<DirectoryGroup>>;
    /// People (not service accounts) whose username, name or e-mail contains `query`, at most
    /// `DIRECTORY_LIMIT`. `Unavailable` when the provider can't be reached.
    async fn users(&self, query: &str) -> DomainResult<Vec<DirectoryUser>>;
}
