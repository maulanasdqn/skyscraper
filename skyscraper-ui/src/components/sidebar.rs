use crate::state::Route;

pub struct NavItem {
    pub id: &'static str,
    pub label: &'static str,
    pub is_separator: bool,
}

impl NavItem {
    fn item(id: &'static str, label: &'static str) -> Self {
        Self {
            id,
            label,
            is_separator: false,
        }
    }

    fn separator() -> Self {
        Self {
            id: "",
            label: "",
            is_separator: true,
        }
    }
}

pub fn nav_items() -> Vec<NavItem> {
    vec![
        NavItem::item("playground", "Playground"),
        NavItem::item("dashboard", "Dashboard"),
        NavItem::item("jobs", "Jobs"),
        NavItem::separator(),
        NavItem::item("tenants", "Tenants"),
        NavItem::item("carriers", "Carriers"),
        NavItem::item("metrics", "Metrics"),
        NavItem::separator(),
        NavItem::item("settings", "Settings"),
    ]
}

pub fn sidebar_route_id(route: &Route) -> &'static str {
    match route {
        Route::Playground => "playground",
        Route::Dashboard => "dashboard",
        Route::Jobs | Route::JobDetail(_) => "jobs",
        Route::Tenants => "tenants",
        Route::Carriers => "carriers",
        Route::Metrics => "metrics",
        Route::Settings => "settings",
    }
}
