use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

use crate::config::Appearance;
#[derive(Clone, Debug, Deserialize)]
pub struct Summary {
    pub id: String,
    pub name: String,
    pub author: String,
    pub version: String,
    pub appearance: Appearance,
    pub thumbnail: bool,
    pub size_bytes: i32,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Document {
    pub filename: String,
    pub manifest: Manifest,
    pub css: String,
    pub files: BTreeMap<String, String>,
    pub sha256: Option<String>,
    pub in_use: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Manifest {
    pub name: String,
    pub author: String,
    pub version: String,
    pub format_version: u32,
    pub extends: String,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
#[serde(untagged)]
pub enum Part {
    Text(String),
    File { asset: String },
}
