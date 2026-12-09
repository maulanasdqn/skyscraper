use gpui::prelude::*;
use gpui::*;

use crate::api::ApiClient;
use crate::components::button::{Button, ButtonVariant};
use crate::components::text_input::TextInput;
use crate::state::AppState;
use crate::theme;

pub struct SettingsView {
    app_state: Entity<AppState>,
    admin_key_input: Entity<TextInput>,
    tenant_key_input: Entity<TextInput>,
    api_url_input: Entity<TextInput>,
    webhook_input: Entity<TextInput>,
    connection_status: Option<String>,
}

impl SettingsView {
    pub fn new(app_state: Entity<AppState>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let state = app_state.read(cx).clone();

        let admin_key_input = cx.new(|cx| {
            let mut input = TextInput::new("Admin API Key", window, cx);
            input.set_content(state.admin_key.clone());
            input
        });
        let tenant_key_input = cx.new(|cx| {
            let mut input = TextInput::new("Tenant API Key", window, cx);
            if let Some(ref key) = state.tenant_key {
                input.set_content(key.clone());
            }
            input
        });
        let api_url_input = cx.new(|cx| {
            let mut input = TextInput::new("http://localhost:3000/api/v1", window, cx);
            input.set_content(state.api_base_url.clone());
            input
        });
        let webhook_input = cx.new(|cx| {
            let mut input = TextInput::new("https://your-webhook.example.com/hook", window, cx);
            if let Some(ref url) = state.webhook_url {
                input.set_content(url.clone());
            }
            input
        });

        Self {
            app_state,
            admin_key_input,
            tenant_key_input,
            api_url_input,
            webhook_input,
            connection_status: None,
        }
    }

    fn save(&mut self, cx: &mut Context<Self>) {
        let admin_key = self.admin_key_input.read(cx).content().to_string();
        let tenant_key = self.tenant_key_input.read(cx).content().to_string();
        let api_url = self.api_url_input.read(cx).content().to_string();
        let webhook_url = self.webhook_input.read(cx).content().to_string();

        self.app_state.update(cx, |state, _cx| {
            state.admin_key = admin_key;
            state.tenant_key = if tenant_key.is_empty() {
                None
            } else {
                Some(tenant_key)
            };
            state.api_base_url = if api_url.is_empty() {
                "http://localhost:3000/api/v1".to_string()
            } else {
                api_url
            };
            state.webhook_url = if webhook_url.is_empty() {
                None
            } else {
                Some(webhook_url)
            };
        });
        cx.notify();
    }

    fn test_connection(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.connection_status = Some("Testing...".to_string());
        cx.notify();

        let state = self.app_state.read(cx).clone();
        let client = ApiClient::new(&state.api_base_url, &state.admin_key);

        cx.spawn_in(window, async move |this, cx| {
            let result = client.fetch_health().await;
            this.update(cx, |this, cx| {
                this.connection_status = Some(match result {
                    Ok(_) => "Connected".to_string(),
                    Err(e) => format!("Failed: {}", e),
                });
                cx.notify();
            })
            .ok();
        })
        .detach();
    }
}

impl Render for SettingsView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let status_color = match self.connection_status.as_deref() {
            Some("Connected") => rgb(theme::SUCCESS),
            Some(s) if s.starts_with("Failed") => rgb(theme::DANGER),
            _ => rgb(theme::TEXT_MUTED),
        };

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
                    .child("Settings"),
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
                    .gap_4()
                    .child(
                        div()
                            .text_xs()
                            .text_color(rgb(theme::TEXT_MUTED))
                            .child("API Base URL"),
                    )
                    .child(self.api_url_input.clone())
                    .child(
                        div()
                            .text_xs()
                            .text_color(rgb(theme::TEXT_MUTED))
                            .child("Admin API Key"),
                    )
                    .child(self.admin_key_input.clone())
                    .child(
                        div()
                            .text_xs()
                            .text_color(rgb(theme::TEXT_MUTED))
                            .child("Tenant API Key"),
                    )
                    .child(self.tenant_key_input.clone())
                    .child(
                        div()
                            .text_xs()
                            .text_color(rgb(theme::TEXT_MUTED))
                            .child("Webhook URL"),
                    )
                    .child(self.webhook_input.clone())
                    .child(
                        div()
                            .flex()
                            .gap_2()
                            .child(
                                Button::new("save-settings", "Save")
                                    .variant(ButtonVariant::Primary)
                                    .on_click(cx.listener(|this, _event, _window, cx| {
                                        this.save(cx);
                                    })),
                            )
                            .child(
                                Button::new("test-connection", "Test Connection")
                                    .variant(ButtonVariant::Secondary)
                                    .on_click(cx.listener(|this, _event, window, cx| {
                                        this.test_connection(window, cx);
                                    })),
                            ),
                    )
                    .when_some(self.connection_status.clone(), |el, status| {
                        el.child(
                            div()
                                .text_xs()
                                .text_color(status_color)
                                .child(SharedString::from(status)),
                        )
                    }),
            )
    }
}
