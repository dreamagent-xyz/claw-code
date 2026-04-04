use anyhow::Result;
use async_trait::async_trait;
use tokio_stream::Stream;

use crate::types::{ChatRequest, ChatResponse, StreamChunk};
use crate::{anthropic, gemini, groq, ollama, openai};

#[derive(Debug, Clone)]
pub enum ProviderType {
    Anthropic,
    OpenAI,
    Gemini,
    Ollama,
    Groq,
}

#[async_trait]
pub trait Provider: Send + Sync {
    async fn chat(&self, request: ChatRequest) -> Result<ChatResponse>;
    async fn chat_stream(
        &self,
        request: ChatRequest,
    ) -> Result<Box<dyn Stream<Item = Result<StreamChunk>> + Send + Unpin>>;
}

pub fn create_provider(provider_type: ProviderType, api_key: String) -> Box<dyn Provider> {
    match provider_type {
        ProviderType::Anthropic => Box::new(anthropic::AnthropicProvider::new(api_key)),
        ProviderType::OpenAI => Box::new(openai::OpenAIProvider::new(api_key)),
        ProviderType::Gemini => Box::new(gemini::GeminiProvider::new(api_key)),
        ProviderType::Ollama => Box::new(ollama::OllamaProvider::new()),
        ProviderType::Groq => Box::new(groq::GroqProvider::new(api_key)),
    }
}
