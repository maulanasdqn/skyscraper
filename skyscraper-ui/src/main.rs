use gpui::prelude::*;
use gpui::*;

#[allow(dead_code)]
mod api;
#[allow(dead_code)]
mod components;
#[allow(dead_code)]
mod state;
mod theme;
mod views;
mod app_render;

use state::{AppState, Route};

struct SkyscraperApp {
    app_state: Entity<AppState>,
    dashboard: Option<Entity<views::dashboard::DashboardView>>,
    scrape: Option<Entity<views::scrape::ScrapeView>>,
    jobs: Option<Entity<views::jobs::JobsView>>,
    job_detail: Option<(String, Entity<views::job_detail::JobDetailView>)>,
    tenants: Option<Entity<views::tenants::TenantsView>>,
    carriers: Option<Entity<views::carriers::CarriersView>>,
    metrics: Option<Entity<views::metrics::MetricsView>>,
    settings: Option<Entity<views::settings::SettingsView>>,
}

impl SkyscraperApp {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let app_state = cx.new(|_cx| AppState::default());

        cx.observe(&app_state, |_this, _state, cx| {
            cx.notify();
        })
        .detach();

        let scrape = {
            let state = app_state.clone();
            Some(cx.new(|cx| views::scrape::ScrapeView::new(state, window, cx)))
        };

        Self {
            app_state,
            dashboard: None,
            scrape,
            jobs: None,
            job_detail: None,
            tenants: None,
            carriers: None,
            metrics: None,
            settings: None,
        }
    }

    fn ensure_view(&mut self, route: &Route, window: &mut Window, cx: &mut Context<Self>) {
        match route {
            Route::Dashboard => {
                if self.dashboard.is_none() {
                    let state = self.app_state.clone();
                    self.dashboard = Some(
                        cx.new(|cx| views::dashboard::DashboardView::new(state, window, cx)),
                    );
                }
            }
            Route::Playground => {
                if self.scrape.is_none() {
                    let state = self.app_state.clone();
                    self.scrape =
                        Some(cx.new(|cx| views::scrape::ScrapeView::new(state, window, cx)));
                }
            }
            Route::Jobs => {
                if self.jobs.is_none() {
                    let state = self.app_state.clone();
                    self.jobs =
                        Some(cx.new(|cx| views::jobs::JobsView::new(state, window, cx)));
                }
            }
            Route::JobDetail(ref id) => {
                let needs_new = match &self.job_detail {
                    Some((existing_id, _)) => existing_id != id,
                    None => true,
                };
                if needs_new {
                    let state = self.app_state.clone();
                    let job_id = id.clone();
                    let entity = cx.new(|cx| {
                        views::job_detail::JobDetailView::new(state, job_id, window, cx)
                    });
                    self.job_detail = Some((id.clone(), entity));
                }
            }
            Route::Tenants => {
                if self.tenants.is_none() {
                    let state = self.app_state.clone();
                    self.tenants = Some(
                        cx.new(|cx| views::tenants::TenantsView::new(state, window, cx)),
                    );
                }
            }
            Route::Carriers => {
                if self.carriers.is_none() {
                    let state = self.app_state.clone();
                    self.carriers = Some(
                        cx.new(|cx| views::carriers::CarriersView::new(state, window, cx)),
                    );
                }
            }
            Route::Metrics => {
                if self.metrics.is_none() {
                    let state = self.app_state.clone();
                    self.metrics = Some(
                        cx.new(|cx| views::metrics::MetricsView::new(state, window, cx)),
                    );
                }
            }
            Route::Settings => {
                if self.settings.is_none() {
                    let state = self.app_state.clone();
                    self.settings = Some(
                        cx.new(|cx| views::settings::SettingsView::new(state, window, cx)),
                    );
                }
            }
        }
    }

}

fn main() {
    Application::new().run(|app: &mut App| {
        let bounds = Bounds::centered(None, size(px(1200.0), px(800.0)), app);
        app.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                titlebar: Some(TitlebarOptions {
                    title: Some("SkyScraper".into()),
                    ..Default::default()
                }),
                focus: true,
                show: true,
                kind: WindowKind::Normal,
                is_movable: true,
                ..Default::default()
            },
            |window, app| app.new(|cx| SkyscraperApp::new(window, cx)),
        )
        .unwrap();
    });
}
