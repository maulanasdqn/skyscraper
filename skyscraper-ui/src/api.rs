use reqwest::Client;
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
pub struct UsageInfo {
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

#[derive(Clone)]
pub struct ApiClient {
    client: Client,
    pub base_url: String,
    pub admin_key: String,
    pub tenant_key: Option<String>,
}

impl ApiClient {
    pub fn new(base_url: &str, admin_key: &str) -> Self {
        Self {
            client: Client::new(),
            base_url: base_url.to_string(),
            admin_key: admin_key.to_string(),
            tenant_key: None,
        }
    }

    fn admin_headers(&self) -> reqwest::header::HeaderMap {
        let mut headers = reqwest::header::HeaderMap::new();
        headers.insert("X-Api-Key", self.admin_key.parse().unwrap());
        headers
    }

    fn tenant_headers(&self) -> reqwest::header::HeaderMap {
        let mut headers = reqwest::header::HeaderMap::new();
        if let Some(ref key) = self.tenant_key {
            headers.insert("X-Api-Key", key.parse().unwrap());
        }
        headers
    }

    pub async fn health(&self) -> anyhow::Result<serde_json::Value> {
        let resp = self
            .client
            .get(format!("{}/health", self.base_url))
            .send()
            .await?
            .json()
            .await?;
        Ok(resp)
    }

    pub async fn health_ready(&self) -> anyhow::Result<serde_json::Value> {
        let resp = self
            .client
            .get(format!("{}/health/ready", self.base_url))
            .send()
            .await?
            .json()
            .await?;
        Ok(resp)
    }

    // --- Admin: Tenants ---

    pub async fn list_tenants(&self) -> anyhow::Result<Vec<Tenant>> {
        let resp = self
            .client
            .get(format!("{}/admin/tenants", self.base_url))
            .headers(self.admin_headers())
            .send()
            .await?
            .json()
            .await?;
        Ok(resp)
    }

    pub async fn create_tenant(&self, req: &CreateTenantRequest) -> anyhow::Result<Tenant> {
        let resp = self
            .client
            .post(format!("{}/admin/tenants", self.base_url))
            .headers(self.admin_headers())
            .json(req)
            .send()
            .await?
            .json()
            .await?;
        Ok(resp)
    }

    pub async fn update_tenant(
        &self,
        id: &str,
        req: &UpdateTenantRequest,
    ) -> anyhow::Result<Tenant> {
        let resp = self
            .client
            .patch(format!("{}/admin/tenants/{}", self.base_url, id))
            .headers(self.admin_headers())
            .json(req)
            .send()
            .await?
            .json()
            .await?;
        Ok(resp)
    }

    pub async fn regenerate_key(&self, id: &str) -> anyhow::Result<Tenant> {
        let resp = self
            .client
            .post(format!(
                "{}/admin/tenants/{}/regenerate-key",
                self.base_url, id
            ))
            .headers(self.admin_headers())
            .send()
            .await?
            .json()
            .await?;
        Ok(resp)
    }

    // --- Jobs ---

    pub async fn list_jobs(
        &self,
        page: u32,
        per_page: u32,
        status: Option<&str>,
    ) -> anyhow::Result<PaginatedResponse<Job>> {
        let mut url = format!("{}/jobs?page={}&per_page={}", self.base_url, page, per_page);
        if let Some(s) = status {
            url.push_str(&format!("&status={}", s));
        }
        let resp = self
            .client
            .get(&url)
            .headers(self.tenant_headers())
            .send()
            .await?
            .json()
            .await?;
        Ok(resp)
    }

    pub async fn get_job(&self, id: &str) -> anyhow::Result<Job> {
        let resp = self
            .client
            .get(format!("{}/jobs/{}", self.base_url, id))
            .headers(self.tenant_headers())
            .send()
            .await?
            .json()
            .await?;
        Ok(resp)
    }

    pub async fn cancel_job(&self, id: &str) -> anyhow::Result<()> {
        self.client
            .delete(format!("{}/jobs/{}", self.base_url, id))
            .headers(self.tenant_headers())
            .send()
            .await?;
        Ok(())
    }

    pub async fn retry_job(&self, id: &str) -> anyhow::Result<Job> {
        let resp = self
            .client
            .post(format!("{}/jobs/{}/retry", self.base_url, id))
            .headers(self.tenant_headers())
            .send()
            .await?
            .json()
            .await?;
        Ok(resp)
    }

