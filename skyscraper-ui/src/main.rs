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

use components::sidebar::{nav_items, sidebar_route_id};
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

    fn render_sidebar(&self, route: &Route, cx: &mut Context<Self>) -> Div {
        let active_id = sidebar_route_id(route);
        let items = nav_items();

        let mut nav = div()
            .w(px(208.0))
            .h_full()
            .bg(rgb(theme::SURFACE))
            .border_r_1()
            .border_color(rgb(theme::BORDER_SUBTLE))
            .flex()
            .flex_col();

        // Header
        nav = nav.child(
            div()
                .h(px(56.0))
                .flex()
                .items_center()
                .gap_2()
                .px_4()
                .border_b_1()
                .border_color(rgb(theme::BORDER_SUBTLE))
                .child(
                    div()
                        .w(px(32.0))
                        .h(px(32.0))
                        .rounded_lg()
                        .bg(Hsla {
                            a: 0.15,
                            ..rgb(theme::ACCENT).into()
                        })
                        .flex()
                        .items_center()
                        .justify_center()
                        .text_sm()
                        .text_color(rgb(theme::ACCENT))
                        .child("S"),
                )
                .child(
                    div()
                        .text_sm()
                        .text_color(rgb(theme::TEXT_PRIMARY))
                        .child("SkyScraper"),
                ),
        );

        // Nav items
        let mut nav_list = div().flex_1().py_2().px_2().flex().flex_col().gap(px(2.0));

        for item in &items {
            if item.is_separator {
                nav_list = nav_list.child(
                    div()
                        .h(px(1.0))
                        .bg(rgb(theme::BORDER_SUBTLE))
                        .my_2()
                        .mx_2(),
                );
            } else {
                let is_active = item.id == active_id;
                let (bg, text_color) = if is_active {
                    (
                        Hsla {
                            a: 0.1,
                            ..rgb(theme::ACCENT).into()
                        },
                        rgb(theme::ACCENT),
                    )
                } else {
                    (gpui::transparent_black(), rgb(theme::TEXT_MUTED))
                };

                let hover_bg = if is_active {
                    Hsla {
                        a: 0.1,
                        ..rgb(theme::ACCENT).into()
                    }
                } else {
                    Hsla {
                        a: 0.5,
                        ..rgb(theme::SURFACE_RAISED).into()
                    }
                };

                let route_id = item.id;
                nav_list = nav_list.child(
                    div()
                        .id(SharedString::from(format!("nav-{}", item.id)))
                        .flex()
                        .items_center()
                        .gap_2()
                        .px_2()
                        .h(px(36.0))
                        .rounded_lg()
                        .bg(bg)
                        .text_color(text_color)
                        .cursor_pointer()
                        .hover(move |s| s.bg(hover_bg))
                        .on_click(cx.listener(move |this, _event, _window, cx| {
                            this.app_state.update(cx, |state, _cx| {
                                state.navigate(route_id);
                            });
                        }))
                        .child(
                            div()
                                .text_xs()
                                .child(SharedString::from(item.label.to_string())),
                        ),
                );
            }
        }

        nav = nav.child(nav_list);
        nav
    }
}

impl Render for SkyscraperApp {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let route = self.app_state.read(cx).route();
        self.ensure_view(&route, window, cx);

        let sidebar = self.render_sidebar(&route, cx);

        let content: AnyElement = match &route {
            Route::Playground => self
                .scrape
                .as_ref()
                .map(|v| v.clone().into_any_element())
                .unwrap_or_else(|| Empty.into_any()),
            Route::Dashboard => self
                .dashboard
                .as_ref()
                .map(|v| v.clone().into_any_element())
                .unwrap_or_else(|| Empty.into_any()),
            Route::Jobs => self
                .jobs
                .as_ref()
                .map(|v| v.clone().into_any_element())
                .unwrap_or_else(|| Empty.into_any()),
            Route::JobDetail(_) => self
                .job_detail
                .as_ref()
                .map(|(_, v)| v.clone().into_any_element())
                .unwrap_or_else(|| Empty.into_any()),
            Route::Tenants => self
                .tenants
                .as_ref()
                .map(|v| v.clone().into_any_element())
                .unwrap_or_else(|| Empty.into_any()),
            Route::Carriers => self
                .carriers
                .as_ref()
                .map(|v| v.clone().into_any_element())
                .unwrap_or_else(|| Empty.into_any()),
            Route::Metrics => self
                .metrics
                .as_ref()
                .map(|v| v.clone().into_any_element())
                .unwrap_or_else(|| Empty.into_any()),
            Route::Settings => self
                .settings
                .as_ref()
                .map(|v| v.clone().into_any_element())
                .unwrap_or_else(|| Empty.into_any()),
        };

        div()
            .size_full()
            .bg(rgb(theme::SURFACE))
            .text_color(rgb(theme::TEXT_PRIMARY))
            .flex()
            .flex_row()
            .child(sidebar)
            .child(
                div()
                    .flex_1()
                    .h_full()
                    .overflow_y_hidden()
                    .bg(rgb(theme::SURFACE))
                    .child(content),
            )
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
