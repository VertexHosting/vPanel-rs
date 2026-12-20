mod common;

use std::path::PathBuf;
use vpanel::Upload;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let panel = common::panel()?;
    let path = PathBuf::from(std::env::args_os().nth(1).ok_or("Pass a .vbp file path")?);
    let filename = path
        .file_name()
        .and_then(|s| s.to_str())
        .ok_or("Invalid filename")?;
    if !filename.to_ascii_lowercase().ends_with(".vbp") {
        return Err("Expected a .vbp archive".into());
    }
    let metadata = tokio::fs::metadata(&path).await?;
    if !metadata.is_file() || metadata.len() > 10_000_000 {
        return Err("Choose a regular file up to 10 MB".into());
    }

    // This sends the archive to the panel for inspection without installing or storing it.
    let file = Upload::new(filename, tokio::fs::read(&path).await?);
    let preview = panel.blueprints().inspect(file).await?.data;
    println!("{}  v{}", preview.blueprint.name, preview.blueprint.version);
    for (key, variable) in preview.variables {
        println!("Variable  {key}  ({})", variable.kind);
    }
    for menu in preview.menus {
        println!(
            "Menu  {}  ({}, {} items)",
            menu.name, menu.scope, menu.items
        );
    }
    Ok(())
}
