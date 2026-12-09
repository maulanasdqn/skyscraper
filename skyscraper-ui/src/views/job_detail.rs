use gpui::prelude::*;
use gpui::*;

use crate::api::{ApiClient, Job, JobStatus};
use crate::components::badge::{Badge, BadgeColor};
use crate::components::button::{Button, ButtonVariant};
use crate::state::AppState;
use crate::theme;

pub struct JobDetailView {
    app_state: Entity<AppState>,
    job_id: String,
    job: Option<Job>,
    loading: bool,
    error: Option<String>,
}

impl JobDetailView {
    pub fn new(
        app_state: Entity<AppState>,
        job_id: String,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let mut view = Self {
            app_state,
            job_id,
            job: None,
            loading: true,
            error: None,
        };
        view.load(window, cx);
        view
    }

    fn load(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.loading = true;
        cx.notify();

        let state = self.app_state.read(cx).clone();
        let mut client = ApiClient::new(&state.api_base_url, &state.admin_key);
        client.tenant_key = state.tenant_key.clone();
        let job_id = self.job_id.clone();

        cx.spawn_in(window, async move |this, cx| {
            let result = client.get_job(&job_id).await;
            this.update(cx, |this, cx| {
                match result {
                    Ok(job) => this.job = Some(job),
                    Err(e) => this.error = Some(e.to_string()),
                }
                this.loading = false;
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    fn status_color(status: &JobStatus) -> BadgeColor {
        match status {
            JobStatus::Completed => BadgeColor::Green,
            JobStatus::Running => BadgeColor::Blue,
            JobStatus::Pending => BadgeColor::Yellow,
            JobStatus::Scheduled => BadgeColor::Blue,
            JobStatus::Failed => BadgeColor::Red,
            JobStatus::Dead => BadgeColor::Gray,
        }
    }

    fn info_row(label: &str, value: &str) -> Div {
        div()
            .flex()
            .justify_between()
            .text_sm()
            .child(
                div()
                    .text_color(rgb(theme::TEXT_MUTED))
                    .child(SharedString::from(label.to_string())),
            )
            .child(
                div()
                    .text_color(rgb(theme::TEXT_SECONDARY))
                    .child(SharedString::from(value.to_string())),
            )
    }
}

impl Render for JobDetailView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let mut content = div().size_full().p_6().flex().flex_col().gap_4();

        // Breadcrumb
        content = content.child(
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
                ),
        );

        if self.loading {
            return content.child(
                div()
                    .text_sm()
                    .text_color(rgb(theme::TEXT_MUTED))
                    .child("Loading..."),
            );
        }

        if let Some(ref err) = self.error {
            return content.child(
                div()
                    .rounded_xl()
                    .border_1()
                    .border_color(rgb(theme::DANGER))
                    .p_4()
                    .text_sm()
                    .text_color(rgb(theme::DANGER))
                    .child(SharedString::from(err.clone())),
            );
        }

        if let Some(ref job) = self.job {
            // Status badge + actions
            let mut actions = div().flex().items_center().gap_2().child(Badge::new(
                job.status.to_string(),
                Self::status_color(&job.status),
            ));

            if job.status == JobStatus::Pending {
                actions = actions.child(
                    Button::new("cancel-job", "Cancel")
                        .variant(ButtonVariant::Danger),
                );
            }
            if job.status == JobStatus::Failed || job.status == JobStatus::Dead {
                actions = actions.child(
                    Button::new("retry-job", "Retry")
                        .variant(ButtonVariant::Secondary),
                );
            }
            content = content.child(actions);

            // Info panels
            content = content.child(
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
                                job.started_at.as_deref().unwrap_or("—"),
                            ))
                            .child(Self::info_row(
                                "Completed",
                                job.completed_at.as_deref().unwrap_or("—"),
                            ))
                            .child(Self::info_row(
                                "Profile",
                                job.profile_name.as_deref().unwrap_or("—"),
                            )),
                    ),
            );

            // Result
            if let Some(ref result) = job.result {
                let json = serde_json::to_string_pretty(&result.extracted).unwrap_or_default();
                content = content.child(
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
                                        SharedString::from(format!(
                                            "HTTP {}",
                                            result.http_status
                                        )),
                                    ),
                                )
                                .child(
                                    div().text_sm().text_color(rgb(theme::TEXT_MUTED)).child(
                                        SharedString::from(format!("{}ms", result.elapsed_ms)),
                                    ),
                                )
                                .child(
                                    div().text_sm().text_color(rgb(theme::TEXT_MUTED)).child(
                                        SharedString::from(format!(
                                            "{} bytes",
                                            result.html_length
                                        )),
                                    ),
                                ),
                        )
                        .child(
                            div()
                                .p_5()
                                .text_xs()
                                .text_color(rgb(theme::TEXT_SECONDARY))
                                .child(SharedString::from(json)),
                        ),
                );
            }

            if let Some(ref err) = job.error {
                content = content.child(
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
                        .child(SharedString::from(err.clone())),
                );
            }
        }

        content
    }
}
