use serde::Deserialize;
use std::collections::BTreeMap;

#[derive(Clone, Debug, Deserialize)]
pub struct Summary {
    pub id: String,
    pub identifier: String,
    pub version: String,
    pub name: String,
    pub filename: String,
    pub size_bytes: i32,
    pub sha256: String,
    pub created_at: String,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Directory {
    pub blueprints: Vec<Summary>,
    pub next_cursor: Option<String>,
}

#[derive(Clone, Deserialize)]
pub struct Document {
    pub filename: String,
    pub sha256: Option<String>,
    pub manifest: String,
    pub files: BTreeMap<String, String>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Preview {
    pub sha256: Option<String>,
    pub blueprint: Metadata,
    pub environment: Option<Environment>,
    pub requirements: Option<Requirements>,
    pub network: Option<Network>,
    pub variables: BTreeMap<String, Variable>,
    pub menus: Vec<Menu>,
    pub application: Option<String>,
    pub installer: Option<String>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Variable {
    pub name: String,
    pub description: Option<String>,
    #[serde(rename = "type")]
    pub kind: String,
    pub editable: bool,
    pub default: Option<String>,
    pub min: Option<String>,
    pub max: Option<String>,
    pub choices: Vec<String>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Menu {
    pub name: String,
    pub scope: String,
    pub items: usize,
    pub has_scripts: bool,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Metadata {
    pub format: u32,
    pub identifier: String,
    pub name: String,
    pub version: String,
    pub description: Option<String>,
    pub author: Option<String>,
    pub icon: Option<String>,
    pub readme: Option<String>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Environment {
    pub image: String,
    pub architecture: Option<String>,
    pub instance_type: Option<String>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Requirements {
    pub memory_mib: Option<u32>,
    pub storage_mib: Option<u64>,
    pub vcpus: Option<u16>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Network {
    pub ports: Vec<Port>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Port {
    pub name: String,
    pub port: u16,
    pub protocol: Protocol,
}

#[derive(Clone, Debug, Deserialize, Copy, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Protocol {
    Tcp,
    Udp,
}
