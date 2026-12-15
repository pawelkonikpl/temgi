use async_trait::async_trait;
use chrono::{DateTime, Utc};
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use super::internal;
use crate::domain::{
    Comment, Criterion, CriterionPatch, DomainError, DomainResult, NewComment, TaskDetailsRepo,
};

#[derive(FromRow)]
struct CriterionRow {
    id: Uuid,
    text: String,
    done: bool,
    created_at: DateTime<Utc>,
}

impl From<CriterionRow> for Criterion {
    fn from(r: CriterionRow) -> Self {
        Criterion {
            id: r.id,
            text: r.text,
            done: r.done,
            created_at: r.created_at,
        }
    }
}

#[derive(FromRow)]
struct CommentRow {
    id: Uuid,
    author: String,
    author_id: Option<String>,
    body: String,
    created_at: DateTime<Utc>,
}

impl From<CommentRow> for Comment {
    fn from(r: CommentRow) -> Self {
        Comment {
            id: r.id,
            author: r.author,
            author_id: r.author_id,
            body: r.body,
            created_at: r.created_at,
        }
    }
}

fn criterion_not_found(id: Uuid) -> DomainError {
    DomainError::NotFound(format!("criterion {id}"))
}

pub struct PgTaskDetailsRepo {
    pool: PgPool,
}

impl PgTaskDetailsRepo {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl TaskDetailsRepo for PgTaskDetailsRepo {
    async fn criteria(&self, task_id: Uuid) -> DomainResult<Vec<Criterion>> {
        let rows: Vec<CriterionRow> = sqlx::query_as(
            "SELECT id, text, done, created_at FROM task_criteria WHERE task_id = $1 ORDER BY seq",
        )
        .bind(task_id)
        .fetch_all(&self.pool)
        .await
        .map_err(internal)?;
        Ok(rows.into_iter().map(Criterion::from).collect())
    }

    async fn add_criterion(&self, task_id: Uuid, text: &str) -> DomainResult<Criterion> {
        let row: CriterionRow = sqlx::query_as(
            "INSERT INTO task_criteria (id, task_id, text) VALUES ($1, $2, $3) \
             RETURNING id, text, done, created_at",
        )
        .bind(Uuid::new_v4())
        .bind(task_id)
        .bind(text)
        .fetch_one(&self.pool)
        .await
        .map_err(internal)?;
        Ok(row.into())
    }

    async fn update_criterion(
        &self,
        task_id: Uuid,
        id: Uuid,
        patch: &CriterionPatch,
    ) -> DomainResult<Criterion> {
        let row: Option<CriterionRow> = sqlx::query_as(
            "UPDATE task_criteria SET text = COALESCE($3, text), done = COALESCE($4, done) \
             WHERE id = $1 AND task_id = $2 RETURNING id, text, done, created_at",
        )
        .bind(id)
        .bind(task_id)
        .bind(&patch.text)
        .bind(patch.done)
        .fetch_optional(&self.pool)
        .await
        .map_err(internal)?;
        row.map(Criterion::from)
            .ok_or_else(|| criterion_not_found(id))
    }

    async fn delete_criterion(&self, task_id: Uuid, id: Uuid) -> DomainResult<()> {
        let done = sqlx::query("DELETE FROM task_criteria WHERE id = $1 AND task_id = $2")
            .bind(id)
            .bind(task_id)
            .execute(&self.pool)
            .await
            .map_err(internal)?;
        if done.rows_affected() == 0 {
            return Err(criterion_not_found(id));
        }
        Ok(())
    }

    async fn comments(&self, task_id: Uuid) -> DomainResult<Vec<Comment>> {
        let rows: Vec<CommentRow> = sqlx::query_as(
            "SELECT id, author, author_id, body, created_at FROM task_comments WHERE task_id = $1 ORDER BY seq",
        )
        .bind(task_id)
        .fetch_all(&self.pool)
        .await
        .map_err(internal)?;
        Ok(rows.into_iter().map(Comment::from).collect())
    }

    async fn add_comment(&self, task_id: Uuid, comment: &NewComment) -> DomainResult<Comment> {
        let row: CommentRow = sqlx::query_as(
            "INSERT INTO task_comments (id, task_id, author, author_id, body) VALUES ($1, $2, $3, $4, $5) \
             RETURNING id, author, author_id, body, created_at",
        )
        .bind(Uuid::new_v4())
        .bind(task_id)
        .bind(&comment.author)
        .bind(&comment.author_id)
        .bind(&comment.body)
        .fetch_one(&self.pool)
        .await
        .map_err(internal)?;
        Ok(row.into())
    }
}
