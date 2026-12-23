//! Everything that differs between native and web networking.

#[cfg(not(target_arch = "wasm32"))]
use std::time::Duration;

/// Browsers block cross-origin calls to these APIs (CORS), so the web build
/// goes through the proxy in Trunk.toml on the page's own origin.
#[cfg(target_arch = "wasm32")]
fn proxied(path: &str) -> String {
    // Ollama runs on your own machine, so the Worker can't reach it.
    if path == "ollama" {
        let origin = web_sys::window()
            .and_then(|w| w.location().origin().ok())
            .unwrap_or_default();
        return format!("{origin}/{path}");
    }
    format!("https://weathered-block-ddf4.mukul262012.workers.dev/{path}")
}

macro_rules! base_url {
    ($name:ident, $native:literal, $web:literal) => {
        pub fn $name() -> String {
            #[cfg(target_arch = "wasm32")]
            return proxied($web);
            #[cfg(not(target_arch = "wasm32"))]
            return $native.to_owned();
        }
    };
}

base_url!(yahoo_base, "https://query1.finance.yahoo.com", "yahoo");
base_url!(news_base, "https://newsapi.org", "newsapi");
base_url!(ollama_base, "http://localhost:11434", "ollama");

pub fn client() -> Result<reqwest::Client, String> {
    let builder = reqwest::Client::builder();

    // The browser controls these itself on the web.
    #[cfg(not(target_arch = "wasm32"))]
    let builder = builder
        .user_agent("Mozilla/5.0 stocks-egui-app/0.1")
        .connect_timeout(Duration::from_secs(10))
        .timeout(Duration::from_secs(120));

    builder.build().map_err(|e| e.to_string())
}
