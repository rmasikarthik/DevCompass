use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum AiTask {
    ExplainConcept,
    ExplainCode,
    GiveHint,
    ReviewCode,
    ExplainDiagnostic,
    GenerateExercise,
    EvaluateUnderstanding,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProviderRequest {
    pub request_id: Uuid,
    pub task: AiTask,
    pub system_prompt: String,
    pub user_prompt: String,
    /// Minimum lesson/editor context required for this request.
    pub context: serde_json::Value,
}

impl ProviderRequest {
    pub fn new(
        task: AiTask,
        system_prompt: impl Into<String>,
        user_prompt: impl Into<String>,
        context: serde_json::Value,
    ) -> Self {
        Self {
            request_id: Uuid::new_v4(),
            task,
            system_prompt: system_prompt.into(),
            user_prompt: user_prompt.into(),
            context,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProviderResponse {
    pub request_id: Uuid,
    pub text: String,
    pub model_id: String,
    pub provider_id: String,
    pub usage: Option<TokenUsage>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TokenUsage {
    pub input_tokens: Option<u64>,
    pub output_tokens: Option<u64>,
}

#[derive(Debug, thiserror::Error)]
pub enum ProviderError {
    #[error("provider is not configured: {0}")]
    NotConfigured(String),
    #[error("provider request failed: {0}")]
    RequestFailed(String),
    #[error("provider response could not be parsed: {0}")]
    InvalidResponse(String),
    #[error("provider request timed out")]
    Timeout,
}

#[async_trait]
pub trait AiProvider: Send + Sync {
    fn provider_id(&self) -> &str;

    async fn complete(
        &self,
        request: ProviderRequest,
    ) -> Result<ProviderResponse, ProviderError>;
}