    // --- Scrape ---

    pub async fn submit_scrape(
        &self,
        req: &ScrapeSubmitRequest,
        timeout_ms: Option<u64>,
    ) -> anyhow::Result<serde_json::Value> {
        let mut url = format!("{}/scrape", self.base_url);
        if let Some(t) = timeout_ms {
            url.push_str(&format!("?timeout_ms={}", t));
        }
        let resp = self
            .client
            .post(&url)
            .headers(self.tenant_headers())
            .json(req)
            .send()
            .await?
            .json()
            .await?;
        Ok(resp)
    }

    pub async fn batch_scrape(
        &self,
        req: &BatchScrapeRequest,
    ) -> anyhow::Result<serde_json::Value> {
        let resp = self
            .client
            .post(format!("{}/jobs/batch", self.base_url))
            .headers(self.tenant_headers())
            .json(req)
            .send()
            .await?
            .json()
            .await?;
        Ok(resp)
    }

    pub async fn get_results(&self, id: &str) -> anyhow::Result<ScrapeResult> {
        let resp = self
            .client
            .get(format!("{}/results/{}", self.base_url, id))
            .headers(self.tenant_headers())
            .send()
            .await?
            .json()
            .await?;
        Ok(resp)
    }

    // --- Usage ---

    pub async fn get_usage(&self) -> anyhow::Result<UsageInfo> {
        let resp = self
            .client
            .get(format!("{}/usage", self.base_url))
            .headers(self.tenant_headers())
            .send()
            .await?
            .json()
            .await?;
        Ok(resp)
    }

    // --- Admin: Queue ---

    pub async fn get_queue_stats(&self) -> anyhow::Result<QueueStats> {
        let resp = self
            .client
            .get(format!("{}/admin/queue/stats", self.base_url))
            .headers(self.admin_headers())
            .send()
            .await?
            .json()
            .await?;
        Ok(resp)
    }

    pub async fn retry_dead(&self) -> anyhow::Result<RetryDeadResponse> {
        let resp = self
            .client
            .post(format!("{}/admin/queue/retry-dead", self.base_url))
            .headers(self.admin_headers())
            .send()
            .await?
            .json()
            .await?;
        Ok(resp)
    }

    // --- Admin: Carriers ---

    pub async fn list_carriers(&self) -> anyhow::Result<Vec<Carrier>> {
        let resp = self
            .client
            .get(format!("{}/admin/carriers", self.base_url))
            .headers(self.admin_headers())
            .send()
            .await?
            .json()
            .await?;
        Ok(resp)
    }

    // --- Admin: Metrics ---

    pub async fn get_metrics(&self) -> anyhow::Result<Metrics> {
        let resp = self
            .client
            .get(format!("{}/admin/metrics", self.base_url))
            .headers(self.admin_headers())
            .send()
            .await?
            .json()
            .await?;
        Ok(resp)
    }

    // --- Admin: Cache ---

    pub async fn get_cache_stats(&self) -> anyhow::Result<CacheStats> {
        let resp = self
            .client
            .get(format!("{}/admin/cache", self.base_url))
            .headers(self.admin_headers())
            .send()
            .await?
            .json()
            .await?;
        Ok(resp)
    }

    pub async fn flush_cache(&self) -> anyhow::Result<()> {
        self.client
            .delete(format!("{}/admin/cache", self.base_url))
            .headers(self.admin_headers())
            .send()
            .await?;
        Ok(())
    }

    // --- Admin: Jobs ---

    pub async fn list_admin_jobs(
        &self,
        page: u32,
        per_page: u32,
        status: Option<&str>,
    ) -> anyhow::Result<PaginatedResponse<Job>> {
        let mut url = format!(
            "{}/admin/jobs?page={}&per_page={}",
            self.base_url, page, per_page
        );
        if let Some(s) = status {
            url.push_str(&format!("&status={}", s));
        }
        let resp = self
            .client
            .get(&url)
            .headers(self.admin_headers())
            .send()
            .await?
            .json()
            .await?;
        Ok(resp)
    }

    // --- Crawl ---

    pub async fn crawl(&self, req: &CrawlRequest) -> anyhow::Result<CrawlResponse> {
        let resp = self
            .client
            .post(format!("{}/crawl", self.base_url))
            .headers(self.tenant_headers())
            .json(req)
            .send()
            .await?
            .json()
            .await?;
        Ok(resp)
    }
}
