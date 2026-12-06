use std::collections::{HashSet, VecDeque};

use reqwest::{Client, header::CONTENT_TYPE};
use scraper::{Html, Selector};
use url::Url;

const MAX_DEPTH: usize = 2;
const MAX_LINKS: usize = 2500;
const MAX_PAGES: usize = 75;

pub struct CrawledLink {
    pub url: String,
    pub found_on: String,
}

pub struct CrawledPage {
    pub title: String,
    pub url: String,
    pub links: Vec<CrawledLink>,
}

pub async fn crawl(url: &str) -> Result<CrawledPage, String> {
    let start_url = Url::parse(url)
        .map_err(|_| "The selected URL is invalid.".to_string())?;

    if !matches!(start_url.scheme(), "http" | "https") {
        return Err("Only HTTP and HTTPS pages can be crawled.".to_string());
    }

    if is_css_url(&start_url) {
        return Err("CSS files are skipped by the crawler.".to_string());
    }

    let client = Client::builder()
        .user_agent("WebView/0.1")
        .timeout(std::time::Duration::from_secs(20))
        .build()
        .map_err(|error| format!("Could not create HTTP client: {error}"))?;

    let title_selector =
        Selector::parse("title").expect("valid title selector");
    let link_selector =
        Selector::parse("a[href]").expect("valid link selector");

    let mut queue = VecDeque::from([(start_url.clone(), 0usize)]);
    let mut visited_pages = HashSet::new();
    let mut seen_links = HashSet::new();
    let mut links = Vec::new();
    let mut pages_fetched = 0;

    seen_links.insert(start_url.to_string());

    let mut root_title = None;
    let mut root_url = start_url.to_string();

    while let Some((page_url, depth)) = queue.pop_front() {
        if pages_fetched >= MAX_PAGES || links.len() >= MAX_LINKS {
            break;
        }

        if is_css_url(&page_url)
            || !visited_pages.insert(page_url.to_string())
        {
            continue;
        }

        pages_fetched += 1;

        let (final_url, html) = match fetch_page(&client, &page_url).await {
            Ok(page) => page,
            Err(error) if depth == 0 => return Err(error),
            Err(_) => continue,
        };

        visited_pages.insert(final_url.to_string());

        if depth == 0 {
            root_url = final_url.to_string();

            let document = Html::parse_document(&html);
            root_title = document
                .select(&title_selector)
                .next()
                .map(|node| {
                    node.text()
                        .collect::<String>()
                        .split_whitespace()
                        .collect::<Vec<_>>()
                        .join(" ")
                })
                .filter(|title| !title.is_empty());
        }

        let document = Html::parse_document(&html);

        for node in document.select(&link_selector) {
            let Some(href) = node.value().attr("href") else {
                continue;
            };

            let Ok(link) = final_url.join(href) else {
                continue;
            };

            if !matches!(link.scheme(), "http" | "https") || is_css_url(&link) {
                continue;
            }

            let link_string = link.to_string();

            if seen_links.insert(link_string.clone()) {
                links.push(CrawledLink {
                    url: link_string,
                    found_on: final_url.to_string(),
                });

                if depth < MAX_DEPTH && links.len() < MAX_LINKS {
                    queue.push_back((link, depth + 1));
                }

                if links.len() >= MAX_LINKS {
                    break;
                }
            }
        }
    }

    let title = root_title.unwrap_or_else(|| {
        Url::parse(&root_url)
            .ok()
            .and_then(|url| url.host_str().map(str::to_string))
            .unwrap_or_else(|| "Untitled page".to_string())
    });

    Ok(CrawledPage {
        title,
        url: root_url,
        links,
    })
}

fn is_css_url(url: &Url) -> bool {
    url.path().to_ascii_lowercase().ends_with(".css")
}

fn is_html_content_type(content_type: &str) -> bool {
    let media_type = content_type
        .split(';')
        .next()
        .unwrap_or("")
        .trim()
        .to_ascii_lowercase();

    media_type.is_empty()
        || matches!(
            media_type.as_str(),
            "text/html" | "application/xhtml+xml"
        )
}

async fn fetch_page(client: &Client, url: &Url) -> Result<(Url, String), String> {
    let response = client
        .get(url.clone())
        .send()
        .await
        .map_err(|error| format!("Could not fetch page: {error}"))?
        .error_for_status()
        .map_err(|error| format!("Page returned an HTTP error: {error}"))?;

    let content_type = response
        .headers()
        .get(CONTENT_TYPE)
        .and_then(|value| value.to_str().ok())
        .unwrap_or("");

    if !is_html_content_type(content_type) {
        return Err(format!("Skipped non-HTML page: {}", content_type));
    }

    let final_url = response.url().clone();
    let html = response
        .text()
        .await
        .map_err(|error| format!("Could not read page: {error}"))?;

    Ok((final_url, html))
}