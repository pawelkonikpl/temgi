//! Reading and replacing the access settings of boards (`boards.access` + `board_access_rules`).

use sqlx::{FromRow, PgConnection, PgPool};
use uuid::Uuid;

use super::internal;
use crate::domain::{AccessRule, BoardAccess, DomainError, DomainResult, RuleKind};

#[derive(FromRow)]
struct RuleRow {
    board_id: Uuid,
    kind: String,
    value: String,
    label: Option<String>,
}

/// Rules of the given boards, in their saved order, as `(board_id, rule)`.
pub async fn load_rules(pool: &PgPool, ids: &[Uuid]) -> DomainResult<Vec<(Uuid, AccessRule)>> {
    let rows: Vec<RuleRow> = sqlx::query_as(
        "SELECT board_id, kind, value, label FROM board_access_rules \
         WHERE board_id = ANY($1) ORDER BY position",
    )
    .bind(ids)
    .fetch_all(pool)
    .await
    .map_err(internal)?;
    rows.into_iter()
        .map(|r| {
            let kind = RuleKind::parse(&r.kind)
                .map_err(|_| DomainError::Internal(format!("unknown rule kind {}", r.kind)))?;
            Ok((
                r.board_id,
                AccessRule {
                    kind,
                    value: r.value,
                    label: r.label,
                },
            ))
        })
        .collect()
}

/// Sets the visibility and replaces the whole rule list of one board (inside the caller's
/// transaction). Rules must already be validated and free of duplicates.
pub async fn replace_access(
    conn: &mut PgConnection,
    board_id: Uuid,
    access: &BoardAccess,
) -> DomainResult<()> {
    sqlx::query("UPDATE boards SET access = $2 WHERE id = $1")
        .bind(board_id)
        .bind(access.access.as_str())
        .execute(&mut *conn)
        .await
        .map_err(internal)?;
    sqlx::query("DELETE FROM board_access_rules WHERE board_id = $1")
        .bind(board_id)
        .execute(&mut *conn)
        .await
        .map_err(internal)?;
    let kinds: Vec<&str> = access.rules.iter().map(|r| r.kind.as_str()).collect();
    let values: Vec<&str> = access.rules.iter().map(|r| r.value.as_str()).collect();
    let labels: Vec<Option<&str>> = access.rules.iter().map(|r| r.label.as_deref()).collect();
    sqlx::query(
        "INSERT INTO board_access_rules (board_id, kind, value, label, position) \
         SELECT $1, x.kind, x.value, x.label, (x.ord - 1)::int \
         FROM unnest($2::text[], $3::text[], $4::text[]) WITH ORDINALITY AS x(kind, value, label, ord)",
    )
    .bind(board_id)
    .bind(&kinds)
    .bind(&values)
    .bind(&labels)
    .execute(&mut *conn)
    .await
    .map_err(internal)?;
    Ok(())
}
