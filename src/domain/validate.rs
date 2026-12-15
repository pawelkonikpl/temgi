use super::{DomainError, DomainResult, NewMessage, NewTask, TaskPatch};

const MAX_TITLE: usize = 200;
const MAX_BODY: usize = 4000;
const MAX_CHANNEL: usize = 50;

fn invalid(msg: impl Into<String>) -> DomainError {
    DomainError::Validation(msg.into())
}

fn non_blank(field: &str, value: &str, max: usize) -> DomainResult<()> {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return Err(invalid(format!("{field} must not be empty")));
    }
    if trimmed.chars().count() > max {
        return Err(invalid(format!("{field} must be at most {max} characters")));
    }
    Ok(())
}

pub fn validate_new_task(task: &NewTask) -> DomainResult<()> {
    non_blank("title", &task.title, MAX_TITLE)
}

pub fn validate_patch(patch: &TaskPatch) -> DomainResult<()> {
    if let Some(title) = &patch.title {
        non_blank("title", title, MAX_TITLE)?;
    }
    Ok(())
}

pub fn validate_new_message(msg: &NewMessage) -> DomainResult<()> {
    non_blank("author", &msg.author, MAX_TITLE)?;
    non_blank("body", &msg.body, MAX_BODY)
}

/// Channel names match `^[a-z0-9][a-z0-9-]{0,49}$`.
pub fn validate_channel_name(name: &str) -> DomainResult<()> {
    let mut chars = name.chars();
    let first_ok = chars
        .next()
        .is_some_and(|c| c.is_ascii_lowercase() || c.is_ascii_digit());
    let rest_ok = chars.all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-');
    if first_ok && rest_ok && name.len() <= MAX_CHANNEL {
        Ok(())
    } else {
        Err(invalid(
            "channel name must be 1-50 chars of a-z, 0-9 or '-', not starting with '-'",
        ))
    }
}
