use std::sync::Arc;

use super::boards::require_admin;
use crate::domain::{
    CurrentUser, DirectoryGroup, DirectoryUser, DomainError, DomainResult, IdentityDirectory,
};

/// Group and user search for the admin panel; admins only.
#[derive(Clone)]
pub struct DirectoryService {
    directory: Option<Arc<dyn IdentityDirectory>>,
}

impl DirectoryService {
    /// `None`: no directory configured, every search answers `Unavailable`.
    pub fn new(directory: Option<Arc<dyn IdentityDirectory>>) -> Self {
        Self { directory }
    }

    pub async fn groups(
        &self,
        user: &CurrentUser,
        query: &str,
    ) -> DomainResult<Vec<DirectoryGroup>> {
        require_admin(user)?;
        self.directory()?.groups(query.trim()).await
    }

    pub async fn users(&self, user: &CurrentUser, query: &str) -> DomainResult<Vec<DirectoryUser>> {
        require_admin(user)?;
        self.directory()?.users(query.trim()).await
    }

    fn directory(&self) -> DomainResult<&Arc<dyn IdentityDirectory>> {
        self.directory
            .as_ref()
            .ok_or_else(|| DomainError::Unavailable("keycloak directory unavailable".into()))
    }
}
