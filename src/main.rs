mod discover;
mod ui;

#[tokio::main]
async fn main() -> std::io::Result<()> {
    ui::app::run().await
}
