use super::{CriterionPatch, DomainError, DomainResult, NewComment};

const MAX_CRITERION: usize = 300;
const MAX_AUTHOR: usize = 200;
const MAX_COMMENT: usize = 4000;
/// Most criteria one task may have.
pub const MAX_CRITERIA: usize = 50;

fn non_blank(field: &str, value: &str, max: usize) -> DomainResult<()> {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return Err(DomainError::Validation(format!(
            "{field} must not be empty"
        )));
    }
    if trimmed.chars().count() > max {
        return Err(DomainError::Validation(format!(
            "{field} must be at most {max} characters"
        )));
    }
    Ok(())
}

pub fn validate_criterion_text(text: &str) -> DomainResult<()> {
    non_blank("criterion text", text, MAX_CRITERION)
}

pub fn validate_criterion_patch(patch: &CriterionPatch) -> DomainResult<()> {
    match &patch.text {
        Some(text) => validate_criterion_text(text),
        None => Ok(()),
    }
}

pub fn validate_new_comment(comment: &NewComment) -> DomainResult<()> {
    non_blank("author", &comment.author, MAX_AUTHOR)?;
    non_blank("body", &comment.body, MAX_COMMENT)
}
