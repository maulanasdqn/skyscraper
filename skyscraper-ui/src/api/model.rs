use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Tenant {
    pub id: String,
    pub email: String,
    pub api_key: Option<String>,
    pub plan: TenantPlan,
    pub active: bool,
    pub rate_limit_rpm: u32,
    pub concurrent_limit: u32,
    pub webhook_url: Option<String>,
    pub created_at: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum TenantPlan {
    Free,
    Starter,
    Pro,
    Business,
}

impl std::fmt::Display for TenantPlan {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            TenantPlan::Free => write!(f, "free"),
            TenantPlan::Starter => write!(f, "starter"),
            TenantPlan::Pro => write!(f, "pro"),
            TenantPlan::Business => write!(f, "business"),
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Job {
    pub id: String,
    pub tenant_id: String,
    pub status: JobStatus,
    pub priority: i32,
    pub request: ScrapeRequest,
    pub result: Option<ScrapeResult>,
    pub carrier_id: Option<String>,
    pub profile_name: Option<String>,
    pub attempts: u32,
    pub max_retries: u32,
    pub scheduled_at: Option<String>,
    pub started_at: Option<String>,
    pub completed_at: Option<String>,
    pub error: Option<String>,
    pub created_at: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum JobStatus {
    Pending,
    Scheduled,
    Running,
    Completed,
    Failed,
    Dead,
}

impl std::fmt::Display for JobStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            JobStatus::Pending => write!(f, "pending"),
            JobStatus::Scheduled => write!(f, "scheduled"),
            JobStatus::Running => write!(f, "running"),
            JobStatus::Completed => write!(f, "completed"),
            JobStatus::Failed => write!(f, "failed"),
            JobStatus::Dead => write!(f, "dead"),
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ScrapeRequest {
    pub url: String,
    #[serde(default)]
    pub extract: Vec<String>,
    pub script: Option<String>,
    #[serde(default)]
    pub workflow: Vec<serde_json::Value>,
    #[serde(default)]
    pub screenshot: bool,
    #[serde(default)]
    pub include_html: bool,
    #[serde(default)]
    pub wait_ms: u64,
    #[serde(default)]
    pub headful: bool,
    pub geo: Option<String>,
    #[serde(default = "default_proxy_strategy")]
    pub proxy_strategy: String,
    #[serde(default = "default_profile_strategy")]
    pub profile_strategy: String,
}

fn default_proxy_strategy() -> String {
    "round_robin".to_string()
}

fn default_profile_strategy() -> String {
    "random".to_string()
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ScrapeResult {
    pub final_url: String,
    pub http_status: u16,
    pub html_length: u64,
    pub html: Option<String>,
    #[serde(default)]
    pub extracted: serde_json::Value,
    pub screenshot_base64: Option<String>,
    pub blocked: bool,
    pub proxy_used: Option<String>,
    pub profile_used: String,
    pub elapsed_ms: u64,
    pub attempts: u32,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Carrier {
    pub id: String,
    pub name: String,
    pub country: String,
    pub upstream_addr: String,
    pub online: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct QueueStats {
    pub pending: u64,
    pub processing: u64,
    pub scheduled: u64,
    pub dead: u64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Metrics {
    pub jobs_processed: u64,
    pub jobs_failed: u64,
    pub jobs_timed_out: u64,
    pub cache_hits: u64,
    pub cache_misses: u64,
    pub scrape_total_ms: u64,
    pub webhook_deliveries: u64,
    pub webhook_failures: u64,
    pub dedup_coalesced: u64,
    pub domain_throttled: u64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CacheStats {
    pub cached_urls: u64,
    pub ttl_secs: u64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PaginatedResponse<T> {
    pub data: Vec<T>,
    pub pagination: Pagination,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Pagination {
    pub page: u32,
    pub per_page: u32,
    pub total: u64,
    pub total_pages: u32,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct UsageSummary {
    pub total_bytes: u64,
    pub period_start: String,
    pub period_end: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CrawlResponse {
    pub crawl_id: String,
    pub job_ids: Vec<String>,
    pub pages_discovered: u64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct RetryDeadResponse {
    pub retried: u64,
}
