mod common;

use vpanel::instances::{Create, NetworkInput};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let panel = common::panel()?;
    let location_id = std::env::var("LOCATION_ID")?;

    // Let the panel pick a node in this location for a small container.
    let request = Create {
        location_id: Some(location_id),
        vnode_id: None,
        expected_vnode_id: None,
        name: "sdk-preview".into(),
        description: None,
        kind: "container".into(),
        image: "debian/12".into(),
        architecture: None,
        start: false,
        cpu: 1u32.try_into()?,
        memory_mib: 512u32.try_into()?,
        disk_mib: 4096u32.try_into()?,
        networking: NetworkInput::automatic(),
        provisioning: None,
    };

    // Preview only. This does not create the container or reserve the node.
    let proposal = panel.instances().preview_placement(&request).await?.data;
    println!(
        "{} ({})  score {}/100",
        proposal.label, proposal.vnode_id, proposal.score
    );
    Ok(())
}
