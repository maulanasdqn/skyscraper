use gpui::prelude::*;
use gpui::*;

use crate::api::{ApiClient, Job, JobStatus};
use crate::components::badge::BadgeColor;
use crate::state::AppState;
use crate::theme;

mod table;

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
            let result = client.list_jobs(page, 20, filter.as_deref()).await;

            this.update(cx, |this, cx| {
                match result {
                    Ok(response) => {
                        this.jobs = response.data;
                        this.total_pages = response.pagination.total_pages;
                        this.total = response.pagination.total;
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
            return content.child(
                div()
                    .text_sm()
                    .text_color(rgb(theme::TEXT_MUTED))
                    .child("Loading..."),
            );
        }

        if jobs_snapshot.is_empty() {
            return content.child(self.render_empty_state());
        }

        content = content.child(self.render_job_table(&jobs_snapshot, cx));

        if self.total_pages > 1 {
            content = content.child(self.render_pagination(cx));
        }

        content
    }
}
