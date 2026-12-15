use chrono::NaiveDate;
use uuid::Uuid;

use super::{DomainError, DomainResult, NewSprint, Sprint, SprintDraft, SprintPatch, SprintState};

const MAX_SPRINT_NAME: usize = 100;

fn invalid(msg: impl Into<String>) -> DomainError {
    DomainError::Validation(msg.into())
}

fn sprint_name(value: &str) -> DomainResult<String> {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return Err(invalid("sprint name must not be empty"));
    }
    if trimmed.chars().count() > MAX_SPRINT_NAME {
        return Err(invalid(format!(
            "sprint name must be at most {MAX_SPRINT_NAME} characters"
        )));
    }
    Ok(trimmed.to_string())
}

fn date(field: &str, value: &str) -> DomainResult<NaiveDate> {
    NaiveDate::parse_from_str(value.trim(), "%Y-%m-%d")
        .map_err(|_| invalid(format!("{field} must be a date in YYYY-MM-DD format")))
}

fn checked(draft: SprintDraft) -> DomainResult<SprintDraft> {
    if draft.end_date < draft.start_date {
        return Err(invalid("end_date must not be before start_date"));
    }
    Ok(draft)
}

pub fn validate_new_sprint(sprint: &NewSprint) -> DomainResult<SprintDraft> {
    checked(SprintDraft {
        name: sprint_name(&sprint.name)?,
        start_date: date("start_date", &sprint.start_date)?,
        end_date: date("end_date", &sprint.end_date)?,
        state: match &sprint.state {
            Some(state) => state.parse()?,
            None => SprintState::Planned,
        },
    })
}

/// Merges the patch into the current sprint and validates the result.
pub fn apply_sprint_patch(current: &Sprint, patch: &SprintPatch) -> DomainResult<SprintDraft> {
    let opt_date = |field, value: &Option<String>, fallback| match value {
        Some(v) => date(field, v),
        None => Ok(fallback),
    };
    checked(SprintDraft {
        name: match &patch.name {
            Some(name) => sprint_name(name)?,
            None => current.name.clone(),
        },
        start_date: opt_date("start_date", &patch.start_date, current.start_date)?,
        end_date: opt_date("end_date", &patch.end_date, current.end_date)?,
        state: match &patch.state {
            Some(state) => state.parse()?,
            None => current.state,
        },
    })
}

pub fn parse_sprint_id(raw: &str) -> DomainResult<Uuid> {
    raw.trim()
        .parse()
        .map_err(|_| invalid(format!("sprint '{raw}' is not a valid id")))
}
