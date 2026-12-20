mod common;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let panel = common::panel()?;
    let instance = std::env::var("INSTANCE_ID")?;
    let application = std::env::var("APPLICATION_ID").ok();
    let menus = panel.instances().menus(&instance);

    // Only read menu definitions. Reading live values can execute guest scripts.
    for menu in menus.list(application.as_deref()).await?.data {
        println!("{}", menu.name);
        for item in menus.get(&menu.id).await?.data.items {
            println!(
                "  {:?}  {}",
                item.item_type,
                item.name.as_deref().unwrap_or_default()
            );
        }
    }
    Ok(())
}
