use crate::{
    chart_preset::ChartPreset,
    components::{
        article_card,
        history_card::{self, History_Card},
        sentiment_gauge,
    },
    news::{News, get_news_for_ticker},
    yahoo_finance::{HistoryPreset, Stock_Info, get_stock_data},
};

use crate::news_sentiment::{BatchSentiment, analyze_sentiment_with_ollama};

use egui_charts::{
    ChartType,
    config::{ChartOptions, CrosshairMode},
    ui_kit::ext::UiExt,
    widget::Chart,
};
use std::{
    sync::mpsc::{self, Receiver},
    thread,
};

/// We derive Deserialize/Serialize so we can persist app state on shutdown.
#[derive(serde::Deserialize, serde::Serialize)]
#[serde(default)] // if we add new fields, give them default values when deserializing old state
pub struct TemplateApp {
    // Example stuff:
    api_key: String,

    ticker: String,

    model: String,

    #[serde(skip)]
    history: Vec<History_Card>,

    #[serde(skip)]
    history_period: HistoryPreset,

    #[serde(skip)] // This how you opt-out of serialization of a field
    value: f32,

    #[serde(skip)]
    is_loading_news: bool,

    #[serde(skip)]
    news_channel: Option<Receiver<Result<News, String>>>,

    #[serde(skip)]
    news: Option<News>,

    #[serde(skip)]
    is_loading_stock_info: bool,

    #[serde(skip)]
    stock_channel: Option<Receiver<Result<Stock_Info, String>>>,

    #[serde(skip)]
    stock: Option<Stock_Info>,

    #[serde(skip)]
    chart: Option<Chart>,

    #[serde(skip)]
    is_loading_sentiment_info: bool,

    #[serde(skip)]
    sentiment_channel: Option<Receiver<Result<BatchSentiment, String>>>,

    #[serde(skip)]
    sentiment: Option<BatchSentiment>,

    #[serde(skip)]
    chart_preset: ChartPreset,

    #[serde(skip)]
    error: Option<String>,
}

impl Default for TemplateApp {
    fn default() -> Self {
        Self {
            // Example stuff:
            history_period: HistoryPreset::OneYearDaily,
            model: "".to_owned(),
            api_key: "".to_owned(),
            ticker: "".to_owned(),
            value: 2.7,
            history: Vec::new(),
            is_loading_news: false,
            news_channel: None,
            news: None,
            is_loading_stock_info: false,
            stock_channel: None,
            stock: None,
            chart: None,
            is_loading_sentiment_info: false,
            sentiment_channel: None,
            sentiment: None,
            chart_preset: ChartPreset::default(),
            error: None,
        }
    }
}

#[cfg(target_arch = "wasm32")]
fn spawn_async_task<F>(future: F)
where
    F: std::future::Future<Output = ()> + 'static,
{
    wasm_bindgen_futures::spawn_local(future);
}

#[cfg(not(target_arch = "wasm32"))]
fn spawn_async_task<F>(future: F)
where
    F: std::future::Future<Output = ()> + Send + 'static,
{
    std::thread::spawn(move || {
        let runtime = tokio::runtime::Runtime::new().expect("Failed to create Tokio runtime");

        runtime.block_on(future);
    });
}

impl TemplateApp {
    /// Called once before the first frame.
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        // This is also where you can customize the look and feel of egui using
        // `cc.egui_ctx.set_visuals` and `cc.egui_ctx.set_fonts`.
        egui_extras::install_image_loaders(&cc.egui_ctx);

        // Load previous app state (if any).
        // Note that you must enable the `persistence` feature for this to work.
        if let Some(storage) = cc.storage {
            eframe::get_value(storage, eframe::APP_KEY).unwrap_or_default()
        } else {
            Default::default()
        }
    }

    fn get_ticker_stock_data(&mut self, ctx: &egui::Context) {
        let ticker = self.ticker.trim().to_uppercase();
        let preset = self.history_period;
        let ctx = ctx.clone();
        let (tx, rx) = mpsc::channel();

        self.stock_channel = Some(rx);
        self.is_loading_stock_info = true;
        self.error = None;

        spawn_async_task(async move {
            let _ = tx.send(get_stock_data(&ticker, preset).await);
            ctx.request_repaint(); // wake the UI when the reply arrives
        });
    }

    fn get_news_sentiment(&mut self, ctx: &egui::Context) {
        let Some(news) = self.news.clone() else {
            self.error = Some("Get news before asking for sentiment".to_owned());
            return;
        };

        let ticker = self.ticker.trim().to_uppercase();
        let model = self.model.trim().to_owned();
        let ctx = ctx.clone();
        let (tx, rx) = mpsc::channel();

        self.sentiment_channel = Some(rx);
        self.is_loading_sentiment_info = true;
        self.error = None;

        spawn_async_task(async move {
            let result = analyze_sentiment_with_ollama(&ticker, &news.articles, &model).await;
            let _ = tx.send(result);
            ctx.request_repaint();
        });
    }

    fn get_ticker_news(&mut self, ctx: &egui::Context) {
        let ticker = self.ticker.trim().to_uppercase();
        let api_key = self.api_key.clone();
        let ctx = ctx.clone();
        let (tx, rx) = mpsc::channel();

        self.news_channel = Some(rx);
        self.is_loading_news = true;
        self.error = None;

        spawn_async_task(async move {
            let _ = tx.send(get_news_for_ticker(&ticker, &api_key).await);
            ctx.request_repaint();
        });
    }
}

