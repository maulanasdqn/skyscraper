use super::model::{
    CacheStats, Carrier, Job, Metrics, PaginatedResponse, QueueStats, RetryDeadResponse, Tenant,
};
use super::request::{CreateTenantRequest, UpdateTenantRequest};

use reqwest::header::HeaderMap;
use reqwest::Client;

pub fn build_admin_headers(admin_key: &str) -> HeaderMap {
    let mut headers = HeaderMap::new();
    headers.insert("X-Api-Key", admin_key.parse().unwrap());
    headers
}

pub async fn list_tenants(
    http: &Client,
    base_url: &str,
    admin_key: &str,
) -> anyhow::Result<Vec<Tenant>> {
    let response = http
        .get(format!("{}/admin/tenants", base_url))
        .headers(build_admin_headers(admin_key))
        .send()
        .await?
        .json()
        .await?;
    Ok(response)
}

pub async fn create_tenant(
    http: &Client,
    base_url: &str,
    admin_key: &str,
    request: &CreateTenantRequest,
) -> anyhow::Result<Tenant> {
    let response = http
        .post(format!("{}/admin/tenants", base_url))
        .headers(build_admin_headers(admin_key))
        .json(request)
        .send()
        .await?
        .json()
        .await?;
    Ok(response)
}

pub async fn update_tenant(
    http: &Client,
    base_url: &str,
    admin_key: &str,
    id: &str,
    request: &UpdateTenantRequest,
) -> anyhow::Result<Tenant> {
    let response = http
        .patch(format!("{}/admin/tenants/{}", base_url, id))
        .headers(build_admin_headers(admin_key))
        .json(request)
        .send()
        .await?
        .json()
        .await?;
    Ok(response)
}

pub async fn regenerate_tenant_key(
    http: &Client,
    base_url: &str,
    admin_key: &str,
    id: &str,
) -> anyhow::Result<Tenant> {
    let response = http
        .post(format!(
            "{}/admin/tenants/{}/regenerate-key",
            base_url, id
        ))
        .headers(build_admin_headers(admin_key))
        .send()
        .await?
        .json()
        .await?;
    Ok(response)
}

pub async fn fetch_queue_stats(
    http: &Client,
    base_url: &str,
    admin_key: &str,
) -> anyhow::Result<QueueStats> {
    let response = http
        .get(format!("{}/admin/queue/stats", base_url))
        .headers(build_admin_headers(admin_key))
        .send()
        .await?
        .json()
        .await?;
    Ok(response)
}

pub async fn retry_dead_jobs(
    http: &Client,
    base_url: &str,
    admin_key: &str,
) -> anyhow::Result<RetryDeadResponse> {
    let response = http
        .post(format!("{}/admin/queue/retry-dead", base_url))
        .headers(build_admin_headers(admin_key))
        .send()
        .await?
        .json()
        .await?;
    Ok(response)
}

pub async fn list_carriers(
    http: &Client,
    base_url: &str,
    admin_key: &str,
) -> anyhow::Result<Vec<Carrier>> {
    let response = http
        .get(format!("{}/admin/carriers", base_url))
        .headers(build_admin_headers(admin_key))
        .send()
        .await?
        .json()
        .await?;
    Ok(response)
}

pub async fn fetch_metrics(
    http: &Client,
    base_url: &str,
    admin_key: &str,
) -> anyhow::Result<Metrics> {
    let response = http
        .get(format!("{}/admin/metrics", base_url))
        .headers(build_admin_headers(admin_key))
        .send()
        .await?
        .json()
        .await?;
    Ok(response)
}

pub async fn fetch_cache_stats(
    http: &Client,
    base_url: &str,
    admin_key: &str,
) -> anyhow::Result<CacheStats> {
    let response = http
        .get(format!("{}/admin/cache", base_url))
        .headers(build_admin_headers(admin_key))
        .send()
        .await?
        .json()
        .await?;
    Ok(response)
}

pub async fn flush_cache(
    http: &Client,
    base_url: &str,
    admin_key: &str,
) -> anyhow::Result<()> {
    http.delete(format!("{}/admin/cache", base_url))
        .headers(build_admin_headers(admin_key))
        .send()
        .await?;
    Ok(())
}

pub async fn list_admin_jobs(
    http: &Client,
    base_url: &str,
    admin_key: &str,
    page: u32,
    per_page: u32,
    status: Option<&str>,
) -> anyhow::Result<PaginatedResponse<Job>> {
    let mut url = format!(
        "{}/admin/jobs?page={}&per_page={}",
        base_url, page, per_page
    );
    if let Some(s) = status {
        url.push_str(&format!("&status={}", s));
    }
    let response = http
        .get(&url)
        .headers(build_admin_headers(admin_key))
        .send()
        .await?
        .json()
        .await?;
    Ok(response)
}
