use async_trait::async_trait;
use chrono::{DateTime, Utc};
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use super::{internal, is_unique_violation};
use crate::domain::{
    DomainError, DomainResult, Segment, Transcript, TranscriptRepo, TranscriptStatus,
};

macro_rules! select_transcripts {
    () => {
        "SELECT t.id, c.name AS channel, t.started_by, t.started_at, t.ended_at, t.status, \
         t.summary FROM transcripts t JOIN channels c ON c.id = t.channel_id "
    };
}

#[derive(FromRow)]
struct TranscriptRow {
    id: Uuid,
    channel: String,
    started_by: String,
    started_at: DateTime<Utc>,
    ended_at: Option<DateTime<Utc>>,
    status: String,
    summary: Option<String>,
}

impl TranscriptRow {
    fn into_transcript(self, segments: Vec<Segment>) -> DomainResult<Transcript> {
        Ok(Transcript {
            id: self.id,
            channel: self.channel,
            started_by: self.started_by,
            started_at: self.started_at,
            ended_at: self.ended_at,
            status: self.status.parse()?,
            summary: self.summary,
            segments,
        })
    }
}

#[derive(FromRow)]
struct SegmentRow {
    author: String,
    author_id: String,
    started_at: DateTime<Utc>,
    text: String,
}

pub struct PgTranscriptRepo {
    pool: PgPool,
}

impl PgTranscriptRepo {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    async fn segments(&self, id: Uuid) -> DomainResult<Vec<Segment>> {
        let sql = "SELECT author, author_id, started_at, text FROM transcript_segments \
                   WHERE transcript_id = $1 ORDER BY started_at, seq";
        let rows: Vec<SegmentRow> = sqlx::query_as(sql)
            .bind(id)
            .fetch_all(&self.pool)
            .await
            .map_err(internal)?;
        Ok(rows
            .into_iter()
            .map(|r| Segment {
                author: r.author,
                author_id: r.author_id,
                started_at: r.started_at,
                text: r.text,
            })
            .collect())
    }

    async fn with_segments(&self, rows: Vec<TranscriptRow>) -> DomainResult<Vec<Transcript>> {
        let mut out = Vec::with_capacity(rows.len());
        for row in rows {
            let segments = self.segments(row.id).await?;
            out.push(row.into_transcript(segments)?);
        }
        Ok(out)
    }
}

#[async_trait]
impl TranscriptRepo for PgTranscriptRepo {
    async fn create(
        &self,
        channel_id: Uuid,
        started_by: &str,
        started_by_id: &str,
    ) -> DomainResult<Transcript> {
        let id = Uuid::new_v4();
        let sql = "INSERT INTO transcripts (id, channel_id, started_by, started_by_id) \
                   VALUES ($1, $2, $3, $4)";
        sqlx::query(sql)
            .bind(id)
            .bind(channel_id)
            .bind(started_by)
            .bind(started_by_id)
            .execute(&self.pool)
            .await
            .map_err(|e| {
                if is_unique_violation(&e) {
                    DomainError::Conflict("transcription is already on in this huddle".into())
                } else {
                    internal(e)
                }
            })?;
        self.get(id).await
    }

    async fn recording(&self, channel_id: Uuid) -> DomainResult<Option<Transcript>> {
        let sql = concat!(
            select_transcripts!(),
            "WHERE t.channel_id = $1 AND t.status = 'recording'"
        );
        let row: Option<TranscriptRow> = sqlx::query_as(sql)
            .bind(channel_id)
            .fetch_optional(&self.pool)
            .await
            .map_err(internal)?;
        row.map(|r| r.into_transcript(Vec::new())).transpose()
    }

    async fn get(&self, id: Uuid) -> DomainResult<Transcript> {
        let sql = concat!(select_transcripts!(), "WHERE t.id = $1");
        let row: Option<TranscriptRow> = sqlx::query_as(sql)
            .bind(id)
            .fetch_optional(&self.pool)
            .await
            .map_err(internal)?;
        let row = row.ok_or_else(|| DomainError::NotFound(format!("transcript {id}")))?;
        let segments = self.segments(id).await?;
        row.into_transcript(segments)
    }

    async fn list(&self, channel_id: Uuid) -> DomainResult<Vec<Transcript>> {
        let sql = concat!(
            select_transcripts!(),
            "WHERE t.channel_id = $1 ORDER BY t.started_at DESC"
        );
        let rows: Vec<TranscriptRow> = sqlx::query_as(sql)
            .bind(channel_id)
            .fetch_all(&self.pool)
            .await
            .map_err(internal)?;
        rows.into_iter()
            .map(|r| r.into_transcript(Vec::new()))
            .collect()
    }

    async fn add_segment(&self, id: Uuid, segment: &Segment) -> DomainResult<()> {
        let sql = "INSERT INTO transcript_segments (id, transcript_id, author, author_id, started_at, text) \
                   VALUES ($1, $2, $3, $4, $5, $6)";
        sqlx::query(sql)
            .bind(Uuid::new_v4())
            .bind(id)
            .bind(&segment.author)
            .bind(&segment.author_id)
            .bind(segment.started_at)
            .bind(&segment.text)
            .execute(&self.pool)
            .await
            .map_err(internal)?;
        Ok(())
    }

    async fn stop(&self, id: Uuid, at: DateTime<Utc>) -> DomainResult<bool> {
        let sql = "UPDATE transcripts SET status = 'processing', ended_at = $2 \
                   WHERE id = $1 AND status = 'recording'";
        let done = sqlx::query(sql)
            .bind(id)
            .bind(at)
            .execute(&self.pool)
            .await
            .map_err(internal)?;
        Ok(done.rows_affected() == 1)
    }

    async fn finish(
        &self,
        id: Uuid,
        status: TranscriptStatus,
        summary: Option<&str>,
    ) -> DomainResult<()> {
        let sql =
            "UPDATE transcripts SET status = $2, summary = COALESCE($3, summary) WHERE id = $1";
        sqlx::query(sql)
            .bind(id)
            .bind(status.as_str())
            .bind(summary)
            .execute(&self.pool)
            .await
            .map_err(internal)?;
        Ok(())
    }

    async fn pin(&self, task_id: Uuid, transcript_id: Uuid) -> DomainResult<bool> {
        let sql = "INSERT INTO task_transcripts (task_id, transcript_id) VALUES ($1, $2) \
                   ON CONFLICT DO NOTHING";
        let done = sqlx::query(sql)
            .bind(task_id)
            .bind(transcript_id)
            .execute(&self.pool)
            .await
            .map_err(internal)?;
        Ok(done.rows_affected() == 1)
    }

    async fn pinned(&self, task_id: Uuid) -> DomainResult<Vec<Transcript>> {
        let sql = concat!(
            select_transcripts!(),
            "JOIN task_transcripts p ON p.transcript_id = t.id WHERE p.task_id = $1 ORDER BY p.pinned_at"
        );
        let rows: Vec<TranscriptRow> = sqlx::query_as(sql)
            .bind(task_id)
            .fetch_all(&self.pool)
            .await
            .map_err(internal)?;
        self.with_segments(rows).await
    }
}