impl eframe::App for TemplateApp {
    /// Called by the framework to save state before shutdown.
    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        eframe::set_value(storage, eframe::APP_KEY, self);
    }

    /// Called each time the UI needs repainting, which may be many times per second.
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        // Put your widgets into a `SidePanel`, `TopBottomPanel`, `CentralPanel`, `Window` or `Area`.
        // For inspiration and more examples, go to https://emilk.github.io/egui

        egui::Panel::top("top_panel").show(ui, |ui| {
            // The top panel is often a good place for a menu bar:

            egui::MenuBar::new().ui(ui, |ui| {
                // NOTE: no File->Quit on web pages!
                let is_web = cfg!(target_arch = "wasm32");
                if !is_web {
                    ui.menu_button("File", |ui| {
                        if ui.button("Quit").clicked() {
                            ui.send_viewport_cmd(egui::ViewportCommand::Close);
                        }
                    });
                    ui.add_space(16.0);
                }

                egui::widgets::global_theme_preference_buttons(ui);
            });
        });

        if let Some(rx) = &self.news_channel {
            if let Ok(result) = rx.try_recv() {
                self.is_loading_news = false;

                match result {
                    Ok(news) => {
                        self.news = Some(news);
                    }
                    Err(error) => {
                        log::error!("Error fetching news: {error}");
                        self.error = Some(error);
                    }
                }

                self.news_channel = None;
            }
        }

        if let Some(rx) = &self.stock_channel {
            if let Ok(result) = rx.try_recv() {
                self.is_loading_stock_info = false;

                match result {
                    Ok(stock) => {
                        self.stock = Some(stock.clone());
                        let mut main_chart = Chart::new(stock.clone().to_chart_data());
                        main_chart.set_chart_type(self.chart_preset.chart_type());
                        self.chart = Some(main_chart);

                        // Build the sidebar chart once, when the data arrives.
                        if !self.history.iter().any(|s| s.ticker == stock.ticker) {
                            let mut h = History_Card::new();
                            let mut c = Chart::new(stock.clone().to_chart_data());

                            let mut options = ChartOptions::default();

                            options.time_scale.time_visible = false; // verify field name (e.g., visible / border_visible)
                            options.time_scale.border_visible = false;
                            options.handle_scroll.enabled = false;
                            options.handle_scale.enabled = false;
                            options.keyboard.enabled = false;
                            options.kinetic_scroll.enabled = false;
                            options.crosshair.mode = CrosshairMode::Magnet;
                            options.crosshair.label_visible = false;
                            options.tooltip.enabled = false;

                            c.set_chart_options(options);

                            c.set_chart_type(ChartType::Line);

                            h.ticker = stock.ticker.clone();
                            h.chart = Some(c);
                            h.price = stock.clone();

                            self.history.push(h);
                        }
                    }
                    Err(error) => {
                        log::error!("Error fetching stock: {error}");
                        self.error = Some(error);
                    }
                }

                self.stock_channel = None;
            }
        }

        if let Some(rx) = &self.sentiment_channel {
            if let Ok(result) = rx.try_recv() {
                self.is_loading_sentiment_info = false;

                match result {
                    Ok(sentiment) => {
                        self.sentiment = Some(sentiment.clone());
                    }
                    Err(error) => {
                        log::error!("Error fetching sentiment: {error}");
                        self.error = Some(error);
                    }
                }

                self.sentiment_channel = None;
            }
        }

        egui::panel::Panel::left("side_bar").show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label("News API Key: ");
                ui.text_edit_singleline(&mut self.api_key);
            });

            ui.horizontal(|ui| {
                ui.label("Ticker: ");
                ui.text_edit_singleline(&mut self.ticker);
            });

            ui.horizontal(|ui| {
                ui.label("Model: ");
                ui.text_edit_singleline(&mut self.model);
            });

            if ui.button("get news").clicked() {
                self.get_ticker_news(ui.ctx());
            }

            if ui.button("get data").clicked() {
                self.get_ticker_stock_data(ui.ctx());
            }

            if ui.button("get news sentiment").clicked() {
                self.get_news_sentiment(ui.ctx());
            }

            // Shown here so loading and errors are visible before any data exists.
            if self.is_loading_stock_info
                || self.is_loading_news
                || self.is_loading_sentiment_info
            {
                ui.spinner();
            }
            if let Some(error) = &self.error {
                ui.colored_label(ui.visuals().error_fg_color, error);
            }

            let mut clicked_ticker = None;

            for card in &mut self.history {
                ui.push_id(card.ticker.clone(), |ui| {
                    history_card::history_card(ui, card, |new_ticker| {
                        clicked_ticker = Some(new_ticker);
                    });
                });
            }

            if let Some(new_ticker) = clicked_ticker {
                self.ticker = new_ticker;
                self.get_ticker_stock_data(ui.ctx());
            }
        });

        egui::CentralPanel::default().show(ui, |ui| {
            egui::ScrollArea::vertical()
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    if let Some(stock) = &self.stock {
                        if self.is_loading_stock_info {
                            ui.spinner();
                            ui.label("Fetching stock data...");
                        } else {
                            ui.horizontal(|ui| {
                                ui.heading(
                                    egui::RichText::new(stock.ticker.clone())
                                        .size(24.0)
                                        .strong(),
                                );

                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        ui.label(
                                            egui::RichText::new(format!("${:.2}", stock.price))
                                                .size(18.0)
                                                .strong(),
                                        );
                                    },
                                );
                            });
                        }
                    }

                    ui.horizontal(|ui| {
                        let options = [
                            HistoryPreset::OneDay5Min,
                            HistoryPreset::FiveDays15Min,
                            HistoryPreset::OneMonthDaily,
                            HistoryPreset::ThreeMonthsDaily,
                            HistoryPreset::SixMonthsDaily,
                            HistoryPreset::OneYearDaily,
                            HistoryPreset::FiveYearsWeekly,
                            HistoryPreset::MaxDaily,
                        ];

                        for option in options {
                            if ui.button(option.label()).clicked() {
                                self.history_period = option;
                                self.get_ticker_stock_data(ui.ctx());
                            }
                        }
                    });

                    if let Some(chart) = &mut self.chart {
                        ui.allocate_ui_with_layout(
                            egui::vec2(ui.available_width(), 400.0),
                            egui::Layout::top_down(egui::Align::Min),
                            |ui| {
                                chart.show(ui);
                            },
                        );

                        let mut chart_type_changed = false;

                        egui::ComboBox::from_label("Chart Type")
                            .selected_text(self.chart_preset.label())
                            .show_ui(ui, |ui| {
                                for preset in ChartPreset::all() {
                                    let response = ui.selectable_value(
                                        &mut self.chart_preset,
                                        *preset,
                                        preset.label(),
                                    );

                                    if response.changed() {
                                        chart_type_changed = true;
                                    }
                                }
                            });

                        if chart_type_changed {
                            chart.set_chart_type(self.chart_preset.chart_type());
                        }
                    }

                    if let Some(sentiment) = &self.sentiment {
                        ui.heading("Sentiment");

                        sentiment_gauge(ui, &sentiment.overall_sentiment.clone());

                        if self.is_loading_sentiment_info {
                            ui.spinner();
                            ui.label("Fetching sentiment...");
                        } else {
                            ui.heading(sentiment.overall_sentiment.clone());
                            ui.label(sentiment.summary.clone());
                        }
                    }

                    if let Some(news) = &self.news {
                        ui.heading("Latest News");

                        if self.is_loading_news {
                            ui.spinner();
                            ui.label("Fetching news...");
                        } else {
                            ui.label(format!("Found {} Article(s)", news.articles.len()));

                            ui.add_space(8.0);

                            for article in news.articles.clone() {
                                article_card(ui, article)
                            }
                        }
                    }

                    ui.separator();

                    ui.with_layout(egui::Layout::bottom_up(egui::Align::LEFT), |ui| {
                        powered_by_egui_and_eframe(ui);
                        egui::warn_if_debug_build(ui);
                    });
                });
        });
    }
}

fn powered_by_egui_and_eframe(ui: &mut egui::Ui) {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        ui.label("Powered by ");
        ui.hyperlink_to("egui", "https://github.com/emilk/egui");
        ui.label(" and ");
        ui.hyperlink_to(
            "eframe",
            "https://github.com/emilk/egui/tree/master/crates/eframe",
        );
        ui.label(".");
    });
}
