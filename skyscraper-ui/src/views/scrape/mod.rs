use gpui::prelude::*;
use gpui::*;

use crate::components::button::{Button, ButtonVariant};
use crate::components::text_input::TextInput;
use crate::state::AppState;
use crate::theme;

mod submit;

pub struct ScrapeView {
    app_state: Entity<AppState>,
    url_input: Entity<TextInput>,
    selectors_input: Entity<TextInput>,
    wait_ms_input: Entity<TextInput>,
    result_json: Option<String>,
    error: Option<String>,
    loading: bool,
    sync_mode: bool,
}

impl ScrapeView {
    pub fn new(app_state: Entity<AppState>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let url_input = cx.new(|cx| TextInput::new("https://example.com", window, cx));
        let selectors_input = cx.new(|cx| TextInput::new("h1, .title, .price", window, cx));
        let wait_ms_input = cx.new(|cx| {
            let mut input = TextInput::new("0", window, cx);
            input.set_content("0".to_string());
            input
        });

        Self {
            app_state,
            url_input,
            selectors_input,
            wait_ms_input,
            result_json: None,
            error: None,
            loading: false,
            sync_mode: true,
        }
    }
}

impl Render for ScrapeView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let sync = self.sync_mode;

        div()
            .size_full()
            .p_6()
            .flex()
            .flex_col()
            .gap_4()
            .child(
                div()
                    .text_lg()
                    .text_color(rgb(theme::TEXT_PRIMARY))
                    .child("Scrape Playground"),
            )
            .child(
                div()
                    .rounded_xl()
                    .border_1()
                    .border_color(rgb(theme::BORDER_SUBTLE))
                    .bg(rgb(theme::SURFACE_RAISED))
                    .p_5()
                    .flex()
                    .flex_col()
                    .gap_3()
                    .child(
                        div()
                            .text_xs()
                            .text_color(rgb(theme::TEXT_MUTED))
                            .child("URL"),
                    )
                    .child(self.url_input.clone())
                    .child(
                        div()
                            .text_xs()
                            .text_color(rgb(theme::TEXT_MUTED))
                            .child("CSS Selectors (comma-separated)"),
                    )
                    .child(self.selectors_input.clone())
                    .child(
                        div()
                            .text_xs()
                            .text_color(rgb(theme::TEXT_MUTED))
                            .child("Wait (ms)"),
                    )
                    .child(self.wait_ms_input.clone())
                    .child(
                        div()
                            .flex()
                            .gap_2()
                            .items_center()
                            .child(
                                div()
                                    .id("mode-toggle")
                                    .px_3()
                                    .py_1()
                                    .rounded_lg()
                                    .bg(if sync {
                                        rgb(theme::ACCENT)
                                    } else {
                                        rgb(theme::SURFACE_OVERLAY)
                                    })
                                    .text_xs()
                                    .text_color(rgb(theme::TEXT_PRIMARY))
                                    .cursor_pointer()
                                    .on_click(cx.listener(|this, _event, _window, cx| {
                                        this.sync_mode = !this.sync_mode;
                                        cx.notify();
                                    }))
                                    .child(if sync { "Sync" } else { "Async" }),
                            )
                            .child(
                                Button::new("submit-scrape", "Scrape")
                                    .variant(ButtonVariant::Primary)
                                    .on_click(cx.listener(|this, _event, window, cx| {
                                        this.submit(window, cx);
                                    })),
                            ),
                    ),
            )
            .when(self.loading, |el| {
                el.child(
                    div()
                        .text_sm()
                        .text_color(rgb(theme::TEXT_MUTED))
                        .child("Loading..."),
                )
            })
            .when_some(self.error.clone(), |el, err| {
                el.child(
                    div()
                        .rounded_xl()
                        .border_1()
                        .border_color(rgb(theme::DANGER))
                        .bg(Hsla {
                            a: 0.05,
                            ..rgb(theme::DANGER).into()
                        })
                        .p_4()
                        .text_sm()
                        .text_color(rgb(theme::DANGER))
                        .child(SharedString::from(err)),
                )
            })
            .when_some(self.result_json.clone(), |el, json| {
                el.child(
                    div()
                        .rounded_xl()
                        .border_1()
                        .border_color(rgb(theme::BORDER_SUBTLE))
                        .bg(rgb(theme::SURFACE_RAISED))
                        .p_4()
                        .overflow_hidden()
                        .child(
                            div()
                                .text_xs()
                                .text_color(rgb(theme::TEXT_MUTED))
                                .pb_2()
                                .child("Result"),
                        )
                        .child(
                            div()
                                .text_xs()
                                .text_color(rgb(theme::TEXT_SECONDARY))
                                .child(SharedString::from(json)),
                        ),
                )
            })
    }
}
