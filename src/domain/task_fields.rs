//! Task priority and labels (`.github/task/task-fields.md`).

use std::collections::HashSet;
use std::fmt;
use std::str::FromStr;

use serde::{Deserialize, Deserializer, Serialize};

use super::{DomainError, DomainResult};

/// Most labels one task may carry, counted after duplicates are merged.
pub const MAX_LABELS: usize = 10;
const MAX_LABEL_CHARS: usize = 30;

/// How urgent a task is; every task has one, `Medium` unless set.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Priority {
    Low,
    #[default]
    Medium,
    High,
    Urgent,
}

impl Priority {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Low => "low",
            Self::Medium => "medium",
            Self::High => "high",
            Self::Urgent => "urgent",
        }
    }

    /// Display label, e.g. "High".
    pub fn label(self) -> &'static str {
        match self {
            Self::Low => "Low",
            Self::Medium => "Medium",
            Self::High => "High",
            Self::Urgent => "Urgent",
        }
    }
}

impl fmt::Display for Priority {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Exact, lower-case values only: "High" is rejected so the API has one spelling.
impl FromStr for Priority {
    type Err = DomainError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "low" => Ok(Self::Low),
            "medium" => Ok(Self::Medium),
            "high" => Ok(Self::High),
            "urgent" => Ok(Self::Urgent),
            _ => Err(DomainError::Validation(format!(
                "unknown priority '{s}', expected one of: low, medium, high, urgent"
            ))),
        }
    }
}

/// Trims and lower-cases a label, then checks `^[a-z0-9][a-z0-9-]{0,29}$`.
pub fn normalize_label(raw: &str) -> DomainResult<String> {
    let label = raw.trim().to_lowercase();
    let mut chars = label.chars();
    let first_ok = chars
        .next()
        .is_some_and(|c| c.is_ascii_lowercase() || c.is_ascii_digit());
    let rest_ok = chars.all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-');
    if first_ok && rest_ok && label.chars().count() <= MAX_LABEL_CHARS {
        return Ok(label);
    }
    Err(DomainError::Validation(format!(
        "invalid label '{raw}': 1-30 characters of a-z, 0-9 or '-', not starting with '-'"
    )))
}

/// Normalizes every label, merges duplicates (first occurrence wins) and enforces the limit.
pub fn normalize_labels(raw: &[String]) -> DomainResult<Vec<String>> {
    let mut seen = HashSet::new();
    let mut labels = Vec::new();
    for item in raw {
        let label = normalize_label(item)?;
        if seen.insert(label.clone()) {
            labels.push(label);
        }
    }
    if labels.len() > MAX_LABELS {
        return Err(DomainError::Validation(format!(
            "a task may have at most {MAX_LABELS} labels"
        )));
    }
    Ok(labels)
}

/// Field that tells "absent" (`None`) from an explicit `null` (`Some(None)`), so a `null`
/// priority can be rejected instead of silently meaning "unchanged".
pub fn nullable<'de, D, T>(deserializer: D) -> Result<Option<Option<T>>, D::Error>
where
    D: Deserializer<'de>,
    T: Deserialize<'de>,
{
    Option::<T>::deserialize(deserializer).map(Some)
}

/// Rejects an explicit `null` for a field that may be omitted but not cleared.
pub fn not_null<T>(field: &str, value: Option<Option<T>>) -> DomainResult<Option<T>> {
    match value {
        None => Ok(None),
        Some(Some(v)) => Ok(Some(v)),
        Some(None) => Err(DomainError::Validation(format!("{field} must not be null"))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn labels_are_normalized_and_merged() {
        let raw = ["Bug", " frontend ", "bug", "BUG "].map(String::from);
        assert_eq!(normalize_labels(&raw).unwrap(), ["bug", "frontend"]);
    }

    #[test]
    fn invalid_labels_are_rejected() {
        let long = "a".repeat(31);
        for raw in [
            "",
            "  ",
            "-x",
            "ui/ux",
            "two words",
            "zażółć",
            long.as_str(),
        ] {
            assert!(normalize_label(raw).is_err(), "{raw:?} must be rejected");
        }
        assert!(normalize_label(&"a".repeat(30)).is_ok());
        assert_eq!(normalize_label("tech-debt").unwrap(), "tech-debt");
    }

    #[test]
    fn the_limit_counts_labels_after_merging() {
        let mut raw: Vec<String> = (0..10).map(|i| format!("l{i}")).collect();
        raw.push("L0".into());
        assert_eq!(normalize_labels(&raw).unwrap().len(), 10);
        raw.push("l10".into());
        assert!(normalize_labels(&raw).is_err());
    }

    #[test]
    fn priority_accepts_only_lower_case_names() {
        assert_eq!("urgent".parse::<Priority>().unwrap(), Priority::Urgent);
        for raw in ["High", "critical", ""] {
            assert!(raw.parse::<Priority>().is_err(), "{raw:?}");
        }
        assert!(Priority::Urgent > Priority::High && Priority::Medium > Priority::Low);
    }
}
