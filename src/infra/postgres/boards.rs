use async_trait::async_trait;
use chrono::{DateTime, Utc};
use sqlx::{FromRow, PgConnection, PgPool};
use uuid::Uuid;

use super::board_access::{load_rules, replace_access};
use super::{internal, is_unique_violation};
use crate::domain::{
    Board, BoardAccess, BoardRepo, Column, ColumnSpec, DomainError, DomainResult, NewBoard,
    Visibility,
};

/// Board select list; a macro so queries stay `&'static str`.
macro_rules! select_boards {
    () => {
        "SELECT b.id, b.slug, b.name, ch.name AS channel, b.access, b.created_at \
         FROM boards b LEFT JOIN channels ch ON ch.id = b.channel_id "
    };
}

const SELECT_COLUMNS: &str = "SELECT board_id, key, name, position FROM board_columns \
     WHERE board_id = ANY($1) ORDER BY position";

/// Upserts the given columns by key; list order becomes the position.
const UPSERT_COLUMNS: &str = "INSERT INTO board_columns (id, board_id, key, name, position) \
     SELECT gen_random_uuid(), $1, x.key, x.name, (x.ord - 1)::int \
     FROM unnest($2::text[], $3::text[]) WITH ORDINALITY AS x(key, name, ord) \
     ON CONFLICT (board_id, key) DO UPDATE SET name = EXCLUDED.name, position = EXCLUDED.position";

#[derive(FromRow)]
struct BoardRow {
    id: Uuid,
    slug: String,
    name: String,
    channel: Option<String>,
    access: String,
    created_at: DateTime<Utc>,
}

#[derive(FromRow)]
struct ColumnRow {
    board_id: Uuid,
    key: String,
    name: String,
    position: i32,
}

pub struct PgBoardRepo {
    pool: PgPool,
}

impl PgBoardRepo {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    /// Attaches each board's columns and access rules, each loaded in one query.
    async fn with_columns(&self, rows: Vec<BoardRow>) -> DomainResult<Vec<Board>> {
        let ids: Vec<Uuid> = rows.iter().map(|r| r.id).collect();
        let columns: Vec<ColumnRow> = sqlx::query_as(SELECT_COLUMNS)
            .bind(&ids)
            .fetch_all(&self.pool)
            .await
            .map_err(internal)?;
        let rules = load_rules(&self.pool, &ids).await?;
        rows.into_iter()
            .map(|r| {
                let access = BoardAccess {
                    access: Visibility::parse(&r.access).map_err(|_| {
                        DomainError::Internal(format!("unknown board access {}", r.access))
                    })?,
                    rules: rules
                        .iter()
                        .filter(|(id, _)| *id == r.id)
                        .map(|(_, rule)| rule.clone())
                        .collect(),
                };
                Ok(Board {
                    columns: columns
                        .iter()
                        .filter(|c| c.board_id == r.id)
                        .map(|c| Column {
                            key: c.key.clone(),
                            name: c.name.clone(),
                            position: c.position,
                        })
                        .collect(),
                    id: r.id,
                    slug: r.slug,
                    name: r.name,
                    channel: r.channel,
                    access,
                    created_at: r.created_at,
                })
            })
            .collect()
    }
}

async fn upsert_columns(
    conn: &mut PgConnection,
    board_id: Uuid,
    columns: &[ColumnSpec],
) -> DomainResult<()> {
    let keys: Vec<&str> = columns.iter().map(|c| c.key.as_str()).collect();
    let names: Vec<&str> = columns.iter().map(|c| c.name.as_str()).collect();
    sqlx::query(UPSERT_COLUMNS)
        .bind(board_id)
        .bind(&keys)
        .bind(&names)
        .execute(conn)
        .await
        .map_err(internal)?;
    Ok(())
}

/// Keys of columns that would be removed but still hold tasks.
async fn removed_columns_in_use(
    conn: &mut PgConnection,
    board_id: Uuid,
    keep: &[&str],
) -> DomainResult<Vec<String>> {
    let sql = "SELECT c.key FROM board_columns c WHERE c.board_id = $1 \
               AND NOT (c.key = ANY($2)) \
               AND EXISTS (SELECT 1 FROM tasks t WHERE t.column_id = c.id) ORDER BY c.position";
    sqlx::query_scalar(sql)
        .bind(board_id)
        .bind(keep)
        .fetch_all(conn)
        .await
        .map_err(internal)
}

