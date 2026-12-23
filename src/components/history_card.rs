use egui::{CursorIcon, Sense};
use egui_charts::Chart;

use crate::yahoo_finance::Stock_Info;

// No Debug/Clone: the card owns live chart widget state.
pub struct History_Card {
    pub ticker: String,
    pub price: Stock_Info,
    pub chart: Option<Chart>,
}

impl History_Card {
    pub fn new() -> Self {
        Self {
            ticker: String::new(),
            price: Stock_Info::new(),
            chart: None,
        }
    }
}

pub fn history_card(ui: &mut egui::Ui, history: &mut History_Card, on_click: impl FnOnce(String)) {
    let width = ui.available_width();

    let response = ui.allocate_ui_with_layout(
        egui::vec2(width, 80.0),
        egui::Layout::top_down(egui::Align::Min),
        |ui| {
            ui.set_min_width(width);
            ui.set_max_width(width);

            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.heading(&history.ticker);
                    ui.label(history.price.price.to_string());
                });

                // Reuse the same chart every frame instead of creating a new one.
                // Fill the rest of the row, placing items from the right edge
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Min), |ui| {
                    if let Some(chart) = &mut history.chart {
                        let chart_width = ui.available_width().min(200.0);

                        ui.allocate_ui_with_layout(
                            egui::vec2(chart_width, 100.0),
                            egui::Layout::top_down(egui::Align::Min),
                            |ui| {
                                chart.show(ui);
                            },
                        );
                    }
                });
            });
        },
    );

    let response = response.response.interact(Sense::click());

    if response.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }

    if response.clicked() {
        on_click(history.ticker.clone());
    }
}
