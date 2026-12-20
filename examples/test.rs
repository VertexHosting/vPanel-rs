use std::env;
use vpanel::{VPanel, Version};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Public endpoint. No key is sent.
    let url = env::var("API_URL").unwrap_or_else(|_| "https://vpanel-api.vertexapp.net".into());
    let panel = VPanel::public(&url, Version::V1);
    panel.health().await?;
    panel.ready().await?;
    let config = panel.config().current().await?;
    println!("{:#?}", config.data);
    let directory = panel.locations().directory().await?;
    println!(
        "Public locations on this page: {}",
        directory.data.locations.len()
    );
    Ok(())
}
