
use egui::{Color32, Pos2, Stroke, Vec2};

pub fn sentiment_gauge(ui: &mut egui::Ui, sentiment: &str) {
    let (rect, _) = ui.allocate_exact_size(
        Vec2::new(220.0, 65.0),
        egui::Sense::hover(),
    );

    let painter = ui.painter();

    let color = match sentiment {
        "Bullish" => Color32::from_rgb(40, 200, 100),
        "Bearish" => Color32::from_rgb(230, 65, 65),
        _ => Color32::from_rgb(240, 190, 40),
    };

    let left = rect.left() + 15.0;
    let right = rect.right() - 15.0;
    let center_y = rect.top() + 30.0;

    // Horizontal track
    let start = Pos2::new(left, center_y);
    let end = Pos2::new(right, center_y);

    painter.line_segment(
        [start, end],
        Stroke::new(7.0, Color32::from_gray(65)),
    );

    // Needle position based on sentiment
    let needle_x = match sentiment {
        "Bullish" => right,
        "Bearish" => left,
        _ => (left + right) / 2.0,
    };

    let needle_top = Pos2::new(needle_x, center_y - 13.0);
    let needle_bottom = Pos2::new(needle_x, center_y + 13.0);

    // Needle
    painter.line_segment(
        [needle_top, needle_bottom],
        Stroke::new(3.0, color),
    );

    painter.circle_filled(
        Pos2::new(needle_x, center_y),
        5.0,
        color,
    );

    // Sentiment label
    let label = match sentiment {
        "Bullish" => "BULLISH",
        "Bearish" => "BEARISH",
        _ => "NEUTRAL",
    };

    painter.text(
        Pos2::new(rect.center().x, rect.bottom() - 5.0),
        egui::Align2::CENTER_BOTTOM,
        label,
        egui::FontId::proportional(13.0),
        color,
    );
}
