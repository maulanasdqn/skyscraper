use super::model::{
    CrawlResponse, Job, PaginatedResponse, ScrapeResult, UsageSummary,
};
use super::request::{BatchScrapeRequest, CrawlRequest, ScrapeSubmitRequest};

use reqwest::header::HeaderMap;
use reqwest::Client;

pub fn build_tenant_headers(tenant_key: Option<&str>) -> HeaderMap {
    let mut headers = HeaderMap::new();
    if let Some(key) = tenant_key {
        headers.insert("X-Api-Key", key.parse().unwrap());
    }
    headers
}

pub async fn fetch_health(
    http: &Client,
    base_url: &str,
) -> anyhow::Result<serde_json::Value> {
    let response = http
        .get(format!("{}/health", base_url))
        .send()
        .await?
        .json()
        .await?;
    Ok(response)
}

pub async fn fetch_readiness(
    http: &Client,
    base_url: &str,
) -> anyhow::Result<serde_json::Value> {
    let response = http
        .get(format!("{}/health/ready", base_url))
        .send()
        .await?
        .json()
        .await?;
    Ok(response)
}

pub async fn list_jobs(
    http: &Client,
    base_url: &str,
    tenant_key: Option<&str>,
    page: u32,
    per_page: u32,
    status: Option<&str>,
) -> anyhow::Result<PaginatedResponse<Job>> {
    let mut url = format!("{}/jobs?page={}&per_page={}", base_url, page, per_page);
    if let Some(s) = status {
        url.push_str(&format!("&status={}", s));
    }
    let response = http
        .get(&url)
        .headers(build_tenant_headers(tenant_key))
        .send()
        .await?
        .json()
        .await?;
    Ok(response)
}

pub async fn fetch_job(
    http: &Client,
    base_url: &str,
    tenant_key: Option<&str>,
    id: &str,
) -> anyhow::Result<Job> {
    let response = http
        .get(format!("{}/jobs/{}", base_url, id))
        .headers(build_tenant_headers(tenant_key))
        .send()
        .await?
        .json()
        .await?;
    Ok(response)
}

pub async fn cancel_job(
    http: &Client,
    base_url: &str,
    tenant_key: Option<&str>,
    id: &str,
) -> anyhow::Result<()> {
    http.delete(format!("{}/jobs/{}", base_url, id))
        .headers(build_tenant_headers(tenant_key))
        .send()
        .await?;
    Ok(())
}

pub async fn retry_job(
    http: &Client,
    base_url: &str,
    tenant_key: Option<&str>,
    id: &str,
) -> anyhow::Result<Job> {
    let response = http
        .post(format!("{}/jobs/{}/retry", base_url, id))
        .headers(build_tenant_headers(tenant_key))
        .send()
        .await?
        .json()
        .await?;
    Ok(response)
}

pub async fn submit_scrape(
    http: &Client,
    base_url: &str,
    tenant_key: Option<&str>,
    request: &ScrapeSubmitRequest,
    timeout_ms: Option<u64>,
) -> anyhow::Result<serde_json::Value> {
    let mut url = format!("{}/scrape", base_url);
    if let Some(t) = timeout_ms {
        url.push_str(&format!("?timeout_ms={}", t));
    }
    let response = http
        .post(&url)
        .headers(build_tenant_headers(tenant_key))
        .json(request)
        .send()
        .await?
        .json()
        .await?;
    Ok(response)
}

pub async fn batch_scrape(
    http: &Client,
    base_url: &str,
    tenant_key: Option<&str>,
    request: &BatchScrapeRequest,
) -> anyhow::Result<serde_json::Value> {
    let response = http
        .post(format!("{}/jobs/batch", base_url))
        .headers(build_tenant_headers(tenant_key))
        .json(request)
        .send()
        .await?
        .json()
        .await?;
    Ok(response)
}

pub async fn fetch_results(
    http: &Client,
    base_url: &str,
    tenant_key: Option<&str>,
    id: &str,
) -> anyhow::Result<ScrapeResult> {
    let response = http
        .get(format!("{}/results/{}", base_url, id))
        .headers(build_tenant_headers(tenant_key))
        .send()
        .await?
        .json()
        .await?;
    Ok(response)
}

pub async fn fetch_usage(
    http: &Client,
    base_url: &str,
    tenant_key: Option<&str>,
) -> anyhow::Result<UsageSummary> {
    let response = http
        .get(format!("{}/usage", base_url))
        .headers(build_tenant_headers(tenant_key))
        .send()
        .await?
        .json()
        .await?;
    Ok(response)
}

pub async fn crawl(
    http: &Client,
    base_url: &str,
    tenant_key: Option<&str>,
    request: &CrawlRequest,
) -> anyhow::Result<CrawlResponse> {
    let response = http
        .post(format!("{}/crawl", base_url))
        .headers(build_tenant_headers(tenant_key))
        .json(request)
        .send()
        .await?
        .json()
        .await?;
    Ok(response)
}
