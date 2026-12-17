//! `IdentityDirectory` over Keycloak's Admin REST API. The service account needs the
//! `realm-management` roles `query-groups`, `query-users` and `view-users`.

use std::time::{Duration, Instant};

use async_trait::async_trait;
use serde::Deserialize;
use serde::de::DeserializeOwned;
use tokio::sync::Mutex;

use super::DirectorySettings;
use crate::domain::{
    DIRECTORY_LIMIT, DirectoryGroup, DirectoryUser, DomainError, DomainResult, IdentityDirectory,
};

/// Renew the service account's token this long before it expires.
const TOKEN_MARGIN: Duration = Duration::from_secs(30);

pub struct KeycloakDirectory {
    settings: DirectorySettings,
    admin_url: String,
    http: reqwest::Client,
    token: Mutex<Option<(String, Instant)>>,
}

#[derive(Deserialize)]
struct TokenResponse {
    access_token: String,
    expires_in: u64,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct GroupRep {
    path: String,
    #[serde(default)]
    sub_groups: Vec<GroupRep>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct UserRep {
    id: String,
    username: String,
    first_name: Option<String>,
    last_name: Option<String>,
}

fn unavailable(detail: impl std::fmt::Display) -> DomainError {
    tracing::warn!(%detail, "keycloak directory request failed");
    DomainError::Unavailable("keycloak directory unavailable".into())
}

impl KeycloakDirectory {
    pub fn new(settings: DirectorySettings) -> anyhow::Result<Self> {
        let admin_url = settings.admin_url().ok_or_else(|| {
            anyhow::anyhow!(
                "the realm URL has no /realms/<name>: {}",
                settings.realm_url
            )
        })?;
        // Keycloak is reached directly, never through HTTP(S)_PROXY.
        let http = reqwest::Client::builder()
            .no_proxy()
            .timeout(Duration::from_secs(10))
            .build()?;
        Ok(Self {
            settings,
            admin_url,
            http,
            token: Mutex::new(None),
        })
    }

    /// A cached service-account token, renewed shortly before it expires.
    async fn token(&self) -> DomainResult<String> {
        let mut cached = self.token.lock().await;
        if let Some((token, until)) = cached.as_ref()
            && Instant::now() < *until
        {
            return Ok(token.clone());
        }
        let form = [
            ("grant_type", "client_credentials"),
            ("client_id", self.settings.client_id.as_str()),
            ("client_secret", self.settings.client_secret.as_str()),
        ];
        let response = self
            .http
            .post(self.settings.token_url())
            .form(&form)
            .send()
            .await
            .map_err(unavailable)?;
        if !response.status().is_success() {
            return Err(unavailable(format!("token endpoint {}", response.status())));
        }
        let body: TokenResponse = response.json().await.map_err(unavailable)?;
        let lifetime = Duration::from_secs(body.expires_in).saturating_sub(TOKEN_MARGIN);
        *cached = Some((body.access_token.clone(), Instant::now() + lifetime));
        Ok(body.access_token)
    }

    async fn get<T: DeserializeOwned>(
        &self,
        path: &str,
        query: &[(&str, &str)],
    ) -> DomainResult<T> {
        let token = self.token().await?;
        let response = self
            .http
            .get(format!("{}{path}", self.admin_url))
            .bearer_auth(token)
            .query(query)
            .send()
            .await
            .map_err(unavailable)?;
        if !response.status().is_success() {
            return Err(unavailable(format!("{path} {}", response.status())));
        }
        response.json().await.map_err(unavailable)
    }
}

/// Every group of the tree, depth first, as paths.
fn flatten(groups: Vec<GroupRep>, into: &mut Vec<String>) {
    for g in groups {
        into.push(g.path);
        flatten(g.sub_groups, into);
    }
}

fn display_name(u: &UserRep) -> String {
    let parts = [u.first_name.as_deref(), u.last_name.as_deref()];
    let name = parts
        .into_iter()
        .flatten()
        .map(str::trim)
        .filter(|p| !p.is_empty())
        .collect::<Vec<_>>()
        .join(" ");
    if name.is_empty() {
        u.username.clone()
    } else {
        name
    }
}

#[async_trait]
impl IdentityDirectory for KeycloakDirectory {
    async fn groups(&self, query: &str) -> DomainResult<Vec<DirectoryGroup>> {
        let max = DIRECTORY_LIMIT.to_string();
        let mut params = vec![("max", max.as_str()), ("briefRepresentation", "true")];
        if !query.is_empty() {
            params.push(("search", query));
        }
        let tree: Vec<GroupRep> = self.get("/groups", &params).await?;
        let mut paths = Vec::new();
        flatten(tree, &mut paths);
        // A search returns the matching groups together with their ancestors.
        let needle = query.to_lowercase();
        paths.retain(|p| {
            let name = p.rsplit('/').next().unwrap_or(p);
            needle.is_empty() || name.to_lowercase().contains(&needle)
        });
        paths.sort();
        paths.dedup();
        paths.truncate(DIRECTORY_LIMIT);
        Ok(paths
            .into_iter()
            .map(|path| DirectoryGroup { path })
            .collect())
    }

    async fn users(&self, query: &str) -> DomainResult<Vec<DirectoryUser>> {
        let max = DIRECTORY_LIMIT.to_string();
        let params = [
            ("max", max.as_str()),
            ("briefRepresentation", "true"),
            ("search", query),
        ];
        let users: Vec<UserRep> = self.get("/users", &params).await?;
        Ok(users
            .into_iter()
            .filter(|u| !u.username.starts_with("service-account-"))
            .map(|u| DirectoryUser {
                name: display_name(&u),
                id: u.id,
                username: u.username,
            })
            .collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn group(path: &str, subs: Vec<GroupRep>) -> GroupRep {
        GroupRep {
            path: path.into(),
            sub_groups: subs,
        }
    }

    #[test]
    fn flatten_walks_subgroups() {
        let mut out = Vec::new();
        let tree = vec![group("/dev", vec![group("/dev/backend", vec![])])];
        flatten(tree, &mut out);
        assert_eq!(out, vec!["/dev", "/dev/backend"]);
    }

    #[test]
    fn display_name_falls_back_to_username() {
        let u = UserRep {
            id: "1".into(),
            username: "ala".into(),
            first_name: Some("Ala".into()),
            last_name: Some(" ".into()),
        };
        assert_eq!(display_name(&u), "Ala");
        let anon = UserRep {
            first_name: None,
            last_name: None,
            ..u
        };
        assert_eq!(display_name(&anon), "ala");
    }
}
