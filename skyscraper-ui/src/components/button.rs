use gpui::prelude::*;
use gpui::*;

use crate::theme;

#[derive(Clone, Copy, PartialEq)]
pub enum ButtonVariant {
    Primary,
    Secondary,
    Ghost,
    Danger,
}

#[derive(IntoElement)]
pub struct Button {
    id: ElementId,
    label: SharedString,
    variant: ButtonVariant,
    disabled: bool,
    on_click: Option<Box<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>>,
}

impl Button {
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            variant: ButtonVariant::Primary,
            disabled: false,
            on_click: None,
        }
    }

    pub fn variant(mut self, variant: ButtonVariant) -> Self {
        self.variant = variant;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Box::new(handler));
        self
    }
}

impl RenderOnce for Button {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let accent: Hsla = rgb(theme::ACCENT).into();
        let danger: Hsla = rgb(theme::DANGER).into();

        let (bg, text_color, hover_bg): (Hsla, Hsla, Hsla) = match self.variant {
            ButtonVariant::Primary => (
                accent,
                rgb(theme::TEXT_PRIMARY).into(),
                accent.opacity(0.85),
            ),
            ButtonVariant::Secondary => (
                rgb(theme::SURFACE_RAISED).into(),
                rgb(theme::TEXT_SECONDARY).into(),
                rgb(theme::SURFACE_OVERLAY).into(),
            ),
            ButtonVariant::Ghost => (
                transparent_black(),
                rgb(theme::TEXT_MUTED).into(),
                rgb(theme::SURFACE_RAISED).into(),
            ),
            ButtonVariant::Danger => (
                danger,
                rgb(theme::TEXT_PRIMARY).into(),
                danger.opacity(0.85),
            ),
        };

        let opacity = if self.disabled { 0.5 } else { 1.0 };

        let el = div()
            .id(self.id)
            .px_3()
            .py_1p5()
            .rounded_lg()
            .bg(bg)
            .text_color(text_color)
            .text_sm()
            .cursor_pointer()
            .opacity(opacity)
            .hover(|s| s.bg(hover_bg))
            .child(self.label);

        if let Some(handler) = self.on_click {
            if !self.disabled {
                return el.on_click(handler).into_any_element();
            }
        }

        el.into_any_element()
    }
}
