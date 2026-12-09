use gpui::prelude::*;
use gpui::*;

use crate::theme;

#[derive(Clone, Copy, PartialEq)]
pub enum BadgeColor {
    Green,
    Yellow,
    Red,
    Blue,
    Gray,
    Purple,
    Orange,
}

impl BadgeColor {
    fn bg(&self) -> Hsla {
        let base: Hsla = match self {
            Self::Green => rgb(theme::SUCCESS).into(),
            Self::Yellow => rgb(theme::WARNING).into(),
            Self::Red => rgb(theme::DANGER).into(),
            Self::Blue => rgb(theme::INFO).into(),
            Self::Gray => rgb(theme::TEXT_MUTED).into(),
            Self::Purple => rgb(theme::ACCENT).into(),
            Self::Orange => rgb(theme::WARNING).into(),
        };
        Hsla {
            a: base.a * 0.15,
            ..base
        }
    }

    fn text_color(&self) -> Hsla {
        match self {
            Self::Green => rgb(theme::SUCCESS).into(),
            Self::Yellow => rgb(theme::WARNING).into(),
            Self::Red => rgb(theme::DANGER).into(),
            Self::Blue => rgb(theme::INFO).into(),
            Self::Gray => rgb(theme::TEXT_MUTED).into(),
            Self::Purple => rgb(theme::ACCENT).into(),
            Self::Orange => rgb(theme::WARNING).into(),
        }
    }
}

#[derive(IntoElement)]
pub struct Badge {
    label: SharedString,
    color: BadgeColor,
}

impl Badge {
    pub fn new(label: impl Into<SharedString>, color: BadgeColor) -> Self {
        Self {
            label: label.into(),
            color,
        }
    }
}

impl RenderOnce for Badge {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        div()
            .px_2()
            .py_0p5()
            .rounded(px(9999.0))
            .bg(self.color.bg())
            .text_color(self.color.text_color())
            .text_xs()
            .child(self.label)
    }
}
