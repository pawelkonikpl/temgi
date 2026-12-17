//! A fake Keycloak directory holding the demo realm's groups and users.

use async_trait::async_trait;
use temgi::domain::{DirectoryGroup, DirectoryUser, DomainResult, IdentityDirectory};

pub struct FakeDirectory;

const GROUPS: [&str; 2] = ["/design", "/developers"];
const USERS: [(&str, &str); 3] = [
    ("ala", "Ala Nowak"),
    ("bartek", "Bartek Wiśniewski"),
    ("celina", "Celina Kowalska"),
];

#[async_trait]
impl IdentityDirectory for FakeDirectory {
    async fn groups(&self, query: &str) -> DomainResult<Vec<DirectoryGroup>> {
        Ok(GROUPS
            .iter()
            .filter(|g| g.contains(query))
            .map(|g| DirectoryGroup {
                path: g.to_string(),
            })
            .collect())
    }

    async fn users(&self, query: &str) -> DomainResult<Vec<DirectoryUser>> {
        Ok(USERS
            .iter()
            .filter(|(u, _)| u.contains(query))
            .map(|(u, name)| DirectoryUser {
                id: format!("{u}-id"),
                username: u.to_string(),
                name: name.to_string(),
            })
            .collect())
    }
}
