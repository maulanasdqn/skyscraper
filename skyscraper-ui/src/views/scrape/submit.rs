use gpui::prelude::*;
use gpui::*;

use crate::api::{ApiClient, ScrapeSubmitRequest};

use super::ScrapeView;

impl ScrapeView {
    pub(super) fn submit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.loading = true;
        self.error = None;
        self.result_json = None;
        cx.notify();

        let state = self.app_state.read(cx).clone();
        let url = self.url_input.read(cx).content().to_string();
        let selectors_raw = self.selectors_input.read(cx).content().to_string();
        let wait_ms_str = self.wait_ms_input.read(cx).content().to_string();
        let sync = self.sync_mode;

        let extract: Vec<String> = selectors_raw
            .split(',')
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect();
        let wait_ms = wait_ms_str.parse::<u64>().unwrap_or(0);

        let mut client = ApiClient::new(&state.api_base_url, &state.admin_key);
        client.tenant_key = state.tenant_key.clone();

        let request = ScrapeSubmitRequest {
            url,
            extract,
            script: None,
            screenshot: false,
            include_html: false,
            wait_ms,
            headful: false,
            geo: None,
            proxy_strategy: "round_robin".to_string(),
            profile_strategy: "random".to_string(),
        };

        let timeout = if sync { Some(30000) } else { None };

        cx.spawn_in(window, async move |this, cx| {
            let result = client.submit_scrape(&request, timeout).await;
            this.update(cx, |this, cx| {
                match result {
                    Ok(val) => {
                        this.result_json =
                            Some(serde_json::to_string_pretty(&val).unwrap_or_default());
                    }
                    Err(e) => {
                        this.error = Some(e.to_string());
                    }
                }
                this.loading = false;
                cx.notify();
            })
            .ok();
        })
        .detach();
    }
}
