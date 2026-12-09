use gpui::prelude::*;
use gpui::*;

use crate::api::{Job, JobStatus, ScrapeResult};
use crate::components::badge::Badge;
use crate::components::button::{Button, ButtonVariant};
use crate::theme;

use super::JobDetailView;

impl JobDetailView {
    pub(super) fn render_breadcrumb(&self, cx: &mut Context<Self>) -> Div {
        div()
            .flex()
            .items_center()
            .gap_2()
            .child(
                div()
                    .id("back-to-jobs")
                    .text_xs()
                    .text_color(rgb(theme::TEXT_MUTED))
                    .cursor_pointer()
                    .on_click(cx.listener(|this, _event, _window, cx| {
                        this.app_state
                            .update(cx, |state, _cx| state.navigate("jobs"));
                    }))
                    .child("Jobs"),
            )
            .child(
                div()
                    .text_color(rgb(theme::TEXT_MUTED))
                    .text_xs()
                    .child("/"),
            )
            .child(
                div()
                    .text_xs()
                    .text_color(rgb(theme::TEXT_SECONDARY))
                    .child(SharedString::from(
                        self.job_id.chars().take(12).collect::<String>(),
                    )),
            )
    }

    pub(super) fn render_status_actions(&self, job: &Job) -> Div {
        let mut actions = div().flex().items_center().gap_2().child(Badge::new(
            job.status.to_string(),
            Self::status_color(&job.status),
        ));

        if job.status == JobStatus::Pending {
            actions = actions.child(
                Button::new("cancel-job", "Cancel").variant(ButtonVariant::Danger),
            );
        }
        if job.status == JobStatus::Failed || job.status == JobStatus::Dead {
            actions = actions.child(
                Button::new("retry-job", "Retry").variant(ButtonVariant::Secondary),
            );
        }
        actions
    }

    pub(super) fn render_request_panels(&self, job: &Job) -> Div {
        div()
            .flex()
            .gap_4()
            .child(
                div()
                    .flex_1()
                    .rounded_xl()
                    .border_1()
                    .border_color(rgb(theme::BORDER_SUBTLE))
                    .bg(rgb(theme::SURFACE_RAISED))
                    .p_5()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .child(
                        div()
                            .text_xs()
                            .text_color(rgb(theme::TEXT_MUTED))
                            .pb_2()
                            .child("Request"),
                    )
                    .child(
                        div()
                            .text_sm()
                            .text_color(rgb(theme::ACCENT))
                            .child(SharedString::from(job.request.url.clone())),
                    )
                    .child(Self::info_row(
                        "Wait",
                        &format!("{}ms", job.request.wait_ms),
                    ))
                    .child(Self::info_row("Priority", &job.priority.to_string()))
                    .child(Self::info_row(
                        "Attempts",
                        &format!("{} / {}", job.attempts, job.max_retries),
                    )),
            )
            .child(
                div()
                    .flex_1()
                    .rounded_xl()
                    .border_1()
                    .border_color(rgb(theme::BORDER_SUBTLE))
                    .bg(rgb(theme::SURFACE_RAISED))
                    .p_5()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .child(
                        div()
                            .text_xs()
                            .text_color(rgb(theme::TEXT_MUTED))
                            .pb_2()
                            .child("Metadata"),
                    )
                    .child(Self::info_row("Created", &job.created_at))
                    .child(Self::info_row(
                        "Started",
                        job.started_at.as_deref().unwrap_or("\u{2014}"),
                    ))
                    .child(Self::info_row(
                        "Completed",
                        job.completed_at.as_deref().unwrap_or("\u{2014}"),
                    ))
                    .child(Self::info_row(
                        "Profile",
                        job.profile_name.as_deref().unwrap_or("\u{2014}"),
                    )),
            )
    }

    pub(super) fn render_result_panel(result: &ScrapeResult) -> Div {
        let json = serde_json::to_string_pretty(&result.extracted).unwrap_or_default();
        div()
            .rounded_xl()
            .border_1()
            .border_color(rgb(theme::BORDER_SUBTLE))
            .bg(rgb(theme::SURFACE_RAISED))
            .overflow_hidden()
            .flex()
            .flex_col()
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_4()
                    .px_5()
                    .py_3()
                    .border_b_1()
                    .border_color(rgb(theme::BORDER_SUBTLE))
                    .child(
                        div().text_sm().text_color(rgb(theme::TEXT_MUTED)).child(
                            SharedString::from(format!("HTTP {}", result.http_status)),
                        ),
                    )
                    .child(
                        div().text_sm().text_color(rgb(theme::TEXT_MUTED)).child(
                            SharedString::from(format!("{}ms", result.elapsed_ms)),
                        ),
                    )
                    .child(
                        div().text_sm().text_color(rgb(theme::TEXT_MUTED)).child(
                            SharedString::from(format!("{} bytes", result.html_length)),
                        ),
                    ),
            )
            .child(
                div()
                    .p_5()
                    .text_xs()
                    .text_color(rgb(theme::TEXT_SECONDARY))
                    .child(SharedString::from(json)),
            )
    }

    pub(super) fn render_error_badge(err: &str) -> Div {
        div()
            .rounded_lg()
            .p_3()
            .bg(Hsla {
                a: 0.05,
                ..rgb(theme::DANGER).into()
            })
            .border_1()
            .border_color(Hsla {
                a: 0.1,
                ..rgb(theme::DANGER).into()
            })
            .text_xs()
            .text_color(rgb(theme::DANGER))
            .child(SharedString::from(err.to_string()))
    }
}
