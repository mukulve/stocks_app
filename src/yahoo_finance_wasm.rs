use chrono::{DateTime, TimeZone, Utc};
use egui_charts::model::{Bar, BarData};
use serde::Deserialize;

// Replace this with your proxy's base URL.
// The proxy should forward /v8/finance/chart/... and /v1/finance/search...
const YAHOO_BASE_URL: &str = "https://weathered-block-ddf4.mukul262012.workers.dev";

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum HistoryPreset {
    OneDay5Min,
    FiveDays15Min,
    OneMonthDaily,
    ThreeMonthsDaily,
    SixMonthsDaily,
    OneYearDaily,
    FiveYearsWeekly,
    MaxDaily,
}

impl HistoryPreset {
    pub fn settings(self) -> (&'static str, &'static str) {
        match self {
            Self::OneDay5Min => ("1d", "5m"),
            Self::FiveDays15Min => ("5d", "15m"),
            Self::OneMonthDaily => ("1mo", "1d"),
            Self::ThreeMonthsDaily => ("3mo", "1d"),
            Self::SixMonthsDaily => ("6mo", "1d"),
            Self::OneYearDaily => ("1y", "1d"),
            Self::FiveYearsWeekly => ("5y", "1wk"),
            Self::MaxDaily => ("max", "1d"),
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::OneDay5Min => "1 Day",
            Self::FiveDays15Min => "5 Days",
            Self::OneMonthDaily => "1 Month",
            Self::ThreeMonthsDaily => "3 Months",
            Self::SixMonthsDaily => "6 Months",
            Self::OneYearDaily => "1 Year",
            Self::FiveYearsWeekly => "5 Years",
            Self::MaxDaily => "Maximum",
        }
    }
}

#[derive(Debug, Clone)]
pub struct Stock_Info {
    pub price: f64,
    pub historical: Vec<Stock_Historical>,
    pub ticker: String,
}

#[derive(Debug, Clone)]
pub struct Stock_Historical {
    pub time: DateTime<Utc>,
    pub open: f64,
    pub high: f64,
    pub low: f64,
    pub close: f64,
    pub volume: f64,
}

impl Stock_Info {
    pub fn new() -> Self {
        Self {
            ticker: String::new(),
            price: 0.0,
            historical: Vec::new(),
        }
    }

    pub fn to_chart_data(&self) -> BarData {
        let mut data = BarData::new();

        for hist in &self.historical {
            let bar = Bar::new(
                hist.time,
                hist.open,
                hist.high,
                hist.low,
                hist.close,
                hist.volume,
            );

            data.push(bar);
        }

        data
    }
}

// --------------------------------------------------
// Yahoo Finance API response structures
// --------------------------------------------------

#[derive(Debug, Deserialize)]
struct YahooChartResponse {
    chart: YahooChart,
}

#[derive(Debug, Deserialize)]
struct YahooChart {
    result: Option<Vec<YahooChartResult>>,
    error: Option<YahooError>,
}

#[derive(Debug, Deserialize)]
struct YahooError {
    code: Option<String>,
    description: Option<String>,
}

#[derive(Debug, Deserialize)]
struct YahooChartResult {
    timestamp: Option<Vec<i64>>,
    meta: YahooMeta,
    indicators: YahooIndicators,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct YahooMeta {
    regular_market_price: Option<f64>,
}

#[derive(Debug, Deserialize)]
struct YahooIndicators {
    quote: Vec<YahooQuote>,
}

#[derive(Debug, Deserialize)]
struct YahooQuote {
    open: Option<Vec<Option<f64>>>,
    high: Option<Vec<Option<f64>>>,
    low: Option<Vec<Option<f64>>>,
    close: Option<Vec<Option<f64>>>,
    volume: Option<Vec<Option<f64>>>,
}

// Search response structures

#[derive(Debug, Deserialize)]
struct YahooSearchResponse {
    quotes: Option<Vec<YahooSearchQuote>>,
}

#[derive(Debug, Deserialize)]
struct YahooSearchQuote {
    #[serde(rename = "shortname")]
    short_name: Option<String>,

    longname: Option<String>,
}

// --------------------------------------------------
// Company name
// --------------------------------------------------

pub async fn get_comapny_from_ticker(ticker: &str) -> String {
    let client = reqwest::Client::new();

    let url = format!(
        "{}/v1/finance/search?q={}",
        YAHOO_BASE_URL,
        ticker
    );

    let response = match client.get(url).send().await {
        Ok(response) => response,
        Err(_) => return ticker.to_string(),
    };

    let search = match response.json::<YahooSearchResponse>().await {
        Ok(search) => search,
        Err(_) => return ticker.to_string(),
    };

    search
        .quotes
        .and_then(|quotes| quotes.into_iter().next())
        .and_then(|quote| {
            quote.longname.or(quote.short_name)
        })
        .unwrap_or_else(|| ticker.to_string())
}

// --------------------------------------------------
// Stock quote and historical data
// --------------------------------------------------

pub async fn get_stock_data(
    symbol: &str,
    preset: HistoryPreset,
) -> Result<Stock_Info, String> {
    let client = reqwest::Client::new();

    let (range, interval) = preset.settings();

    let url = format!(
        "{}/v8/finance/chart/{}?range={}&interval={}",
        YAHOO_BASE_URL,
        symbol,
        range,
        interval
    );

    let response = client
        .get(url)
        .send()
        .await
        .map_err(|e| format!("Request failed: {}", e))?;

    let response = response
        .error_for_status()
        .map_err(|e| format!("Yahoo HTTP error: {}", e))?;

    let json: YahooChartResponse = response
        .json()
        .await
        .map_err(|e| format!("Failed to parse Yahoo response: {}", e))?;

    // Check for Yahoo API errors.
    if let Some(error) = json.chart.error {
        return Err(format!(
            "{}: {}",
            error.code.unwrap_or_default(),
            error.description.unwrap_or_default()
        ));
    }

    let result = json
        .chart
        .result
        .and_then(|mut results| results.pop())
        .ok_or_else(|| "No stock data returned".to_string())?;

    let timestamps = result
        .timestamp
        .ok_or_else(|| "No historical timestamps returned".to_string())?;

    let quote = result
        .indicators
        .quote
        .into_iter()
        .next()
        .ok_or_else(|| "No quote data returned".to_string())?;

    let opens = quote.open.unwrap_or_default();
    let highs = quote.high.unwrap_or_default();
    let lows = quote.low.unwrap_or_default();
    let closes = quote.close.unwrap_or_default();
    let volumes = quote.volume.unwrap_or_default();

    let mut historical = Vec::new();

    for (index, timestamp) in timestamps.iter().enumerate() {
        // Yahoo can return null values for incomplete intervals.
        let (Some(open), Some(high), Some(low), Some(close)) = (
            opens.get(index).copied().flatten(),
            highs.get(index).copied().flatten(),
            lows.get(index).copied().flatten(),
            closes.get(index).copied().flatten(),
        ) else {
            continue;
        };

        let time = Utc
            .timestamp_opt(*timestamp, 0)
            .single()
            .ok_or_else(|| "Invalid timestamp returned by Yahoo".to_string())?;

        let volume = volumes
            .get(index)
            .copied()
            .flatten()
            .unwrap_or(0.0);

        historical.push(Stock_Historical {
            time,
            open,
            high,
            low,
            close,
            volume,
        });
    }

    let latest_price = result
        .meta
        .regular_market_price
        .or_else(|| historical.last().map(|hist| hist.close))
        .unwrap_or(0.0);

    Ok(Stock_Info {
        ticker: symbol.to_string(),
        price: latest_price,
        historical,
    })
}