use std::collections::HashSet;

use super::{BoardPatch, ColumnSpec, DomainError, DomainResult, NewBoard};

const MAX_BOARD_NAME: usize = 100;
const MAX_COLUMN_NAME: usize = 50;
const MAX_KEY: usize = 50;
const MAX_COLUMNS: usize = 20;

fn invalid(msg: impl Into<String>) -> DomainError {
    DomainError::Validation(msg.into())
}

fn name_ok(field: &str, value: &str, max: usize) -> DomainResult<()> {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return Err(invalid(format!("{field} must not be empty")));
    }
    if trimmed.chars().count() > max {
        return Err(invalid(format!("{field} must be at most {max} characters")));
    }
    Ok(())
}

/// `^[a-z0-9][a-z0-9<extra>]{0,49}$`
fn identifier_ok(value: &str, extra: &[char]) -> bool {
    let mut chars = value.chars();
    let first_ok = chars
        .next()
        .is_some_and(|c| c.is_ascii_lowercase() || c.is_ascii_digit());
    let rest_ok = chars.all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || extra.contains(&c));
    first_ok && rest_ok && value.len() <= MAX_KEY
}

pub fn validate_board_slug(slug: &str) -> DomainResult<()> {
    if identifier_ok(slug, &['-']) {
        Ok(())
    } else {
        Err(invalid(
            "board slug must be 1-50 chars of a-z, 0-9 or '-', not starting with '-'",
        ))
    }
}

pub fn validate_new_board(board: &NewBoard) -> DomainResult<()> {
    validate_board_slug(&board.slug)?;
    name_ok("board name", &board.name, MAX_BOARD_NAME)?;
    validate_columns(&board.columns)
}

pub fn validate_board_patch(patch: &BoardPatch) -> DomainResult<()> {
    match &patch.name {
        Some(name) => name_ok("board name", name, MAX_BOARD_NAME),
        None => Ok(()),
    }
}

/// 1-20 columns, keys unique and well-formed, names non-blank.
pub fn validate_columns(columns: &[ColumnSpec]) -> DomainResult<()> {
    if columns.is_empty() || columns.len() > MAX_COLUMNS {
        return Err(invalid(format!(
            "a board needs between 1 and {MAX_COLUMNS} columns"
        )));
    }
    let mut seen = HashSet::new();
    for col in columns {
        if !identifier_ok(&col.key, &['-', '_']) {
            return Err(invalid(format!(
                "column key '{}' must be 1-50 chars of a-z, 0-9, '-' or '_', \
                 not starting with '-' or '_'",
                col.key
            )));
        }
        if !seen.insert(col.key.as_str()) {
            return Err(invalid(format!("duplicate column key '{}'", col.key)));
        }
        name_ok("column name", &col.name, MAX_COLUMN_NAME)?;
    }
    Ok(())
}
