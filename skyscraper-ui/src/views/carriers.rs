use gpui::prelude::*;
use gpui::*;

use crate::api::{ApiClient, Carrier};
use crate::components::badge::{Badge, BadgeColor};
use crate::state::AppState;
use crate::theme;

pub struct CarriersView {
    app_state: Entity<AppState>,
    carriers: Vec<Carrier>,
    loading: bool,
}

impl CarriersView {
    pub fn new(app_state: Entity<AppState>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let mut view = Self {
            app_state,
            carriers: Vec::new(),
            loading: true,
        };
        view.load(window, cx);
        view
    }

    fn load(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.loading = true;
        cx.notify();

        let state = self.app_state.read(cx).clone();
        let client = ApiClient::new(&state.api_base_url, &state.admin_key);

        cx.spawn_in(window, async move |this, cx| {
            let result = client.list_carriers().await;
            this.update(cx, |this, cx| {
                match result {
                    Ok(carriers) => this.carriers = carriers,
                    Err(_) => this.carriers.clear(),
                }
                this.loading = false;
                cx.notify();
            })
            .ok();
        })
        .detach();
    }
}

impl Render for CarriersView {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        let mut content = div().size_full().p_6().flex().flex_col().gap_4().child(
            div()
                .text_lg()
                .text_color(rgb(theme::TEXT_PRIMARY))
                .child("Carriers"),
        );

        if self.loading {
            content = content.child(
                div()
                    .text_sm()
                    .text_color(rgb(theme::TEXT_MUTED))
                    .child("Loading..."),
            );
        } else if self.carriers.is_empty() {
            content = content.child(
                div()
                    .rounded_xl()
                    .border_1()
                    .border_color(rgb(theme::BORDER_SUBTLE))
                    .bg(rgb(theme::SURFACE_RAISED))
                    .p_8()
                    .flex()
                    .justify_center()
                    .child(
                        div()
                            .text_sm()
                            .text_color(rgb(theme::TEXT_MUTED))
                            .child("No carriers found"),
                    ),
            );
        } else {
            let mut table = div()
                .rounded_xl()
                .border_1()
                .border_color(rgb(theme::BORDER_SUBTLE))
                .bg(rgb(theme::SURFACE_RAISED))
                .overflow_hidden()
                .flex()
                .flex_col();

            table = table.child(
                div()
                    .flex()
                    .border_b_1()
                    .border_color(rgb(theme::BORDER_SUBTLE))
                    .child(
                        div()
                            .flex_1()
                            .px_4()
                            .py_2()
                            .text_xs()
                            .text_color(rgb(theme::TEXT_MUTED))
                            .child("Name"),
                    )
                    .child(
                        div()
                            .w(px(200.0))
                            .px_4()
                            .py_2()
                            .text_xs()
                            .text_color(rgb(theme::TEXT_MUTED))
                            .child("Upstream"),
                    )
                    .child(
                        div()
                            .w(px(100.0))
                            .px_4()
                            .py_2()
                            .text_xs()
                            .text_color(rgb(theme::TEXT_MUTED))
                            .child("Country"),
                    )
                    .child(
                        div()
                            .w(px(90.0))
                            .px_4()
                            .py_2()
                            .text_xs()
                            .text_color(rgb(theme::TEXT_MUTED))
                            .child("Status"),
                    ),
            );

            for carrier in &self.carriers {
                let status_badge = if carrier.online {
                    Badge::new("online", BadgeColor::Green)
                } else {
                    Badge::new("offline", BadgeColor::Red)
                };

                table = table.child(
                    div()
                        .flex()
                        .border_b_1()
                        .border_color(Hsla {
                            a: 0.3,
                            ..rgb(theme::BORDER_SUBTLE).into()
                        })
                        .child(
                            div()
                                .flex_1()
                                .px_4()
                                .py_3()
                                .text_sm()
                                .text_color(rgb(theme::TEXT_SECONDARY))
                                .child(SharedString::from(carrier.name.clone())),
                        )
                        .child(
                            div()
                                .w(px(200.0))
                                .px_4()
                                .py_3()
                                .text_sm()
                                .text_color(rgb(theme::TEXT_MUTED))
                                .child(SharedString::from(carrier.upstream_addr.clone())),
                        )
                        .child(
                            div()
                                .w(px(100.0))
                                .px_4()
                                .py_3()
                                .text_sm()
                                .text_color(rgb(theme::TEXT_MUTED))
                                .child(SharedString::from(carrier.country.clone())),
                        )
                        .child(div().w(px(90.0)).px_4().py_3().child(status_badge)),
                );
            }

            content = content.child(table);
        }

        content
    }
}
