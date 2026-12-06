use reqwest::{Client, header::CONTENT_TYPE};
use scraper::{Html, Selector};
use tokio::task::JoinSet;
use url::Url;

const MAX_TEXT_CHARS: usize = 12_000;
const MAX_CONCURRENT_SCRAPES: usize = 8;

pub struct ScrapedPage {
    pub number: usize,
    pub found_on: Option<String>,
    pub url: String,
    pub title: String,
    pub description: Option<String>,
    pub headings: Vec<String>,
    pub text: String,
}

pub struct ScrapeReport {
    pub total: usize,
    pub failed: usize,
    pub pages: Vec<ScrapedPage>,
}

pub async fn scrape_pages(
    targets: Vec<(String, Option<String>)>,
) -> Result<ScrapeReport, String> {
    let client = Client::builder()
        .user_agent("WebView/0.1")
        .timeout(std::time::Duration::from_secs(20))
        .build()
        .map_err(|error| format!("Could not create HTTP client: {error}"))?;

    let total = targets.len();
    let mut targets = targets.into_iter().enumerate();
    let mut tasks = JoinSet::new();

    for _ in 0..MAX_CONCURRENT_SCRAPES {
        if let Some((index, (url, found_on))) = targets.next() {
            tasks.spawn(scrape_one(
                client.clone(),
                index + 1,
                url,
                found_on,
            ));
        }
    }

    let mut pages = Vec::new();
    let mut failed = 0;

    while let Some(result) = tasks.join_next().await {
        match result {
            Ok(Ok(page)) => pages.push(page),
            Ok(Err(_)) | Err(_) => failed += 1,
        }

        if let Some((index, (url, found_on))) = targets.next() {
            tasks.spawn(scrape_one(
                client.clone(),
                index + 1,
                url,
                found_on,
            ));
        }
    }

    pages.sort_by_key(|page| page.number);

    Ok(ScrapeReport {
        total,
        failed,
        pages,
    })
}

async fn scrape_one(
    client: Client,
    number: usize,
    url: String,
    found_on: Option<String>,
) -> Result<ScrapedPage, String> {
    let url = Url::parse(&url)
        .map_err(|_| "The page URL is invalid.".to_string())?;

    if !matches!(url.scheme(), "http" | "https") {
        return Err("Only HTTP and HTTPS pages can be scraped.".to_string());
    }

    if is_css_url(&url) {
        return Err("CSS files are skipped by the scraper.".to_string());
    }

    let response = client
        .get(url)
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
        return Err(format!("Skipped non-HTML page: {content_type}"));
    }

    let final_url = response.url().clone();
    let html = response
        .text()
        .await
        .map_err(|error| format!("Could not read page: {error}"))?;

    let document = Html::parse_document(&html);

    let title_selector = Selector::parse("title").expect("valid selector");
    let title = document
        .select(&title_selector)
        .next()
        .map(|node| clean_text(node.text().collect::<String>()))
        .filter(|title| !title.is_empty())
        .unwrap_or_else(|| {
            final_url
                .host_str()
                .unwrap_or("Untitled page")
                .to_string()
        });

    let description = read_meta_content(
        &document,
        r#"meta[name="description"]"#,
    )
        .or_else(|| {
            read_meta_content(
                &document,
                r#"meta[property="og:description"]"#,
            )
        });

    let heading_selector =
        Selector::parse("h1, h2, h3, h4, h5, h6").expect("valid selector");

    let headings = document
        .select(&heading_selector)
        .map(|node| clean_text(node.text().collect::<String>()))
        .filter(|heading| !heading.is_empty())
        .collect();

    let content_selector =
        Selector::parse("article, main, body").expect("valid selector");

    let content = document
        .select(&content_selector)
        .next()
        .map(|node| node.text().collect::<String>())
        .unwrap_or_default();

    let text: String = clean_text(content)
        .chars()
        .take(MAX_TEXT_CHARS)
        .collect();

    Ok(ScrapedPage {
        number,
        found_on,
        url: final_url.to_string(),
        title,
        description,
        headings,
        text,
    })
}

fn read_meta_content(document: &Html, selector_text: &str) -> Option<String> {
    let selector = Selector::parse(selector_text).ok()?;

    document
        .select(&selector)
        .next()
        .and_then(|node| node.value().attr("content"))
        .map(|content| clean_text(content.to_string()))
        .filter(|value| !value.is_empty())
}

fn clean_text(text: String) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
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