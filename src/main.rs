mod discover;
mod ui;
pub mod crawl;

#[tokio::main]
async fn main() -> std::io::Result<()> {
    ui::app::run().await
}
