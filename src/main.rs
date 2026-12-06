mod discover;
mod ui;
pub mod crawl;
pub mod scrape;

#[tokio::main]
async fn main() -> std::io::Result<()> {
    ui::app::run().await
}
