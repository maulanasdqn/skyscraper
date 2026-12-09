use gpui::prelude::*;
use gpui::*;

use crate::theme;

pub struct TextInput {
    content: String,
    placeholder: SharedString,
    focus_handle: FocusHandle,
}

impl TextInput {
    pub fn new(
        placeholder: impl Into<SharedString>,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        Self {
            content: String::new(),
            placeholder: placeholder.into(),
            focus_handle: cx.focus_handle(),
        }
    }

    pub fn set_content(&mut self, content: String) {
        self.content = content;
    }

    pub fn content(&self) -> &str {
        &self.content
    }

    fn handle_key_down(
        &mut self,
        event: &KeyDownEvent,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let key = &event.keystroke.key;
        let ctrl = event.keystroke.modifiers.platform || event.keystroke.modifiers.control;
        let mut changed = false;

        if key == "backspace" {
            if ctrl {
                if !self.content.is_empty() {
                    self.content.clear();
                    changed = true;
                }
            } else if self.content.pop().is_some() {
                changed = true;
            }
        } else if key == "space" && !ctrl {
            self.content.push(' ');
            changed = true;
        } else if let Some(key_char) = &event.keystroke.key_char {
            if !key_char.is_empty() && !ctrl {
                self.content.push_str(key_char);
                changed = true;
            }
        } else if key.len() == 1 && !ctrl {
            self.content.push_str(key);
            changed = true;
        }

        if changed {
            cx.notify();
        }
    }
}

impl Render for TextInput {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let focused = self.focus_handle.is_focused(window);
        let display_text: SharedString = if self.content.is_empty() {
            self.placeholder.clone()
        } else {
            self.content.clone().into()
        };
        let text_color = if self.content.is_empty() {
            rgb(theme::TEXT_MUTED)
        } else {
            rgb(theme::TEXT_PRIMARY)
        };

        let border = if focused {
            rgb(theme::ACCENT)
        } else {
            rgb(theme::BORDER_SUBTLE)
        };

        div()
            .track_focus(&self.focus_handle)
            .on_key_down(cx.listener(Self::handle_key_down))
            .id("text-input")
            .w_full()
            .px_3()
            .py_2()
            .rounded_lg()
            .border_1()
            .border_color(border)
            .bg(rgb(theme::SURFACE_RAISED))
            .text_sm()
            .text_color(text_color)
            .cursor_text()
            .on_click({
                let focus = self.focus_handle.clone();
                move |_event, window, _cx| {
                    focus.focus(window);
                }
            })
            .child(display_text)
    }
}
