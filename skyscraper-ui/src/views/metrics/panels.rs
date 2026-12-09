use gpui::prelude::*;
use gpui::*;

use crate::components::button::{Button, ButtonVariant};
use crate::theme;

use super::MetricsView;

impl MetricsView {
    pub(super) fn render_detail_panels(&self) -> Div {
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
                            .unwrap_or_else(|| "\u{2014}".to_string())
                            .into(),
                        theme::TEXT_SECONDARY,
                    ))
                    .child(
                        Button::new("flush-cache", "Flush Cache")
                            .variant(ButtonVariant::Danger),
                    ),
            )
    }
}
