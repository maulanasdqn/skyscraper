use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq)]
pub enum Route {
    Playground,
    Dashboard,
    Jobs,
    JobDetail(String),
    Tenants,
    Carriers,
    Metrics,
    Settings,
}

impl Route {
    pub fn label(&self) -> &'static str {
        match self {
            Route::Playground => "Playground",
            Route::Dashboard => "Dashboard",
            Route::Jobs => "Jobs",
            Route::JobDetail(_) => "Job Detail",
            Route::Tenants => "Tenants",
            Route::Carriers => "Carriers",
            Route::Metrics => "Metrics",
            Route::Settings => "Settings",
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct AppState {
    pub current_route: String,
    pub admin_key: String,
    pub tenant_key: Option<String>,
    pub api_base_url: String,
    pub webhook_url: Option<String>,
}

impl Default for AppState {
    fn default() -> Self {
        Self {
            current_route: "playground".to_string(),
            admin_key: "sk_admin_test".to_string(),
            tenant_key: None,
            api_base_url: "http://localhost:3000/api/v1".to_string(),
            webhook_url: None,
        }
    }
}

impl AppState {
    pub fn route(&self) -> Route {
        match self.current_route.as_str() {
            "playground" => Route::Playground,
            "dashboard" => Route::Dashboard,
            "jobs" => Route::Jobs,
            "tenants" => Route::Tenants,
            "carriers" => Route::Carriers,
            "metrics" => Route::Metrics,
            "settings" => Route::Settings,
            other if other.starts_with("jobs/") => {
                Route::JobDetail(other.trim_start_matches("jobs/").to_string())
            }
            _ => Route::Playground,
        }
    }

    pub fn navigate(&mut self, route: &str) {
        self.current_route = route.to_string();
    }
}
