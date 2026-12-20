mod common;

use vpanel::vnodes::Filter;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let panel = common::panel()?;
    let mut filter = Filter {
        location_id: std::env::var("LOCATION_ID").ok(),
        ..Filter::default()
    };

    loop {
        let page = panel.vnodes().list_with(&filter).await?.data;
        for node in page.vnodes {
            // A score can be absent when there is no sample or the key lacks report access.
            let placement = match node.placement_score {
                _ if node.maintenance_mode => "maintenance".into(),
                _ if !node.accepts_deployments || !node.location_accepts_deployments => {
                    "paused".into()
                }
                Some(score) => format!("{score}/100"),
                None => "unavailable".into(),
            };
            println!(
                "{}  {}  location {}  placement {placement}",
                node.id, node.label, node.location_id
            );
        }
        let Some(cursor) = page.next_cursor else {
            break;
        };
        filter.before = Some(cursor);
    }
    Ok(())
}
