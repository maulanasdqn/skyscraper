use serde::{Deserialize, Serialize};

use super::model::TenantPlan;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CreateTenantRequest {
    pub email: String,
    pub plan: TenantPlan,
    pub rate_limit_rpm: u32,
    pub concurrent_limit: u32,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct UpdateTenantRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub plan: Option<TenantPlan>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rate_limit_rpm: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub concurrent_limit: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub webhook_url: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ScrapeSubmitRequest {
    pub url: String,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub extract: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub script: Option<String>,
    #[serde(default)]
    pub screenshot: bool,
    #[serde(default)]
    pub include_html: bool,
    #[serde(default)]
    pub wait_ms: u64,
    #[serde(default)]
    pub headful: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub geo: Option<String>,
    pub proxy_strategy: String,
    pub profile_strategy: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct BatchScrapeRequest {
    pub jobs: Vec<ScrapeSubmitRequest>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CrawlRequest {
    pub url: String,
    #[serde(default)]
    pub max_pages: u32,
    #[serde(skip_serializing_if = "Vec::is_empty", default)]
    pub extract: Vec<String>,
}
