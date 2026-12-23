use egui_charts::model::ChartType;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ChartPreset {
    #[default]
    Candles,
    Bars,
    Line,
    LineWithMarkers,
    StepLine,
    Area,
    Baseline,
}

impl ChartPreset {
    pub fn chart_type(self) -> ChartType {
        match self {
            Self::Candles => ChartType::Candles,
            Self::Bars => ChartType::Bars,
            Self::Line => ChartType::Line,
            Self::LineWithMarkers => ChartType::LineWithMarkers,
            Self::StepLine => ChartType::StepLine,
            Self::Area => ChartType::Area,
            Self::Baseline => ChartType::Baseline,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Candles => "Candlestick",
            Self::Bars => "OHLC Bars",
            Self::Line => "Line",
            Self::LineWithMarkers => "Line with Markers",
            Self::StepLine => "Step Line",
            Self::Area => "Area",
            Self::Baseline => "Baseline",
        }
    }

    pub fn all() -> &'static [Self] {
        &[
            Self::Candles,
            Self::Bars,
            Self::Line,
            Self::LineWithMarkers,
            Self::StepLine,
            Self::Area,
            Self::Baseline,
        ]
    }
}