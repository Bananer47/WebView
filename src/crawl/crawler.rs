use reqwest::Client;
use scraper::{Html, Selector};
use url::Url;

pub struct CrawledPage {
    pub title: String,
    pub url: String,
    pub links: Vec<String>,
}

pub async fn crawl(url: &str) -> Result<CrawledPage, String> {
    let url = Url::parse(url)
        .map_err(|_| "The selected URL is invalid.".to_string())?;

    if !matches!(url.scheme(), "http" | "https") {
        return Err("Only HTTP and HTTPS pages can be crawled.".to_string());
    }

    let client = Client::builder()
        .user_agent("WebView/0.1")
        .timeout(std::time::Duration::from_secs(20))
        .build()
        .map_err(|error| format!("Could not create HTTP client: {error}"))?;

    let response = client
        .get(url)
        .send()
        .await
        .map_err(|error| format!("Could not fetch page: {error}"))?
        .error_for_status()
        .map_err(|error| format!("Page returned an HTTP error: {error}"))?;

    let page_url = response.url().clone();
    let html = response
        .text()
        .await
        .map_err(|error| format!("Could not read page: {error}"))?;

    let document = Html::parse_document(&html);

    let title_selector = Selector::parse("title").expect("valid title selector");
    let title = document
        .select(&title_selector)
        .next()
        .map(|node| node.text().collect::<String>().trim().to_string())
        .filter(|title| !title.is_empty())
        .unwrap_or_else(|| page_url.host_str().unwrap_or("Untitled page").to_string());

    let link_selector = Selector::parse("a[href]").expect("valid link selector");
    let mut links = Vec::new();

    for node in document.select(&link_selector) {
        let Some(href) = node.value().attr("href") else {
            continue;
        };

        let Ok(link) = page_url.join(href) else {
            continue;
        };

        if matches!(link.scheme(), "http" | "https") {
            let link = link.to_string();

            if !links.contains(&link) {
                links.push(link);

                if links.len() >= 100 {
                    break;
                }
            }
        }
    }

    Ok(CrawledPage {
        title,
        url: page_url.to_string(),
        links,
    })
}