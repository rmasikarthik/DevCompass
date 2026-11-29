use ai_provider_core::{
    AiProvider, AiTask, ProviderError, ProviderRegistry, ProviderRequest, ProviderResponse,
};
use async_trait::async_trait;
use std::sync::Arc;

struct FakeProvider;

#[async_trait]
impl AiProvider for FakeProvider {
    fn provider_id(&self) -> &str {
        "fake"
    }

    async fn complete(
        &self,
        request: ProviderRequest,
    ) -> Result<ProviderResponse, ProviderError> {
        Ok(ProviderResponse {
            request_id: request.request_id,
            text: "Try explaining the result in your own words.".to_string(),
            model_id: "fake-model".to_string(),
            provider_id: "fake".to_string(),
            usage: None,
        })
    }
}

#[tokio::test]
async fn registry_returns_registered_provider() {
    let mut registry = ProviderRegistry::new();
    registry.register(Arc::new(FakeProvider));

    let provider = registry.get("fake").expect("provider should be registered");
    let response = provider
        .complete(ProviderRequest::new(
            AiTask::GiveHint,
            "You are a patient programming tutor.",
            "Give me a hint about variables.",
            serde_json::json!({"language": "rust"}),
        ))
        .await
        .expect("fake provider should respond");

    assert_eq!(response.provider_id, "fake");
    assert_eq!(response.model_id, "fake-model");
    assert!(response.text.contains("own words"));
}

#[test]
fn registry_reports_unknown_provider() {
    let registry = ProviderRegistry::new();
    assert!(matches!(
        registry.get("missing"),
        Err(ProviderError::NotConfigured(_))
    ));
}
