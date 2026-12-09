use gpui::prelude::*;
use gpui::*;

use crate::api::JobStatus;
use crate::components::badge::Badge;
use crate::components::button::{Button, ButtonVariant};
use crate::theme;

use super::JobsView;

impl JobsView {
    pub(super) fn render_empty_state(&self) -> Div {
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
                    .child("No jobs found"),
            )
    }

    pub(super) fn render_job_table(
        &self,
        rows: &[(String, String, JobStatus, String)],
        cx: &mut Context<Self>,
    ) -> Div {
        let mut table = div()
            .rounded_xl()
            .border_1()
            .border_color(rgb(theme::BORDER_SUBTLE))
            .bg(rgb(theme::SURFACE_RAISED))
            .overflow_hidden()
            .flex()
            .flex_col();

        table = table.child(Self::render_table_header());

        for (id, url, status, created) in rows {
            let nav_route = format!("jobs/{}", id);
            let badge_color = Self::status_color(status);
            let status_text = status.to_string();

            table = table.child(
                div()
                    .id(SharedString::from(id.clone()))
                    .flex()
                    .border_b_1()
                    .border_color(Hsla {
                        a: 0.3,
                        ..rgb(theme::BORDER_SUBTLE).into()
                    })
                    .cursor_pointer()
                    .hover(|s| {
                        s.bg(Hsla {
                            a: 0.3,
                            ..rgb(theme::SURFACE_RAISED).into()
                        })
                    })
                    .on_click({
                        let route = nav_route.clone();
                        cx.listener(move |this, _event, _window, cx| {
                            this.app_state.update(cx, |state, _cx| {
                                state.navigate(&route);
                            });
                        })
                    })
                    .child(
                        div()
                            .flex_1()
                            .px_4()
                            .py_3()
                            .text_sm()
                            .text_color(rgb(theme::TEXT_SECONDARY))
                            .child(SharedString::from(Self::truncate_url(url, 50))),
                    )
                    .child(
                        div()
                            .w(px(100.0))
                            .px_4()
                            .py_3()
                            .child(Badge::new(status_text, badge_color)),
                    )
                    .child(
                        div()
                            .w(px(160.0))
                            .px_4()
                            .py_3()
                            .text_sm()
                            .text_color(rgb(theme::TEXT_MUTED))
                            .child(SharedString::from(created.clone())),
                    ),
            );
        }

        table
    }

    fn render_table_header() -> Div {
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
                    .child("URL"),
            )
            .child(
                div()
                    .w(px(100.0))
                    .px_4()
                    .py_2()
                    .text_xs()
                    .text_color(rgb(theme::TEXT_MUTED))
                    .child("Status"),
            )
            .child(
                div()
                    .w(px(160.0))
                    .px_4()
                    .py_2()
                    .text_xs()
                    .text_color(rgb(theme::TEXT_MUTED))
                    .child("Created"),
            )
    }

    pub(super) fn render_pagination(&self, cx: &mut Context<Self>) -> Div {
        div()
            .flex()
            .justify_between()
            .items_center()
            .child(
                div()
                    .text_xs()
                    .text_color(rgb(theme::TEXT_MUTED))
                    .child(SharedString::from(format!(
                        "{} / {}",
                        self.page, self.total_pages
                    ))),
            )
            .child(
                div()
                    .flex()
                    .gap_1()
                    .child(
                        Button::new("prev-page", "Prev")
                            .variant(ButtonVariant::Ghost)
                            .disabled(self.page <= 1)
                            .on_click(cx.listener(|this, _event, window, cx| {
                                if this.page > 1 {
                                    this.page -= 1;
                                    this.load(window, cx);
                                }
                            })),
                    )
                    .child(
                        Button::new("next-page", "Next")
                            .variant(ButtonVariant::Ghost)
                            .disabled(self.page >= self.total_pages)
                            .on_click(cx.listener(|this, _event, window, cx| {
                                if this.page < this.total_pages {
                                    this.page += 1;
                                    this.load(window, cx);
                                }
                            })),
                    ),
            )
    }
}
