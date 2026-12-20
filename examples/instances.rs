mod common;

use vpanel::instances::Filter;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let panel = common::panel()?;
    let instances = panel.instances();
    let mut filter = Filter::default();

    loop {
        let page = instances.list_with(&filter).await?.data;
        for instance in page.instances {
            println!("{}  {}", instance.id, instance.name);
        }
        let Some(cursor) = page.next_cursor else {
            break;
        };
        filter.before = Some(cursor);
    }
    Ok(())
}
