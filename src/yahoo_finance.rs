use chrono::{DateTime, Utc};
use serde::Deserialize;
use tokio::runtime::Runtime;
use yfinance_rs::{Decimal, Interval, NonNegativeDecimal, Profile, Range, Ticker, YfClient};
use egui_charts::model::{Bar, BarData};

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
    pub fn settings(self) -> (Range, Interval) {
        match self {
            Self::OneDay5Min => (Range::D1, Interval::I5m),
            Self::FiveDays15Min => (Range::D5, Interval::I15m),
            Self::OneMonthDaily => (Range::M1, Interval::D1),
            Self::ThreeMonthsDaily => (Range::M3, Interval::D1),
            Self::SixMonthsDaily => (Range::M6, Interval::D1),
            Self::OneYearDaily => (Range::Y1, Interval::D1),
            Self::FiveYearsWeekly => (Range::Y5, Interval::W1),
            Self::MaxDaily => (Range::Max, Interval::D1),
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

#[derive(Debug, Deserialize, Clone)]
pub struct Stock_Info {
    pub price: Decimal,
    pub historical: Vec<Stock_Historical>,
    pub ticker: String
}

#[derive(Debug, Deserialize, Clone)]
pub struct Stock_Historical {
    time: DateTime<Utc>,
    open: Decimal,
    high: Decimal,
    low: Decimal,
    close: Decimal,
    volume: NonNegativeDecimal,
}

// pub struct Stock_Dividends {
//     price: Decimal,
//     date: NonZeroI32
// }

impl Stock_Info {
    pub fn new() -> Self {
        Self {
            ticker: "".to_string(),
            price: Decimal::ZERO,
            historical: Vec::new(),
        }
    }

    pub fn to_chart_data(&self) -> BarData {
        let mut data = BarData::new();

        for hist in &self.historical {
            let close = hist.close.to_string().parse::<f64>().unwrap_or(0.0);
            let high= hist.high.to_string().parse::<f64>().unwrap_or(0.0);
            let low= hist.low.to_string().parse::<f64>().unwrap_or(0.0);
            let open= hist.open.to_string().parse::<f64>().unwrap_or(0.0);
            let volume = hist.volume.to_string().parse::<f64>().unwrap_or(0.0);

            let bar = Bar::new(
                hist.time,
                open, // Open
                high, // High
                low, // Low
                close, // Close
                volume,   // Volume
            );

            data.push(bar);
        }

        data
    }
}


pub fn get_comapny_from_ticker(ticker: &str) -> String {
    let client = YfClient::default();
    let ticker_yfinance = Ticker::new(&client, ticker);

    let rt = Runtime::new().unwrap();

    let x = rt.block_on(async {
        let info = ticker_yfinance.info().await;
        info
    });

    let mut company_name = ticker.to_string();

    match x {
        Ok(i) => {
            company_name = match i.profile {
                Some(Profile::Company(profile)) => profile.name,
                Some(Profile::Fund(profile)) => profile.name,
                None => ticker.to_string(),
                Some(_) => ticker.to_string(),
            };
        }
        Err(_) => {
            ticker.to_string();
        }
    }

    company_name
} 

pub fn get_stock_data(symbol: &str, preset: HistoryPreset,)  -> Result<Stock_Info, String> {
    let rt = Runtime::new().unwrap();

    let x = rt.block_on(async {
        let mut info = Stock_Info::new();
        let mut historical = Vec::new();

        let client = YfClient::default();
        let ticker = Ticker::new(&client, symbol);

        // Latest quote
        let quote = match  ticker.quote().await {
            Ok(e) => e,
            Err(_) => {
                return Err("Failed To Get Quote")
            }
        };

        let mut latest_price = Decimal::ZERO;

        if let Some(price) = quote.price.as_ref() {
            latest_price = *price.as_decimal();
        }

        let (range, interval) = preset.settings();

        // Historical data
        let history = ticker
            .history(Some(range), Some(interval), false)
            .await
            .unwrap();

        for hist in history {
            historical.push(Stock_Historical {
                time:hist.ts,
                open: *hist.ohlc.open.as_decimal(),
                high: *hist.ohlc.high.as_decimal(),
                close: *hist.ohlc.close.as_decimal(),
                low: *hist.ohlc.low.as_decimal(),
                volume: hist
                    .volume
                    .map(|volume| *volume.as_non_negative_decimal())
                    .unwrap_or_else(|| NonNegativeDecimal::new(Decimal::ZERO).unwrap()),
            });
        }

        info.historical = historical;
        info.price = latest_price;
        info.ticker = symbol.to_string();

        // if let Some(last_bar) = history.last() {
        //     println!(
        //         "Last closing price: {} on {}",
        //         last_bar.ohlc.close, last_bar.ts
        //     );
        // }

        // // Recommendations
        // let recs = ticker.recommendations().await.unwrap();

        // if let Some(latest_rec) = recs.first() {
        //     println!("Latest recommendation: {}", latest_rec.period);
        // }

        // Dividends
        // let actions = ticker.actions(Some(Range::Max)).await.unwrap();

        // let dividends = actions
        //     .iter()
        //     .filter(|action| matches!(action, Action::Dividend { .. }))
        //     .collect::<Vec<_>>();

        // println!("Dividends: {dividends:?}");

        // // Earnings trend
        // let trends = ticker.earnings_trend(None).await.unwrap();

        // if let Some(latest) = trends.first() {
        //     if let Some(avg) = latest.earnings_estimate.avg.as_ref() {
        //         println!("Latest earnings estimate: {avg}");
        //     }
        // }

        Ok(info)
    });

    if x.is_err() {
        return Err(x.err().unwrap().to_string());
    } else {
        Ok(x.unwrap())
    }
}
