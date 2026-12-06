
use std::collections::HashSet;

use reqwest::Client;
use scraper::{Html, Selector};
use url::Url;

use base64::{
    engine::general_purpose::URL_SAFE_NO_PAD,
    Engine,
};

use super::error::SearchError;
use super::provider::SearchProvider;
use super::results::SearchResult;

pub struct Bing {
    client: Client,
}

impl Bing {
    pub fn new() -> Self {
        let client = Client::builder()
            .user_agent(
                "Mozilla/5.0 (Windows NT 10.0; Win64; x64) \
                 AppleWebKit/537.36 (KHTML, like Gecko) \
                 Chrome/131.0.0.0 Safari/537.36",
            )
            .build()
            .expect("Failed to create HTTP client");

        Self { client }
    }

    pub async fn fetch(
        &self,
        query: &str,
    ) -> Result<String, reqwest::Error> {
        let response = self
            .client
            .get("https://www.bing.com/search")
            .query(&[
                ("q", query),
                ("count", "10"),
            ])
            .send()
            .await?;

        response.error_for_status()?.text().await
    }


    fn extract_destination(href: &str) -> Option<String> {
        let parsed = Url::parse(href).ok()?;

        let destination = if matches!(
        parsed.host_str(),
        Some("www.bing.com" | "bing.com")
    ) {
            let encoded = parsed
                .query_pairs()
                .find(|(key, _)| key == "u")
                .map(|(_, value)| value.into_owned());

            if let Some(encoded) = encoded {
                let encoded = encoded.strip_prefix("a1")?;

                let decoded = URL_SAFE_NO_PAD
                    .decode(encoded)
                    .ok()?;

                String::from_utf8(decoded).ok()?
            } else {
                parsed
                    .query_pairs()
                    .find(|(key, _)| key == "url")
                    .map(|(_, value)| value.into_owned())?
            }
        } else {
            parsed.to_string()
        };

        let destination_url = Url::parse(&destination).ok()?;

        match destination_url.scheme() {
            "http" | "https" => Some(destination_url.to_string()),
            _ => None,
        }
    }


    pub fn parse(&self, html: &str, limit: usize) -> Vec<SearchResult> {
        let document = Html::parse_document(html);

        let result_selector =
            Selector::parse("li.b_algo").unwrap();

        let title_selector =
            Selector::parse("h2 a").unwrap();

        let description_selector =
            Selector::parse("p").unwrap();

        let mut results = Vec::new();
        let mut seen_urls = HashSet::new();

        for result in document.select(&result_selector) {
            let title_element = match result.select(&title_selector).next() {
                Some(element) => element,
                None => continue,
            };

            let title = title_element
                .text()
                .collect::<String>()
                .trim()
                .to_string();

            let href = match title_element.value().attr("href") {
                Some(href) => href,
                None => continue,
            };

            let url = match Self::extract_destination(href) {
                Some(url) => url,
                None => continue,
            };

            let description = result
                .select(&description_selector)
                .next()
                .map(|element| {
                    element.text().collect::<String>().trim().to_string()
                })
                .unwrap_or_default();

            if !title.is_empty() && seen_urls.insert(url.clone()) {
                results.push(SearchResult {
                    title,
                    url,
                    description,
                    score: 0.0,
                });

                if results.len() >= limit {
                    break;
                }
            }
        }

        results
    }
}

impl SearchProvider for Bing {
    async fn search(
        &self,
        query: &str,
    ) -> Result<Vec<SearchResult>, SearchError> {
        let html = self
            .fetch(query)
            .await
            .map_err(|_| SearchError::RequestFailed)?;

        Ok(self.parse(&html, 10))
    }
}
