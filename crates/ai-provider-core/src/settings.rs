use serde::{Deserialize, Serialize};

/// A descriptive access category, not a guarantee of permanent free availability.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ProviderCategory {
    FreeTier,
    Paid,
    Local,
    Custom,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProviderDescriptor {
    pub id: String,
    pub display_name: String,
    pub category: ProviderCategory,
    pub model_id: String,
    pub endpoint: Option<String>,
    /// Reference to an OS keychain item. Never store the credential itself here.
    pub credential_ref: Option<String>,
    pub supports_streaming: bool,
    pub enabled: bool,
    pub terms_url: Option<String>,
    pub quota_note: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserAiSettings {
    pub active_provider_id: String,
    pub active_model_id: String,
    /// Ordered fallback provider IDs. Cross-category fallback requires consent.
    pub fallback_provider_ids: Vec<String>,
    pub allow_cloud_providers: bool,
    pub prefer_local_when_available: bool,
}

impl Default for UserAiSettings {
    fn default() -> Self {
        Self {
            active_provider_id: "pi".to_string(),
            active_model_id: String::new(),
            fallback_provider_ids: Vec::new(),
            allow_cloud_providers: true,
            prefer_local_when_available: false,
        }
    }
}
