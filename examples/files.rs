mod common;

use vpanel::instances::FileLocation;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let panel = common::panel()?;
    let id = std::env::var("INSTANCE_ID")?;
    // With an application ID, "/" means its working directory.
    let location = FileLocation {
        path: std::env::args().nth(1).unwrap_or_else(|| "/".into()),
        application_id: std::env::var("APPLICATION_ID").ok(),
        ..FileLocation::default()
    };

    let files = panel.instances().files(&id, &location).await?.data;
    println!("{} entries in {}", files.entries.len(), location.path);
    for entry in files.entries {
        println!(
            "{:10} {:>12} bytes  {}",
            entry.kind, entry.size_bytes, entry.name
        );
    }
    Ok(())
}
