use axum::http::request::Parts;
use rmcp::{
    ServerHandler,
    handler::server::{tool::Extension, wrapper::Parameters},
    tool, tool_handler, tool_router,
};
use uuid::Uuid;

use super::args::{
    BoardArgs, ChannelArgs, ListTasksArgs, PinThreadArgs, PinTranscriptArgs, PostMessageArgs,
    TaskKeyArgs, TranscriptArgs,
};
use crate::domain::{
    CurrentUser, DomainError, NewMessage, PinOutcome, TaskFilter, normalize_label,
};
use crate::service::{
    Services, render_boards, render_context, render_sprints, render_task_list, render_transcript,
    render_transcript_list,
};

#[derive(Clone)]
pub struct TemgiMcp {
    services: Services,
}

impl TemgiMcp {
    pub fn new(services: Services) -> Self {
        Self { services }
    }
}

/// The user the auth guard put on the HTTP request that carried this tool call.
fn signed_in(parts: &Parts) -> Result<CurrentUser, String> {
    parts
        .extensions
        .get::<CurrentUser>()
        .cloned()
        .ok_or_else(|| "not authenticated".to_string())
}

fn parse_id(field: &str, raw: &str) -> Result<Uuid, String> {
    raw.parse()
        .map_err(|_| format!("{field} is not a valid UUID"))
}

#[tool_router]
impl TemgiMcp {
    #[tool(
        description = "List Temgi boards with their columns. Column keys are the valid task statuses of that board."
    )]
    async fn list_boards(&self, Extension(parts): Extension<Parts>) -> Result<String, String> {
        let user = signed_in(&parts)?;
        let boards = self
            .services
            .boards
            .list(&user)
            .await
            .map_err(|e| e.to_string())?;
        Ok(render_boards(&boards))
    }

    #[tool(
        description = "List the sprints of a board with id, state, dates and progress (tasks in the board's last column count as completed)."
    )]
    async fn list_sprints(
        &self,
        Extension(parts): Extension<Parts>,
        Parameters(args): Parameters<BoardArgs>,
    ) -> Result<String, String> {
        let user = signed_in(&parts)?;
        let sprints = self
            .services
            .sprints
            .list(&user, &args.board)
            .await
            .map_err(|e| e.to_string())?;
        Ok(render_sprints(&sprints))
    }

    #[tool(
        description = "List Temgi tasks with key, board, status, assignee, priority and labels."
    )]
    async fn list_tasks(
        &self,
        Extension(parts): Extension<Parts>,
        Parameters(args): Parameters<ListTasksArgs>,
    ) -> Result<String, String> {
        let user = signed_in(&parts)?;
        let sprint = args
            .sprint
            .as_deref()
            .map(|s| parse_id("sprint", s))
            .transpose()?;
        let filter = TaskFilter {
            board: args.board,
            status: args.status,
            sprint,
            priority: args
                .priority
                .as_deref()
                .map(str::parse)
                .transpose()
                .map_err(|e: DomainError| e.to_string())?,
            label: args
                .label
                .as_deref()
                .map(normalize_label)
                .transpose()
                .map_err(|e| e.to_string())?,
        };
        let tasks = self
            .services
            .tasks
            .list(&user, filter)
            .await
            .map_err(|e| e.to_string())?;
        Ok(render_task_list(&tasks))
    }

    #[tool(
        description = "Get the full context of a task: its fields plus every chat thread pinned to it, as Markdown."
    )]
    async fn get_task_context(
        &self,
        Extension(parts): Extension<Parts>,
        Parameters(args): Parameters<TaskKeyArgs>,
    ) -> Result<String, String> {
        let user = signed_in(&parts)?;
        let ctx = self
            .services
            .context
            .get(&user, &args.task_key)
            .await
            .map_err(|e| e.to_string())?;
        Ok(render_context(&ctx))
    }

    #[tool(
        description = "Post a message to a channel as the signed-in user, optionally as a reply in a thread. Returns the message id."
    )]
    async fn post_message(
        &self,
        Extension(parts): Extension<Parts>,
        Parameters(args): Parameters<PostMessageArgs>,
    ) -> Result<String, String> {
        let user = signed_in(&parts)?;
        let parent_id = args
            .parent_id
            .as_deref()
            .map(|p| parse_id("parent_id", p))
            .transpose()?;
        let msg = NewMessage {
            author: String::new(),
            author_id: None,
            body: args.body,
            parent_id,
        };
        let saved = self
            .services
            .chat
            .post(&args.channel, &user, msg)
            .await
            .map_err(|e| e.to_string())?;
        Ok(format!("Posted message {} in #{}", saved.id, args.channel))
    }

    #[tool(
        description = "Pin a chat thread (by its root message id) to a task so it becomes part of the task context."
    )]
    async fn pin_thread(
        &self,
        Extension(parts): Extension<Parts>,
        Parameters(args): Parameters<PinThreadArgs>,
    ) -> Result<String, String> {
        let user = signed_in(&parts)?;
        let id = parse_id("message_id", &args.message_id)?;
        let outcome = self
            .services
            .chat
            .pin(&user, &args.task_key, id)
            .await
            .map_err(|e| e.to_string())?;
        Ok(match outcome {
            PinOutcome::Created => format!("Pinned thread {id} to {}", args.task_key),
            PinOutcome::AlreadyPinned => {
                format!("Thread {id} was already pinned to {}", args.task_key)
            }
        })
    }

    #[tool(description = "List the huddle transcripts of a channel, newest first, with their ids.")]
    async fn list_transcripts(
        &self,
        Parameters(args): Parameters<ChannelArgs>,
    ) -> Result<String, String> {
        let list = self.services.transcripts.list(&args.channel).await;
        Ok(render_transcript_list(&list.map_err(|e| e.to_string())?))
    }

    #[tool(
        description = "Read a huddle transcript: its summary (decisions, action items) and every utterance."
    )]
    async fn get_transcript(
        &self,
        Parameters(args): Parameters<TranscriptArgs>,
    ) -> Result<String, String> {
        let id = parse_id("transcript_id", &args.transcript_id)?;
        let t = self.services.transcripts.get(id).await;
        Ok(render_transcript(&t.map_err(|e| e.to_string())?))
    }

    #[tool(
        description = "Pin a finished huddle transcript to a task so it becomes part of the task context."
    )]
    async fn pin_transcript(
        &self,
        Extension(parts): Extension<Parts>,
        Parameters(args): Parameters<PinTranscriptArgs>,
    ) -> Result<String, String> {
        let user = signed_in(&parts)?;
        let id = parse_id("transcript_id", &args.transcript_id)?;
        let created = self
            .services
            .transcripts
            .pin(&user, &args.task_key, id)
            .await;
        Ok(match created.map_err(|e| e.to_string())? {
            true => format!("Pinned transcript {id} to {}", args.task_key),
            false => format!("Transcript {id} was already pinned to {}", args.task_key),
        })
    }
}

#[tool_handler(
    name = "temgi",
    instructions = "Temgi combines tasks and team chat. Use get_task_context to read a task with its pinned discussions."
)]
impl ServerHandler for TemgiMcp {}
