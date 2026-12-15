use async_trait::async_trait;
use chrono::{DateTime, Utc};
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use super::{internal, is_unique_violation};
use crate::domain::{
    Channel, ChatRepo, DomainError, DomainResult, Message, NewMessage, PinOutcome, Thread,
};

/// Message column list (alias `m`); a macro so queries stay `&'static str`.
macro_rules! msg_columns {
    () => {
        "m.id, m.channel_id, m.parent_id, m.author, m.author_id, m.body, m.created_at"
    };
}

#[derive(FromRow)]
struct ChannelRow {
    id: Uuid,
    name: String,
    created_at: DateTime<Utc>,
}

#[derive(FromRow)]
struct MessageRow {
    id: Uuid,
    channel_id: Uuid,
    parent_id: Option<Uuid>,
    author: String,
    author_id: Option<String>,
    body: String,
    created_at: DateTime<Utc>,
}

#[derive(FromRow)]
struct PinnedRootRow {
    #[sqlx(flatten)]
    msg: MessageRow,
    channel: String,
    pinned_at: DateTime<Utc>,
}

impl From<ChannelRow> for Channel {
    fn from(r: ChannelRow) -> Self {
        Channel {
            id: r.id,
            name: r.name,
            created_at: r.created_at,
        }
    }
}

impl From<MessageRow> for Message {
    fn from(r: MessageRow) -> Self {
        Message {
            id: r.id,
            channel_id: r.channel_id,
            parent_id: r.parent_id,
            author: r.author,
            author_id: r.author_id,
            body: r.body,
            created_at: r.created_at,
        }
    }
}

pub struct PgChatRepo {
    pool: PgPool,
}

impl PgChatRepo {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    async fn replies(&self, root_id: Uuid) -> DomainResult<Vec<Message>> {
        let sql = concat!(
            "SELECT ",
            msg_columns!(),
            " FROM messages m WHERE m.parent_id = $1 ORDER BY m.seq"
        );
        let rows: Vec<MessageRow> = sqlx::query_as(sql)
            .bind(root_id)
            .fetch_all(&self.pool)
            .await
            .map_err(internal)?;
        Ok(rows.into_iter().map(Message::from).collect())
    }
}

#[async_trait]
impl ChatRepo for PgChatRepo {
    async fn create_channel(&self, name: &str) -> DomainResult<Channel> {
        let res: Result<ChannelRow, _> = sqlx::query_as(
            "INSERT INTO channels (id, name) VALUES ($1, $2) RETURNING id, name, created_at",
        )
        .bind(Uuid::new_v4())
        .bind(name)
        .fetch_one(&self.pool)
        .await;
        match res {
            Ok(row) => Ok(row.into()),
            Err(e) if is_unique_violation(&e) => Err(DomainError::Conflict(format!(
                "channel '{name}' already exists"
            ))),
            Err(e) => Err(internal(e)),
        }
    }

    async fn list_channels(&self) -> DomainResult<Vec<Channel>> {
        let rows: Vec<ChannelRow> =
            sqlx::query_as("SELECT id, name, created_at FROM channels ORDER BY name")
                .fetch_all(&self.pool)
                .await
                .map_err(internal)?;
        Ok(rows.into_iter().map(Channel::from).collect())
    }

    async fn channel_by_name(&self, name: &str) -> DomainResult<Channel> {
        let row: Option<ChannelRow> =
            sqlx::query_as("SELECT id, name, created_at FROM channels WHERE name = $1")
                .bind(name)
                .fetch_optional(&self.pool)
                .await
                .map_err(internal)?;
        row.map(Channel::from)
            .ok_or_else(|| DomainError::NotFound(format!("channel '{name}'")))
    }

    async fn insert_message(&self, channel_id: Uuid, msg: &NewMessage) -> DomainResult<Message> {
        let row: MessageRow = sqlx::query_as(
            "INSERT INTO messages AS m (id, channel_id, parent_id, author, author_id, body) \
             VALUES ($1, $2, $3, $4, $5, $6) RETURNING m.id, m.channel_id, m.parent_id, m.author, m.author_id, m.body, m.created_at",
        )
        .bind(Uuid::new_v4())
        .bind(channel_id)
        .bind(msg.parent_id)
        .bind(msg.author.trim())
        .bind(&msg.author_id)
        .bind(msg.body.trim())
        .fetch_one(&self.pool)
        .await
        .map_err(internal)?;
        Ok(row.into())
    }

    async fn list_messages(&self, channel_id: Uuid) -> DomainResult<Vec<Message>> {
        let sql = concat!(
            "SELECT ",
            msg_columns!(),
            " FROM messages m WHERE m.channel_id = $1 ORDER BY m.seq"
        );
        let rows: Vec<MessageRow> = sqlx::query_as(sql)
            .bind(channel_id)
            .fetch_all(&self.pool)
            .await
            .map_err(internal)?;
        Ok(rows.into_iter().map(Message::from).collect())
    }

    async fn get_message(&self, id: Uuid) -> DomainResult<Message> {
        let sql = concat!(
            "SELECT ",
            msg_columns!(),
            " FROM messages m WHERE m.id = $1"
        );
        let row: Option<MessageRow> = sqlx::query_as(sql)
            .bind(id)
            .fetch_optional(&self.pool)
            .await
            .map_err(internal)?;
        row.map(Message::from)
            .ok_or_else(|| DomainError::NotFound(format!("message {id}")))
    }

    async fn pin(&self, task_id: Uuid, message_id: Uuid) -> DomainResult<PinOutcome> {
        let res = sqlx::query(
            "INSERT INTO task_pins (task_id, message_id) VALUES ($1, $2) ON CONFLICT DO NOTHING",
        )
        .bind(task_id)
        .bind(message_id)
        .execute(&self.pool)
        .await
        .map_err(internal)?;
        Ok(if res.rows_affected() == 1 {
            PinOutcome::Created
        } else {
            PinOutcome::AlreadyPinned
        })
    }

    async fn pinned_threads(&self, task_id: Uuid) -> DomainResult<Vec<Thread>> {
        let sql = concat!(
            "SELECT ",
            msg_columns!(),
            ", c.name AS channel, p.pinned_at FROM task_pins p ",
            "JOIN messages m ON m.id = p.message_id JOIN channels c ON c.id = m.channel_id ",
            "WHERE p.task_id = $1 ORDER BY p.seq"
        );
        let roots: Vec<PinnedRootRow> = sqlx::query_as(sql)
            .bind(task_id)
            .fetch_all(&self.pool)
            .await
            .map_err(internal)?;
        let mut threads = Vec::with_capacity(roots.len());
        for r in roots {
            let replies = self.replies(r.msg.id).await?;
            threads.push(Thread {
                channel: r.channel,
                pinned_at: r.pinned_at,
                root: r.msg.into(),
                replies,
            });
        }
        Ok(threads)
    }
}
