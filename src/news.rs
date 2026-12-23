use chrono::{Duration, Utc};
use serde::{Deserialize, Serialize};
use crate::{net, yahoo_finance::get_comapny_from_ticker};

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

pub async fn get_news_for_ticker(
    ticker: &str,
    api_key: &str,
) -> Result<News, String> {
    // Resolve ticker to company name
    let company_name = get_comapny_from_ticker(ticker).await;

    let today = Utc::now().date_naive();
    let fifteen_days_ago = today - Duration::days(15);

    // Store date strings so their references remain valid
    let from = fifteen_days_ago.to_string();
    let to = today.to_string();

    let client = net::client()?;

    let response = client
        .get(format!("{}/v2/everything", net::news_base()))
        .query(&[
            ("q", company_name.trim()),
            ("domains", TRUSTED_DOMAINS),
            ("from", from.as_str()),
            ("to", to.as_str()),
            ("apiKey", api_key.trim()),
            ("language", "en"),
        ])
        .send()
        .await
        .map_err(|e| e.to_string())?;

    // Return NewsAPI's actual error response
    if !response.status().is_success() {
        let status = response.status();
        let body = response.text().await.unwrap_or_default();

        return Err(format!(
            "NewsAPI Error ({status}): {body}"
        ));
    }

    response
        .json::<News>()
        .await
        .map_err(|e| e.to_string())
}
