pub mod admin;
pub mod model;
pub mod request;
pub mod tenant;

pub use model::*;
pub use request::*;

use reqwest::Client;

#[derive(Clone)]
pub struct ApiClient {
    pub http: Client,
    pub base_url: String,
    pub admin_key: String,
    pub tenant_key: Option<String>,
}

impl ApiClient {
    pub fn new(base_url: &str, admin_key: &str) -> Self {
        Self {
            http: Client::new(),
            base_url: base_url.to_string(),
            admin_key: admin_key.to_string(),
            tenant_key: None,
        }
    }

    fn tenant_key_ref(&self) -> Option<&str> {
        self.tenant_key.as_deref()
    }

    pub async fn list_tenants(&self) -> anyhow::Result<Vec<Tenant>> {
        admin::list_tenants(&self.http, &self.base_url, &self.admin_key).await
    }

    pub async fn create_tenant(&self, request: &CreateTenantRequest) -> anyhow::Result<Tenant> {
        admin::create_tenant(&self.http, &self.base_url, &self.admin_key, request).await
    }

    pub async fn update_tenant(
        &self,
        id: &str,
        request: &UpdateTenantRequest,
    ) -> anyhow::Result<Tenant> {
        admin::update_tenant(&self.http, &self.base_url, &self.admin_key, id, request).await
    }

    pub async fn regenerate_key(&self, id: &str) -> anyhow::Result<Tenant> {
        admin::regenerate_tenant_key(&self.http, &self.base_url, &self.admin_key, id).await
    }

    pub async fn fetch_health(&self) -> anyhow::Result<serde_json::Value> {
        tenant::fetch_health(&self.http, &self.base_url).await
    }

    pub async fn fetch_readiness(&self) -> anyhow::Result<serde_json::Value> {
        tenant::fetch_readiness(&self.http, &self.base_url).await
    }

    pub async fn list_jobs(
        &self,
        page: u32,
        per_page: u32,
        status: Option<&str>,
    ) -> anyhow::Result<PaginatedResponse<Job>> {
        tenant::list_jobs(
            &self.http,
            &self.base_url,
            self.tenant_key_ref(),
            page,
            per_page,
            status,
        )
        .await
    }

    pub async fn fetch_job(&self, id: &str) -> anyhow::Result<Job> {
        tenant::fetch_job(&self.http, &self.base_url, self.tenant_key_ref(), id).await
    }

    pub async fn cancel_job(&self, id: &str) -> anyhow::Result<()> {
        tenant::cancel_job(&self.http, &self.base_url, self.tenant_key_ref(), id).await
    }

    pub async fn retry_job(&self, id: &str) -> anyhow::Result<Job> {
        tenant::retry_job(&self.http, &self.base_url, self.tenant_key_ref(), id).await
    }

    pub async fn submit_scrape(
        &self,
        request: &ScrapeSubmitRequest,
        timeout_ms: Option<u64>,
    ) -> anyhow::Result<serde_json::Value> {
        tenant::submit_scrape(
            &self.http,
            &self.base_url,
            self.tenant_key_ref(),
            request,
            timeout_ms,
        )
        .await
    }

    pub async fn batch_scrape(
        &self,
        request: &BatchScrapeRequest,
    ) -> anyhow::Result<serde_json::Value> {
        tenant::batch_scrape(
            &self.http,
            &self.base_url,
            self.tenant_key_ref(),
            request,
        )
        .await
    }

    pub async fn fetch_results(&self, id: &str) -> anyhow::Result<ScrapeResult> {
        tenant::fetch_results(&self.http, &self.base_url, self.tenant_key_ref(), id).await
    }

    pub async fn fetch_usage(&self) -> anyhow::Result<UsageSummary> {
        tenant::fetch_usage(&self.http, &self.base_url, self.tenant_key_ref()).await
    }

    pub async fn fetch_queue_stats(&self) -> anyhow::Result<QueueStats> {
        admin::fetch_queue_stats(&self.http, &self.base_url, &self.admin_key).await
    }

    pub async fn retry_dead(&self) -> anyhow::Result<RetryDeadResponse> {
        admin::retry_dead_jobs(&self.http, &self.base_url, &self.admin_key).await
    }

    pub async fn list_carriers(&self) -> anyhow::Result<Vec<Carrier>> {
        admin::list_carriers(&self.http, &self.base_url, &self.admin_key).await
    }

    pub async fn fetch_metrics(&self) -> anyhow::Result<Metrics> {
        admin::fetch_metrics(&self.http, &self.base_url, &self.admin_key).await
    }

    pub async fn fetch_cache_stats(&self) -> anyhow::Result<CacheStats> {
        admin::fetch_cache_stats(&self.http, &self.base_url, &self.admin_key).await
    }

    pub async fn flush_cache(&self) -> anyhow::Result<()> {
        admin::flush_cache(&self.http, &self.base_url, &self.admin_key).await
    }

    pub async fn list_admin_jobs(
        &self,
        page: u32,
        per_page: u32,
        status: Option<&str>,
    ) -> anyhow::Result<PaginatedResponse<Job>> {
        admin::list_admin_jobs(
            &self.http,
            &self.base_url,
            &self.admin_key,
            page,
            per_page,
            status,
        )
        .await
    }

    pub async fn crawl(&self, request: &CrawlRequest) -> anyhow::Result<CrawlResponse> {
        tenant::crawl(&self.http, &self.base_url, self.tenant_key_ref(), request).await
    }
}
