use gpui::prelude::*;
use gpui::*;

use crate::components::sidebar::{nav_items, sidebar_route_id};
use crate::state::Route;
use crate::theme;
use crate::SkyscraperApp;

impl SkyscraperApp {
    pub(crate) fn render_sidebar(&self, route: &Route, cx: &mut Context<Self>) -> Div {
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
