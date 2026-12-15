use async_trait::async_trait;
use chrono::{DateTime, NaiveDate, Utc};
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use super::{internal, is_unique_violation};
use crate::domain::{DomainError, DomainResult, Sprint, SprintDraft, SprintRepo};

/// Sprint select list with task counts; "completed" means the task sits in the
/// board's last column. A macro so queries stay `&'static str`.
macro_rules! select_sprints {
    () => {
        "SELECT s.id, b.slug AS board, s.name, s.start_date, s.end_date, s.state, s.created_at, \
         COUNT(t.id) AS task_count, \
         COUNT(t.id) FILTER (WHERE c.position = \
             (SELECT max(position) FROM board_columns WHERE board_id = s.board_id)) AS completed_count \
         FROM sprints s JOIN boards b ON b.id = s.board_id \
         LEFT JOIN tasks t ON t.sprint_id = s.id \
         LEFT JOIN board_columns c ON c.id = t.column_id "
    };
}

/// Grouped by board (creation order); within a board active first, then planned by
/// start date, then closed by end date (newest first).
macro_rules! order_sprints {
    () => {
        "GROUP BY s.id, b.slug, b.created_at, b.id \
         ORDER BY b.created_at, b.id, CASE s.state WHEN 'active' THEN 0 WHEN 'planned' THEN 1 ELSE 2 END, \
         CASE WHEN s.state = 'planned' THEN s.start_date END ASC, \
         CASE WHEN s.state = 'closed' THEN s.end_date END DESC, s.created_at"
    };
}

const ONE_ACTIVE: &str = "a board can have only one active sprint";

#[derive(FromRow)]
struct SprintRow {
    id: Uuid,
    board: String,
    name: String,
    start_date: NaiveDate,
    end_date: NaiveDate,
    state: String,
    created_at: DateTime<Utc>,
    task_count: i64,
    completed_count: i64,
}

impl TryFrom<SprintRow> for Sprint {
    type Error = DomainError;
    fn try_from(r: SprintRow) -> DomainResult<Self> {
        Ok(Sprint {
            id: r.id,
            board: r.board,
            name: r.name,
            start_date: r.start_date,
            end_date: r.end_date,
            state: r.state.parse()?,
            task_count: r.task_count,
            completed_count: r.completed_count,
            created_at: r.created_at,
        })
    }
}

fn write_error(err: sqlx::Error) -> DomainError {
    if is_unique_violation(&err) {
        DomainError::Conflict(ONE_ACTIVE.into())
    } else {
        internal(err)
    }
}

pub struct PgSprintRepo {
    pool: PgPool,
}

impl PgSprintRepo {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl SprintRepo for PgSprintRepo {
    async fn create(&self, board_id: Uuid, sprint: &SprintDraft) -> DomainResult<Sprint> {
        let id = Uuid::new_v4();
        sqlx::query(
            "INSERT INTO sprints (id, board_id, name, start_date, end_date, state) \
             VALUES ($1, $2, $3, $4, $5, $6)",
        )
        .bind(id)
        .bind(board_id)
        .bind(&sprint.name)
        .bind(sprint.start_date)
        .bind(sprint.end_date)
        .bind(sprint.state.as_str())
        .execute(&self.pool)
        .await
        .map_err(write_error)?;
        self.get(id).await
    }

    async fn list(&self, board_id: Option<Uuid>) -> DomainResult<Vec<Sprint>> {
        let sql = concat!(
            select_sprints!(),
            "WHERE ($1::uuid IS NULL OR s.board_id = $1) ",
            order_sprints!()
        );
        let rows: Vec<SprintRow> = sqlx::query_as(sql)
            .bind(board_id)
            .fetch_all(&self.pool)
            .await
            .map_err(internal)?;
        rows.into_iter().map(Sprint::try_from).collect()
    }

    async fn get(&self, id: Uuid) -> DomainResult<Sprint> {
        let sql = concat!(select_sprints!(), "WHERE s.id = $1 GROUP BY s.id, b.slug");
        let row: Option<SprintRow> = sqlx::query_as(sql)
            .bind(id)
            .fetch_optional(&self.pool)
            .await
            .map_err(internal)?;
        row.ok_or_else(|| DomainError::NotFound(format!("sprint {id}")))?
            .try_into()
    }

    async fn update(&self, id: Uuid, sprint: &SprintDraft) -> DomainResult<Sprint> {
        let result = sqlx::query(
            "UPDATE sprints SET name = $2, start_date = $3, end_date = $4, state = $5 WHERE id = $1",
        )
        .bind(id)
        .bind(&sprint.name)
        .bind(sprint.start_date)
        .bind(sprint.end_date)
        .bind(sprint.state.as_str())
        .execute(&self.pool)
        .await
        .map_err(write_error)?;
        if result.rows_affected() == 0 {
            return Err(DomainError::NotFound(format!("sprint {id}")));
        }
        self.get(id).await
    }
}