#[async_trait]
impl BoardRepo for PgBoardRepo {
    async fn create(&self, board: &NewBoard) -> DomainResult<Board> {
        let mut tx = self.pool.begin().await.map_err(internal)?;
        let id = Uuid::new_v4();
        sqlx::query(
            "INSERT INTO boards (id, slug, name, channel_id) \
             VALUES ($1, $2, $3, (SELECT id FROM channels WHERE name = $4))",
        )
        .bind(id)
        .bind(&board.slug)
        .bind(&board.name)
        .bind(&board.channel)
        .execute(&mut *tx)
        .await
        .map_err(|e| {
            if is_unique_violation(&e) {
                DomainError::Conflict(format!("board '{}' already exists", board.slug))
            } else {
                internal(e)
            }
        })?;
        upsert_columns(&mut tx, id, &board.columns).await?;
        replace_access(&mut tx, id, &board.access).await?;
        tx.commit().await.map_err(internal)?;
        self.get(&board.slug).await
    }

    async fn list(&self) -> DomainResult<Vec<Board>> {
        let sql = concat!(select_boards!(), "ORDER BY b.created_at, b.slug");
        let rows: Vec<BoardRow> = sqlx::query_as(sql)
            .fetch_all(&self.pool)
            .await
            .map_err(internal)?;
        self.with_columns(rows).await
    }

    async fn get(&self, slug: &str) -> DomainResult<Board> {
        let sql = concat!(select_boards!(), "WHERE b.slug = $1");
        let row: Option<BoardRow> = sqlx::query_as(sql)
            .bind(slug)
            .fetch_optional(&self.pool)
            .await
            .map_err(internal)?;
        let row = row.ok_or_else(|| DomainError::NotFound(format!("board {slug}")))?;
        let mut boards = self.with_columns(vec![row]).await?;
        Ok(boards.remove(0))
    }

    async fn update(&self, board: &Board) -> DomainResult<Board> {
        let mut tx = self.pool.begin().await.map_err(internal)?;
        sqlx::query(
            "UPDATE boards SET name = $2, \
             channel_id = (SELECT id FROM channels WHERE name = $3) WHERE id = $1",
        )
        .bind(board.id)
        .bind(&board.name)
        .bind(&board.channel)
        .execute(&mut *tx)
        .await
        .map_err(internal)?;
        replace_access(&mut tx, board.id, &board.access).await?;
        tx.commit().await.map_err(internal)?;
        self.get(&board.slug).await
    }

    async fn replace_columns(&self, board_id: Uuid, columns: &[ColumnSpec]) -> DomainResult<()> {
        let mut tx = self.pool.begin().await.map_err(internal)?;
        // Serialize concurrent reconfigurations of the same board.
        sqlx::query("SELECT id FROM boards WHERE id = $1 FOR UPDATE")
            .bind(board_id)
            .execute(&mut *tx)
            .await
            .map_err(internal)?;
        let keep: Vec<&str> = columns.iter().map(|c| c.key.as_str()).collect();
        let in_use = removed_columns_in_use(&mut tx, board_id, &keep).await?;
        if !in_use.is_empty() {
            return Err(DomainError::Conflict(format!(
                "cannot remove columns that still hold tasks: {}",
                in_use.join(", ")
            )));
        }
        sqlx::query("DELETE FROM board_columns WHERE board_id = $1 AND NOT (key = ANY($2))")
            .bind(board_id)
            .bind(&keep)
            .execute(&mut *tx)
            .await
            .map_err(|e| {
                if is_fk_violation(&e) {
                    DomainError::Conflict("a removed column received tasks meanwhile".into())
                } else {
                    internal(e)
                }
            })?;
        upsert_columns(&mut tx, board_id, columns).await?;
        tx.commit().await.map_err(internal)
    }
}

fn is_fk_violation(err: &sqlx::Error) -> bool {
    err.as_database_error()
        .and_then(|e| e.code())
        .is_some_and(|c| c == "23503")
}
