use gpui::prelude::*;
use gpui::*;

use crate::theme;

#[derive(IntoElement)]
pub struct StatCard {
    label: SharedString,
    value: SharedString,
    subtitle: Option<SharedString>,
}

impl StatCard {
    pub fn new(label: impl Into<SharedString>, value: impl Into<SharedString>) -> Self {
        Self {
            label: label.into(),
            value: value.into(),
            subtitle: None,
        }
    }

    pub fn subtitle(mut self, subtitle: impl Into<SharedString>) -> Self {
        self.subtitle = Some(subtitle.into());
        self
    }
}

impl RenderOnce for StatCard {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let mut el = div()
            .rounded_xl()
            .border_1()
            .border_color(rgb(theme::BORDER_SUBTLE))
            .bg(rgb(theme::SURFACE_RAISED))
            .p_4()
            .flex()
            .flex_col()
            .gap_1()
            .child(
                div()
                    .text_xs()
                    .text_color(rgb(theme::TEXT_MUTED))
                    .child(self.label),
            )
            .child(
                div()
                    .text_2xl()
                    .text_color(rgb(theme::TEXT_PRIMARY))
                    .child(self.value),
            );

        if let Some(subtitle) = self.subtitle {
            el = el.child(
                div()
                    .text_xs()
                    .text_color(rgb(theme::TEXT_MUTED))
                    .child(subtitle),
            );
        }

        el
    }
}
