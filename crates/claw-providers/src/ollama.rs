use anyhow::Result;
use async_trait::async_trait;
use reqwest::Client;
use serde::{Deserialize, Serialize};
use tokio_stream::Stream;

use crate::provider::Provider;
use crate::types::{ChatRequest, ChatResponse, MessageRole, StreamChunk, Usage};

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

#[derive(Serialize)]
struct OllamaRequest {
    model: String,
    prompt: String,
    stream: bool,
}

#[derive(Deserialize)]
struct OllamaResponse {
    response: String,
    done: bool,
    #[serde(default)]
    context: Option<Vec<i32>>,
}

#[async_trait]
impl Provider for OllamaProvider {
    async fn chat(&self, request: ChatRequest) -> Result<ChatResponse> {
        // Combine all messages into a single prompt
        let mut prompt = String::new();
        
        for msg in &request.messages {
            match msg.role {
                MessageRole::System => {
                    prompt.push_str(&format!("System: {}\n\n", msg.content));
                }
                MessageRole::User => {
                    prompt.push_str(&format!("User: {}\n\n", msg.content));
                }
                MessageRole::Assistant => {
                    prompt.push_str(&format!("Assistant: {}\n\n", msg.content));
                }
            }
        }
        
        prompt.push_str("Assistant: ");

        let ollama_req = OllamaRequest {
            model: request.model,
            prompt,
            stream: false,
        };

        let response = self
            .client
            .post(format!("{}/api/generate", self.base_url))
            .json(&ollama_req)
            .send()
            .await?;

        if !response.status().is_success() {
            let status = response.status();
            let error_text = response.text().await.unwrap_or_else(|_| "Unknown error".to_string());
            return Err(anyhow::anyhow!(
                "Ollama API request failed with status {}: {}",
                status,
                error_text
            ));
        }

        let ollama_response: OllamaResponse = response.json().await?;

        Ok(ChatResponse {
            content: ollama_response.response,
            stop_reason: if ollama_response.done {
                Some("stop".to_string())
            } else {
                None
            },
            usage: None, // Ollama doesn't provide token usage in the same way
        })
    }

    async fn chat_stream(
        &self,
        _request: ChatRequest,
    ) -> Result<Box<dyn Stream<Item = Result<StreamChunk>> + Send + Unpin>> {
        unimplemented!("Streaming not yet implemented for Ollama")
    }
}
