mod common;

fn mib(bytes: Option<u64>) -> String {
    // A missing reading is different from zero usage.
    match bytes {
        Some(bytes) => format!("{} MiB", bytes / 1024 / 1024),
        None => "unavailable".into(),
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let panel = common::panel()?;
    let id = std::env::var("INSTANCE_ID")?;
    let instances = panel.instances();

    // The panel stores the display name. Live status and metrics come from vNode.
    let info = instances.get(&id).await?.data;
    println!("{} ({})", info.name, info.id);
    if info.suspended {
        println!("Suspended");
    }
    if info.maintenance {
        println!("The node is under maintenance");
        return Ok(());
    }

    let status = instances.status(&id).await?.data;
    println!("Status  {}", status.status);
    let stats = instances.stats(&id).await?.data.instance;
    if let Some(cpu) = stats.cpu_percent {
        println!("CPU     {cpu:.1}%");
    }
    println!(
        "Memory  {} / {}",
        mib(stats.memory_used_bytes),
        mib(stats.memory_limit_bytes)
    );
    println!(
        "Disk    {} / {}",
        mib(stats.disk_used_bytes),
        mib(stats.disk_limit_bytes)
    );
    Ok(())
}
