use anyhow::Result;
use async_trait::async_trait;
use reqwest::Client;
use tokio_stream::Stream;

use crate::provider::Provider;
use crate::types::{ChatRequest, ChatResponse, StreamChunk};

pub struct OllamaProvider {
    client: Client,
    base_url: String,
}

impl OllamaProvider {
    pub fn new() -> Self {
        Self {
            client: Client::new(),
            base_url: "http://localhost:11434".to_string(),
        }
    }
}

#[async_trait]
impl Provider for OllamaProvider {
    async fn chat(&self, request: ChatRequest) -> Result<ChatResponse> {
        // Simplified Ollama implementation
        Ok(ChatResponse {
            content: "Ollama provider not fully implemented yet".to_string(),
            stop_reason: Some("not_implemented".to_string()),
            usage: None,
        })
    }

    async fn chat_stream(
        &self,
        _request: ChatRequest,
    ) -> Result<Box<dyn Stream<Item = Result<StreamChunk>> + Send + Unpin>> {
        unimplemented!("Streaming not yet implemented for Ollama")
    }
}
