use async_trait::async_trait;
use chrono::{DateTime, Utc};
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use super::internal;
use crate::domain::{DomainError, DomainResult, NewTask, Task, TaskFilter, TaskKey, TaskRepo};

/// Select list shared by every task read; a macro so queries stay `&'static str`.
macro_rules! select_tasks {
    () => {
        "SELECT t.id, t.number, t.title, t.description, b.slug AS board, c.key AS status, \
         c.name AS status_name, t.assignee, t.sprint_id, t.priority, t.labels, t.created_at, t.updated_at \
         FROM tasks t JOIN boards b ON b.id = t.board_id JOIN board_columns c ON c.id = t.column_id "
    };
}

#[derive(FromRow)]
struct TaskRow {
    id: Uuid,
    number: i64,
    title: String,
    description: String,
    board: String,
    status: String,
    status_name: String,
    assignee: Option<String>,
    sprint_id: Option<Uuid>,
    priority: String,
    labels: Vec<String>,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

impl From<TaskRow> for Task {
    fn from(r: TaskRow) -> Self {
        Task {
            id: r.id,
            key: TaskKey(r.number).to_string(),
            title: r.title,
            description: r.description,
            board: r.board,
            status: r.status,
            status_name: r.status_name,
            assignee: r.assignee,
            sprint: r.sprint_id,
            // The CHECK constraint allows only valid names.
            priority: r.priority.parse().unwrap_or_default(),
            labels: r.labels,
            created_at: r.created_at,
            updated_at: r.updated_at,
        }
    }
}

/// `NewTask.sprint` is resolved and checked by the service; blank means none.
fn sprint_id(raw: Option<&str>) -> Option<Uuid> {
    raw.and_then(|s| s.parse().ok())
}

pub struct PgTaskRepo {
    pool: PgPool,
}

impl PgTaskRepo {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    /// Maps "no row" from a write to a validation error: the board/column pair did not resolve.
    async fn write_returning_number(
        &self,
        query: sqlx::query::QueryScalar<'_, sqlx::Postgres, i64, sqlx::postgres::PgArguments>,
    ) -> DomainResult<Task> {
        let number = query
            .fetch_optional(&self.pool)
            .await
            .map_err(internal)?
            .ok_or_else(|| DomainError::Validation("unknown board or status".into()))?;
        self.get(TaskKey(number)).await
    }
}

#[async_trait]
impl TaskRepo for PgTaskRepo {
    async fn create(&self, task: &NewTask) -> DomainResult<Task> {
        let sql = "INSERT INTO tasks (id, title, description, assignee, board_id, column_id, sprint_id, \
                   priority, labels) \
                   SELECT $1, $2, $3, $4, c.board_id, c.id, $7, $8, $9 FROM board_columns c \
                   JOIN boards b ON b.id = c.board_id WHERE b.slug = $5 AND c.key = $6 \
                   RETURNING number";
        let query = sqlx::query_scalar(sql)
            .bind(Uuid::new_v4())
            .bind(&task.title)
            .bind(&task.description)
            .bind(&task.assignee)
            .bind(&task.board)
            .bind(task.status.as_deref().unwrap_or_default())
            .bind(sprint_id(task.sprint.as_deref()))
            .bind(
                task.priority
                    .clone()
                    .flatten()
                    .unwrap_or_else(|| "medium".into()),
            )
            .bind(task.labels.clone().flatten().unwrap_or_default());
        self.write_returning_number(query).await
    }

    async fn list(&self, filter: &TaskFilter) -> DomainResult<Vec<Task>> {
        let sql = concat!(
            select_tasks!(),
            "WHERE ($1::text IS NULL OR b.slug = $1) AND ($2::text IS NULL OR c.key = $2) ",
            "AND ($3::uuid IS NULL OR t.sprint_id = $3) ",
            "AND ($4::text IS NULL OR t.priority = $4) AND ($5::text IS NULL OR $5 = ANY(t.labels)) ",
            "ORDER BY t.number"
        );
        let rows: Vec<TaskRow> = sqlx::query_as(sql)
            .bind(&filter.board)
            .bind(&filter.status)
            .bind(filter.sprint)
            .bind(filter.priority.map(|p| p.as_str()))
            .bind(&filter.label)
            .fetch_all(&self.pool)
            .await
            .map_err(internal)?;
        Ok(rows.into_iter().map(Task::from).collect())
    }

    async fn get(&self, key: TaskKey) -> DomainResult<Task> {
        let sql = concat!(select_tasks!(), "WHERE t.number = $1");
        let row: Option<TaskRow> = sqlx::query_as(sql)
            .bind(key.0)
            .fetch_optional(&self.pool)
            .await
            .map_err(internal)?;
        row.map(Task::from)
            .ok_or_else(|| DomainError::NotFound(format!("task {key}")))
    }

    async fn update(&self, task: &Task) -> DomainResult<Task> {
        let sql = "UPDATE tasks t SET title = $2, description = $3, assignee = $4, \
                   updated_at = $5, column_id = c.id, sprint_id = $7, priority = $8, labels = $9 \
                   FROM board_columns c \
                   WHERE t.id = $1 AND c.board_id = t.board_id AND c.key = $6 \
                   RETURNING t.number";
        let query = sqlx::query_scalar(sql)
            .bind(task.id)
            .bind(&task.title)
            .bind(&task.description)
            .bind(&task.assignee)
            .bind(task.updated_at)
            .bind(&task.status)
            .bind(task.sprint)
            .bind(task.priority.as_str())
            .bind(&task.labels);
        self.write_returning_number(query).await
    }
}
