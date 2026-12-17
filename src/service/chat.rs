use std::sync::Arc;

use uuid::Uuid;

use super::access::BoardGate;
use crate::domain::{
    Channel, ChatRepo, CurrentUser, DomainError, DomainResult, Message, NewMessage, PinOutcome,
    validate_channel_name, validate_new_message,
};

#[derive(Clone)]
pub struct ChatService {
    chat: Arc<dyn ChatRepo>,
    tasks: BoardGate,
}

impl ChatService {
    pub fn new(chat: Arc<dyn ChatRepo>, tasks: BoardGate) -> Self {
        Self { chat, tasks }
    }

    pub async fn create_channel(&self, name: &str) -> DomainResult<Channel> {
        validate_channel_name(name)?;
        self.chat.create_channel(name).await
    }

    pub async fn list_channels(&self) -> DomainResult<Vec<Channel>> {
        self.chat.list_channels().await
    }

    /// Posts as `author`; whatever author the caller put in `msg` is replaced.
    pub async fn post(
        &self,
        channel: &str,
        author: &CurrentUser,
        mut msg: NewMessage,
    ) -> DomainResult<Message> {
        msg.author = author.name.clone();
        msg.author_id = Some(author.id.clone());
        validate_new_message(&msg)?;
        let channel = self.chat.channel_by_name(channel).await?;
        if let Some(parent_id) = msg.parent_id {
            self.check_parent(channel.id, parent_id).await?;
        }
        self.chat.insert_message(channel.id, &msg).await
    }

    pub async fn list_messages(&self, channel: &str) -> DomainResult<Vec<Message>> {
        let channel = self.chat.channel_by_name(channel).await?;
        self.chat.list_messages(channel.id).await
    }

    /// Pins the thread rooted at `message_id` to the task.
    pub async fn pin(
        &self,
        user: &CurrentUser,
        task_key: &str,
        message_id: Uuid,
    ) -> DomainResult<PinOutcome> {
        let task = self.tasks.task(user, task_key).await?;
        let message = self.chat.get_message(message_id).await?;
        if message.parent_id.is_some() {
            return Err(DomainError::Validation(
                "only a thread's root message can be pinned, not a reply".into(),
            ));
        }
        self.chat.pin(task.id, message.id).await
    }

    /// A reply must point at a root message in the same channel.
    async fn check_parent(&self, channel_id: Uuid, parent_id: Uuid) -> DomainResult<()> {
        let parent = self
            .chat
            .get_message(parent_id)
            .await
            .map_err(|e| match e {
                DomainError::NotFound(_) => {
                    DomainError::Validation("parent message not found".into())
                }
                other => other,
            })?;
        if parent.channel_id != channel_id {
            return Err(DomainError::Validation(
                "parent message is in another channel".into(),
            ));
        }
        if parent.parent_id.is_some() {
            return Err(DomainError::Validation(
                "replies must point at a thread's root message".into(),
            ));
        }
        Ok(())
    }
}
