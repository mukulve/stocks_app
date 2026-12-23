#![warn(clippy::all, rust_2018_idioms)]

mod app;
mod chart_preset;
mod components;
mod net;
mod news;
mod news_sentiment;

#[cfg(not(target_arch = "wasm32"))]
#[path = "yahoo_finance.rs"]
mod yahoo_finance;

#[cfg(target_arch = "wasm32")]
#[path = "yahoo_finance_wasm.rs"]
mod yahoo_finance;

pub use app::TemplateApp;
