mod common;

use vpanel::Search;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let panel = common::panel()?;
    let mut search = Search {
        q: std::env::args().nth(1),
        limit: Some(20),
        ..Search::default()
    };

    loop {
        let page = panel.blueprints().list_with(&search).await?.data;
        if search.before.is_none() && page.blueprints.is_empty() {
            println!("No matching blueprints");
        }
        for package in page.blueprints {
            println!(
                "{}  {}  v{}  ({})",
                package.id, package.name, package.version, package.identifier
            );
        }
        let Some(cursor) = page.next_cursor else {
            break;
        };
        search.before = Some(cursor);
    }
    Ok(())
}
