use anyhow::Result;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use claw_providers::types::Message;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Session {
    pub id: Uuid,
    pub created_at: DateTime<Utc>,
    pub messages: Vec<Message>,
    pub context: Vec<String>,
    pub total_tokens: u32,
}

impl Session {
    pub fn new() -> Self {
        Self {
            id: Uuid::new_v4(),
            created_at: Utc::now(),
            messages: Vec::new(),
            context: Vec::new(),
            total_tokens: 0,
        }
    }

    pub fn add_message(&mut self, message: Message) {
        self.messages.push(message);
    }

    pub fn add_context(&mut self, context: String) {
        self.context.push(context);
    }
}

impl Default for Session {
    fn default() -> Self {
        Self::new()
    }
}

pub struct SessionManager {
    current_session: Option<Session>,
}

impl SessionManager {
    pub fn new() -> Self {
        Self {
            current_session: None,
        }
    }

    pub fn start_session(&mut self) -> &Session {
        self.current_session = Some(Session::new());
        self.current_session.as_ref().unwrap()
    }

    pub fn get_session(&self) -> Option<&Session> {
        self.current_session.as_ref()
    }

    pub fn get_session_mut(&mut self) -> Option<&mut Session> {
        self.current_session.as_mut()
    }

    pub fn end_session(&mut self) -> Option<Session> {
        self.current_session.take()
    }
}

impl Default for SessionManager {
    fn default() -> Self {
        Self::new()
    }
}
