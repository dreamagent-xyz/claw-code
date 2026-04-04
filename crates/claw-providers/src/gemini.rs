use anyhow::Result;
use async_trait::async_trait;
use reqwest::Client;
use tokio_stream::Stream;

use crate::provider::Provider;
use crate::types::{ChatRequest, ChatResponse, StreamChunk};

pub struct GeminiProvider {
    api_key: String,
    client: Client,
}

impl GeminiProvider {
    pub fn new(api_key: String) -> Self {
        Self {
            api_key,
            client: Client::new(),
        }
    }
}

#[async_trait]
impl Provider for GeminiProvider {
    async fn chat(&self, request: ChatRequest) -> Result<ChatResponse> {
        // Simplified Gemini implementation
        Ok(ChatResponse {
            content: "Gemini provider not fully implemented yet".to_string(),
            stop_reason: Some("not_implemented".to_string()),
            usage: None,
        })
    }

    async fn chat_stream(
        &self,
        _request: ChatRequest,
    ) -> Result<Box<dyn Stream<Item = Result<StreamChunk>> + Send + Unpin>> {
        unimplemented!("Streaming not yet implemented for Gemini")
    }
}
