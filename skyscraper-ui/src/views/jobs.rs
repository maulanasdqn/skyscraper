use gpui::prelude::*;
use gpui::*;

use crate::api::{ApiClient, Job, JobStatus};
use crate::components::badge::{Badge, BadgeColor};
use crate::components::button::{Button, ButtonVariant};
use crate::state::AppState;
use crate::theme;

pub struct JobsView {
    app_state: Entity<AppState>,
    jobs: Vec<Job>,
    loading: bool,
    page: u32,
    total_pages: u32,
    total: u64,
    status_filter: Option<String>,
}

impl JobsView {
    pub fn new(app_state: Entity<AppState>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let mut view = Self {
            app_state,
            jobs: Vec::new(),
            loading: true,
            page: 1,
            total_pages: 1,
            total: 0,
            status_filter: None,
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
        let page = self.page;
        let filter = self.status_filter.clone();

        cx.spawn_in(window, async move |this, cx| {
            let result = client
                .list_jobs(page, 20, filter.as_deref())
                .await;

            this.update(cx, |this, cx| {
                match result {
                    Ok(resp) => {
                        this.jobs = resp.data;
                        this.total_pages = resp.pagination.total_pages;
                        this.total = resp.pagination.total;
                    }
                    Err(_) => {
                        this.jobs.clear();
                    }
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

    fn truncate_url(url: &str, max: usize) -> String {
        if url.len() <= max {
            url.to_string()
        } else {
            format!("{}...", &url[..max])
        }
    }
}

impl Render for JobsView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let jobs_snapshot: Vec<(String, String, JobStatus, String)> = self
            .jobs
            .iter()
            .map(|j| {
                (
                    j.id.clone(),
                    j.request.url.clone(),
                    j.status.clone(),
                    j.created_at.clone(),
                )
            })
            .collect();

        let mut content = div()
            .size_full()
            .p_6()
            .flex()
            .flex_col()
            .gap_4()
            .child(
                div()
                    .flex()
                    .justify_between()
                    .items_center()
                    .child(
                        div()
                            .text_lg()
                            .text_color(rgb(theme::TEXT_PRIMARY))
                            .child("Jobs"),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(rgb(theme::TEXT_MUTED))
                            .child(SharedString::from(format!("{} total", self.total))),
                    ),
            );

        if self.loading {
            content = content.child(
                div()
                    .text_sm()
                    .text_color(rgb(theme::TEXT_MUTED))
                    .child("Loading..."),
            );
        } else if jobs_snapshot.is_empty() {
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
                            .child("No jobs found"),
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

            // Header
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
                    ),
            );

            for (id, url, status, created) in &jobs_snapshot {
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

            content = content.child(table);

            // Pagination
            if self.total_pages > 1 {
                content = content.child(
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
                        ),
                );
            }
        }

        content
    }
}
