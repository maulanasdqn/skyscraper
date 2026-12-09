use gpui::prelude::*;
use gpui::*;

use crate::api::{ApiClient, Job, JobStatus};
use crate::components::badge::BadgeColor;
use crate::state::AppState;
use crate::theme;

mod panels;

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
            let result = client.fetch_job(&job_id).await;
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

        content = content.child(self.render_breadcrumb(cx));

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
            content = content.child(self.render_status_actions(job));
            content = content.child(self.render_request_panels(job));
            if let Some(ref result) = job.result {
                content = content.child(Self::render_result_panel(result));
            }
            if let Some(ref err) = job.error {
                content = content.child(Self::render_error_badge(err));
            }
        }

        content
    }
}
