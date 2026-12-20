mod common;

use vpanel::instances::Filter;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let panel = common::panel()?;
    // Use a personal key here. A panel-owned key has no favorites.
    let mut filter = Filter {
        favorites: true,
        ..Filter::default()
    };
    loop {
        let page = panel.my_instances().list_with(&filter).await?.data;
        if filter.before.is_none() && page.instances.is_empty() {
            println!("No favorite instances");
        }
        for instance in page.instances {
            let workspace = instance.workspace_name.as_deref().unwrap_or("Personal");
            println!("{}  {}  ({workspace})", instance.id, instance.name);
        }
        let Some(cursor) = page.next_cursor else {
            break;
        };
        filter.before = Some(cursor);
    }
    Ok(())
}
