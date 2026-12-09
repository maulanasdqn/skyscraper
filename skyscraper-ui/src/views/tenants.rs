use gpui::prelude::*;
use gpui::*;

use crate::api::{ApiClient, Tenant, TenantPlan};
use crate::components::badge::{Badge, BadgeColor};
use crate::components::button::{Button, ButtonVariant};
use crate::state::AppState;
use crate::theme;

pub struct TenantsView {
    app_state: Entity<AppState>,
    tenants: Vec<Tenant>,
    loading: bool,
}

impl TenantsView {
    pub fn new(app_state: Entity<AppState>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let mut view = Self {
            app_state,
            tenants: Vec::new(),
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
            let result = client.list_tenants().await;
            this.update(cx, |this, cx| {
                match result {
                    Ok(tenants) => this.tenants = tenants,
                    Err(_) => this.tenants.clear(),
                }
                this.loading = false;
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    fn plan_color(plan: &TenantPlan) -> BadgeColor {
        match plan {
            TenantPlan::Free => BadgeColor::Gray,
            TenantPlan::Starter => BadgeColor::Blue,
            TenantPlan::Pro => BadgeColor::Purple,
            TenantPlan::Business => BadgeColor::Orange,
        }
    }
}

impl Render for TenantsView {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        let mut content = div().size_full().p_6().flex().flex_col().gap_4().child(
            div()
                .flex()
                .justify_between()
                .items_center()
                .child(
                    div()
                        .text_lg()
                        .text_color(rgb(theme::TEXT_PRIMARY))
                        .child("Tenants"),
                )
                .child(
                    Button::new("create-tenant", "Create Tenant")
                        .variant(ButtonVariant::Primary),
                ),
        );

        if self.loading {
            content = content.child(
                div()
                    .text_sm()
                    .text_color(rgb(theme::TEXT_MUTED))
                    .child("Loading..."),
            );
        } else if self.tenants.is_empty() {
            content = content.child(
                div()
                    .rounded_xl()
                    .border_1()
                    .border_color(rgb(theme::BORDER_SUBTLE))
                    .bg(rgb(theme::SURFACE_RAISED))
                    .p_8()
                    .flex()
                    .justify_center()
                    .child(
                        div()
                            .text_sm()
                            .text_color(rgb(theme::TEXT_MUTED))
                            .child("No tenants yet"),
                    ),
            );
        } else {
            let mut table = div()
                .rounded_xl()
                .border_1()
                .border_color(rgb(theme::BORDER_SUBTLE))
                .bg(rgb(theme::SURFACE_RAISED))
                .overflow_hidden()
                .flex()
                .flex_col();

            table = table.child(
                div()
                    .flex()
                    .border_b_1()
                    .border_color(rgb(theme::BORDER_SUBTLE))
                    .child(
                        div()
                            .flex_1()
                            .px_4()
                            .py_2()
                            .text_xs()
                            .text_color(rgb(theme::TEXT_MUTED))
                            .child("Email"),
                    )
                    .child(
                        div()
                            .w(px(90.0))
                            .px_4()
                            .py_2()
                            .text_xs()
                            .text_color(rgb(theme::TEXT_MUTED))
                            .child("Plan"),
                    )
                    .child(
                        div()
                            .w(px(70.0))
                            .px_4()
                            .py_2()
                            .text_xs()
                            .text_color(rgb(theme::TEXT_MUTED))
                            .child("RPM"),
                    )
                    .child(
                        div()
                            .w(px(90.0))
                            .px_4()
                            .py_2()
                            .text_xs()
                            .text_color(rgb(theme::TEXT_MUTED))
                            .child("Active"),
                    ),
            );

            for tenant in &self.tenants {
                let plan_badge = Badge::new(tenant.plan.to_string(), Self::plan_color(&tenant.plan));
                let active_badge = if tenant.active {
                    Badge::new("active", BadgeColor::Green)
                } else {
                    Badge::new("inactive", BadgeColor::Red)
                };

                table = table.child(
                    div()
                        .flex()
                        .border_b_1()
                        .border_color(Hsla {
                            a: 0.3,
                            ..rgb(theme::BORDER_SUBTLE).into()
                        })
                        .child(
                            div()
                                .flex_1()
                                .px_4()
                                .py_3()
                                .text_sm()
                                .text_color(rgb(theme::TEXT_SECONDARY))
                                .child(SharedString::from(tenant.email.clone())),
                        )
                        .child(div().w(px(90.0)).px_4().py_3().child(plan_badge))
                        .child(
                            div()
                                .w(px(70.0))
                                .px_4()
                                .py_3()
                                .text_sm()
                                .text_color(rgb(theme::TEXT_MUTED))
                                .child(SharedString::from(tenant.rate_limit_rpm.to_string())),
                        )
                        .child(div().w(px(90.0)).px_4().py_3().child(active_badge)),
                );
            }

            content = content.child(table);
        }

        content
    }
}
