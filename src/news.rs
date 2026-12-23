use jiff::{ToSpan, ZonedDateTime};
use serde::{Deserialize, Serialize};
use tokio::runtime::Runtime;
use yfinance_rs::{Profile, Ticker, YfClient};

use crate::yahoo_finance::get_comapny_from_ticker;

#[derive(Default, Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct News {
    pub status: String,
    pub total_results: i64,
    pub articles: Vec<Article>,
}

#[derive(Default, Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Article {
    pub source: Source,
    pub author: Option<String>,
    pub title: String,
    pub description: Option<String>, // Must be Option<String> (can be null)
    pub url: String,
    pub url_to_image: Option<String>,
    pub published_at: String,
    pub content: Option<String>, // Must be Option<String> (can be null)
}

#[derive(Default, Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Source {
    pub id: Option<String>,
    pub name: String,
}

const TRUSTED_DOMAINS: &str = concat!(
    // Major financial news & wire services
    "reuters.com,",
    "bloomberg.com,",
    "cnbc.com,",
    "ft.com,",
    "wsj.com,",
    "marketwatch.com,",
    "barrons.com,",
    "finance.yahoo.com,",
    "apnews.com,",
    "afx.reuters.com,",
    "investopedia.com,",
    "qz.com,",
    "axios.com,",
    "semafor.com,",
    // Business, research & financial publications
    "forbes.com,",
    "fortune.com,",
    "businessinsider.com,",
    "economist.com,",
    "businesswire.com,",
    "prnewswire.com,",
    "globenewswire.com,",
    "accesswire.com,",
    "seekingalpha.com,",
    "investing.com,",
    "benzinga.com,",
    "thestreet.com,",
    "fool.com,",
    "morningstar.com,",
    "zacks.com,",
    "gurufocus.com,",
    "tipranks.com,",
    "kiplinger.com,",
    "bankrate.com,",
    "nerdwallet.com,",
    "crainsnewyork.com,",
    "institutionalinvestor.com,",
    // Major news organizations
    "bbc.com,",
    "bbc.co.uk,",
    "theguardian.com,",
    "nytimes.com,",
    "washingtonpost.com,",
    "npr.org,",
    "cnn.com,",
    "abcnews.go.com,",
    "cbsnews.com,",
    "nbcnews.com,",
    "politico.com,",
    "latimes.com,",
    "usatoday.com,",
    // Canadian financial & general news
    "theglobeandmail.com,",
    "bnnbloomberg.ca,",
    "financialpost.com,",
    "thestar.com,",
    "cbc.ca,",
    "globalnews.ca,",
    "ctvnews.ca,",
    "cp24.com,",
    // International markets & business
    "nikkei.com,",
    "scmp.com,",
    "dw.com,",
    "aljazeera.com,",
    // Technology, semiconductors & company news
    "techcrunch.com,",
    "theverge.com,",
    "arstechnica.com,",
    "siliconangle.com,",
    "zdnet.com,",
    "wired.com,",
    "engadget.com,",
    "venturebeat.com,",
    "tomshardware.com,",
    "anandtech.com,",
    "semiengineering.com,",
    "protocol.com"
);

pub fn get_news_for_ticker(ticker: &str, api_key: &str) -> Result<News, String> {
    let company_name = get_comapny_from_ticker(ticker);

    let today = ZonedDateTime::now().date();
    let fivetenn_days_ago = today - 15.days();

    // NewsAPI requires a User-Agent header, which reqwest::blocking::get omits
    let client = reqwest::blocking::Client::builder()
        .user_agent("stocks-egui-app/0.1")
        .build()
        .map_err(|e| e.to_string())?;

    let resp = client
        .get("https://newsapi.org/v2/everything")
        .query(&[
            ("q", company_name.trim()),
            ("domains", TRUSTED_DOMAINS),
            ("from", &fivetenn_days_ago.to_string()),
            ("to", &today.to_string()),
            ("apiKey", api_key.trim()),
            ("language", "en"),
        ])
        .send()
        .map_err(|e| e.to_string())?;

    // Print the exact JSON error from NewsAPI if the status isn't 200 OK
    if !resp.status().is_success() {
        let status = resp.status();
        let body = resp.text().unwrap_or_default();
        return Err(format!("NewsAPI Error ({status}): {body}"));
    }

    resp.json::<News>().map_err(|e| e.to_string())
}
