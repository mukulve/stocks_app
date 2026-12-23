#![warn(clippy::all, rust_2018_idioms)]

mod app;
mod news;
mod news_sentiment;
mod yahoo_finance;
mod components;
mod chart_preset;
pub use app::TemplateApp;