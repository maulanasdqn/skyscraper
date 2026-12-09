use gpui::prelude::*;
use gpui::*;

use crate::api::{ApiClient, CacheStats, Metrics, QueueStats};
use crate::components::button::{Button, ButtonVariant};
use crate::components::stat_card::StatCard;
use crate::state::AppState;
use crate::theme;

pub struct MetricsView {
    app_state: Entity<AppState>,
    metrics: Option<Metrics>,
    queue: Option<QueueStats>,
    cache: Option<CacheStats>,
    loading: bool,
}

impl MetricsView {
    pub fn new(app_state: Entity<AppState>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let mut view = Self {
            app_state,
            metrics: None,
            queue: None,
            cache: None,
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
            let metrics = client.get_metrics().await.ok();
            let queue = client.get_queue_stats().await.ok();
            let cache = client.get_cache_stats().await.ok();

            this.update(cx, |this, cx| {
                this.metrics = metrics;
                this.queue = queue;
                this.cache = cache;
                this.loading = false;
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    fn stat(val: Option<u64>) -> SharedString {
        val.map(|v| v.to_string())
            .unwrap_or_else(|| "—".to_string())
            .into()
    }

    fn queue_row(label: &str, value: SharedString, color: u32) -> Div {
        div()
            .flex()
            .justify_between()
            .text_sm()
            .child(
                div()
                    .text_color(rgb(theme::TEXT_MUTED))
                    .child(SharedString::from(label.to_string())),
            )
            .child(div().text_color(rgb(color)).child(value))
    }
}

impl Render for MetricsView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let hit_rate: SharedString = self
            .metrics
            .as_ref()
            .map(|m| {
                let total = m.cache_hits + m.cache_misses;
                if total > 0 {
                    format!("{}%", m.cache_hits * 100 / total)
                } else {
                    "0%".to_string()
                }
            })
            .unwrap_or_else(|| "—".to_string())
            .into();

        let cache_subtitle: SharedString = self
            .metrics
            .as_ref()
            .map(|m| format!("{} / {}", m.cache_hits, m.cache_hits + m.cache_misses))
            .unwrap_or_default()
            .into();

        div()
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
                            .child("Metrics"),
                    )
                    .child(
                        Button::new("refresh-metrics", "Refresh")
                            .variant(ButtonVariant::Ghost)
                            .on_click(cx.listener(|this, _event, window, cx| {
                                this.load(window, cx);
                            })),
                    ),
            )
            .child(
                div()
                    .flex()
                    .gap_3()
                    .child(
                        div().flex_1().child(StatCard::new(
                            "Processed",
                            Self::stat(self.metrics.as_ref().map(|m| m.jobs_processed)),
                        )),
                    )
                    .child(
                        div().flex_1().child(StatCard::new(
                            "Failed",
                            Self::stat(self.metrics.as_ref().map(|m| m.jobs_failed)),
                        )),
                    )
                    .child(
                        div().flex_1().child(StatCard::new(
                            "Timed Out",
                            Self::stat(self.metrics.as_ref().map(|m| m.jobs_timed_out)),
                        )),
                    )
                    .child(
                        div()
                            .flex_1()
                            .child(StatCard::new("Cache Hit", hit_rate).subtitle(cache_subtitle)),
                    ),
            )
            .child(
                div()
                    .flex()
                    .gap_3()
                    .child(
                        div()
                            .flex_1()
                            .rounded_xl()
                            .border_1()
                            .border_color(rgb(theme::BORDER_SUBTLE))
                            .bg(rgb(theme::SURFACE_RAISED))
                            .p_4()
                            .flex()
                            .flex_col()
                            .gap_2()
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(rgb(theme::TEXT_MUTED))
                                    .child("Queue"),
                            )
                            .child(Self::queue_row(
                                "Pending",
                                Self::stat(self.queue.as_ref().map(|q| q.pending)),
                                theme::WARNING,
                            ))
                            .child(Self::queue_row(
                                "Processing",
                                Self::stat(self.queue.as_ref().map(|q| q.processing)),
                                theme::INFO,
                            ))
                            .child(Self::queue_row(
                                "Scheduled",
                                Self::stat(self.queue.as_ref().map(|q| q.scheduled)),
                                theme::TEXT_SECONDARY,
                            ))
                            .child(Self::queue_row(
                                "Dead",
                                Self::stat(self.queue.as_ref().map(|q| q.dead)),
                                theme::DANGER,
                            ))
                            .child(
                                Button::new("retry-dead", "Retry Dead")
                                    .variant(ButtonVariant::Secondary),
                            ),
                    )
                    .child(
                        div()
                            .flex_1()
                            .rounded_xl()
                            .border_1()
                            .border_color(rgb(theme::BORDER_SUBTLE))
                            .bg(rgb(theme::SURFACE_RAISED))
                            .p_4()
                            .flex()
                            .flex_col()
                            .gap_2()
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(rgb(theme::TEXT_MUTED))
                                    .child("Cache"),
                            )
                            .child(Self::queue_row(
                                "Cached URLs",
                                Self::stat(self.cache.as_ref().map(|c| c.cached_urls)),
                                theme::TEXT_SECONDARY,
                            ))
                            .child(Self::queue_row(
                                "TTL",
                                self.cache
                                    .as_ref()
                                    .map(|c| format!("{}s", c.ttl_secs))
                                    .unwrap_or_else(|| "—".to_string())
                                    .into(),
                                theme::TEXT_SECONDARY,
                            ))
                            .child(
                                Button::new("flush-cache", "Flush Cache")
                                    .variant(ButtonVariant::Danger),
                            ),
                    ),
            )
    }
}
