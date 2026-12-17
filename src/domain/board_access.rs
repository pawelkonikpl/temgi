//! Who may open a board: everyone signed in, or only the Keycloak groups and users on its list.
//! Admins open every board. The rules are stored data, set in the admin panel.

use std::collections::HashSet;

use serde::{Deserialize, Serialize};

use super::{CurrentUser, DomainError, DomainResult};

/// Most rules one board may have.
pub const MAX_ACCESS_RULES: usize = 100;
const MAX_RULE_VALUE: usize = 255;
const MAX_RULE_LABEL: usize = 100;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Visibility {
    /// Every signed-in user (the default, also for boards that existed before access rules).
    #[default]
    Everyone,
    /// Only users matched by a rule (and admins); no rules means admins only.
    Restricted,
}

impl Visibility {
    pub fn as_str(self) -> &'static str {
        match self {
            Visibility::Everyone => "everyone",
            Visibility::Restricted => "restricted",
        }
    }

    pub fn parse(value: &str) -> DomainResult<Self> {
        match value {
            "everyone" => Ok(Visibility::Everyone),
            "restricted" => Ok(Visibility::Restricted),
            other => Err(invalid(format!(
                "access must be 'everyone' or 'restricted', not '{other}'"
            ))),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RuleKind {
    /// `value` is a full Keycloak group path, e.g. `/developers`.
    Group,
    /// `value` is a Keycloak user id (`sub`).
    User,
}

impl RuleKind {
    pub fn as_str(self) -> &'static str {
        match self {
            RuleKind::Group => "group",
            RuleKind::User => "user",
        }
    }

    pub fn parse(value: &str) -> DomainResult<Self> {
        match value {
            "group" => Ok(RuleKind::Group),
            "user" => Ok(RuleKind::User),
            other => Err(invalid(format!(
                "rule kind must be 'group' or 'user', not '{other}'"
            ))),
        }
    }
}

/// One entry of a board's access list.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct AccessRule {
    pub kind: RuleKind,
    pub value: String,
    /// What the panel shows for a user rule (the username); not used for matching.
    pub label: Option<String>,
}

/// A board's access settings.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct BoardAccess {
    pub access: Visibility,
    pub rules: Vec<AccessRule>,
}

impl BoardAccess {
    /// Admins always; everyone on an `everyone` board; otherwise a group rule equal to one of
    /// the user's group paths or a user rule equal to their id. Exact, case-sensitive matches.
    pub fn allows(&self, user: &CurrentUser) -> bool {
        user.is_admin
            || self.access == Visibility::Everyone
            || self.rules.iter().any(|rule| match rule.kind {
                RuleKind::Group => user.groups.contains(&rule.value),
                RuleKind::User => user.id == rule.value,
            })
    }
}

/// A rule as sent by the admin panel; checked by `parse_rules`.
#[derive(Debug, Clone, Default, Deserialize)]
pub struct AccessRuleSpec {
    #[serde(default)]
    pub kind: String,
    #[serde(default)]
    pub value: String,
    pub label: Option<String>,
}

/// Checks and normalizes an access list: known kinds, group paths starting with `/`, non-blank
/// values, at most `MAX_ACCESS_RULES` distinct rules. Values are trimmed; duplicates (same kind
/// and value) are dropped, keeping the first.
pub fn parse_rules(specs: Vec<AccessRuleSpec>) -> DomainResult<Vec<AccessRule>> {
    let mut seen = HashSet::new();
    let mut rules = Vec::new();
    for spec in specs {
        let kind = RuleKind::parse(spec.kind.trim())?;
        let value = spec.value.trim().to_string();
        if value.is_empty() {
            return Err(invalid("rule value must not be empty"));
        }
        if value.chars().count() > MAX_RULE_VALUE {
            return Err(invalid(format!(
                "rule value must be at most {MAX_RULE_VALUE} characters"
            )));
        }
        if kind == RuleKind::Group && !value.starts_with('/') {
            return Err(invalid(format!(
                "group must be a full path starting with '/', e.g. '/{value}'"
            )));
        }
        let label = spec
            .label
            .map(|l| l.trim().chars().take(MAX_RULE_LABEL).collect::<String>())
            .filter(|l| !l.is_empty());
        if seen.insert((kind, value.clone())) {
            rules.push(AccessRule { kind, value, label });
        }
    }
    if rules.len() > MAX_ACCESS_RULES {
        return Err(invalid(format!(
            "a board may have at most {MAX_ACCESS_RULES} access rules"
        )));
    }
    Ok(rules)
}

fn invalid(msg: impl Into<String>) -> DomainError {
    DomainError::Validation(msg.into())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn user(id: &str, groups: &[&str], is_admin: bool) -> CurrentUser {
        CurrentUser {
            id: id.into(),
            groups: groups.iter().map(|g| g.to_string()).collect(),
            is_admin,
            ..Default::default()
        }
    }

    fn rule(kind: RuleKind, value: &str) -> AccessRule {
        AccessRule {
            kind,
            value: value.into(),
            label: None,
        }
    }

    fn restricted(rules: Vec<AccessRule>) -> BoardAccess {
        BoardAccess {
            access: Visibility::Restricted,
            rules,
        }
    }

    fn spec(kind: &str, value: &str) -> AccessRuleSpec {
        AccessRuleSpec {
            kind: kind.into(),
            value: value.into(),
            label: None,
        }
    }

    #[test]
    fn everyone_board_is_open_to_any_user() {
        assert!(BoardAccess::default().allows(&user("u", &[], false)));
    }

    #[test]
    fn restricted_board_matches_group_or_user() {
        let board = restricted(vec![
            rule(RuleKind::Group, "/design"),
            rule(RuleKind::User, "bartek-id"),
        ]);
        assert!(board.allows(&user("celina-id", &["/design"], false)));
        assert!(board.allows(&user("bartek-id", &[], false)));
        assert!(!board.allows(&user("ala-id", &["/developers"], false)));
    }

    #[test]
    fn matching_is_exact_and_case_sensitive() {
        let board = restricted(vec![rule(RuleKind::Group, "/Design")]);
        assert!(!board.allows(&user("u", &["/design"], false)));
        assert!(!board.allows(&user("u", &["/Design/sub"], false)));
    }

    #[test]
    fn restricted_board_without_rules_is_admin_only() {
        let board = restricted(vec![]);
        assert!(!board.allows(&user("u", &["/design"], false)));
        assert!(board.allows(&user("u", &[], true)));
    }

    #[test]
    fn parse_rules_trims_and_drops_duplicates() {
        let rules = parse_rules(vec![
            spec("group", " /design "),
            spec("group", "/design"),
            spec("user", "id-1"),
        ])
        .unwrap();
        assert_eq!(rules.len(), 2);
        assert_eq!(rules[0].value, "/design");
    }

    #[test]
    fn parse_rules_rejects_bad_input() {
        assert!(parse_rules(vec![spec("role", "admin")]).is_err());
        assert!(parse_rules(vec![spec("group", "  ")]).is_err());
        assert!(parse_rules(vec![spec("group", "design")]).is_err());
        let many = (0..=MAX_ACCESS_RULES)
            .map(|i| spec("user", &format!("id-{i}")))
            .collect();
        assert!(parse_rules(many).is_err());
    }

    #[test]
    fn visibility_parses_known_values_only() {
        assert_eq!(
            Visibility::parse("restricted").unwrap(),
            Visibility::Restricted
        );
        assert!(Visibility::parse("public").is_err());
    }
}
