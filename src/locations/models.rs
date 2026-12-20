use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, Serialize)]
pub struct CreateLocation {
    pub label: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub color_hex: Option<String>,
    pub slug: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub country_code: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub city: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub region: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub latitude: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub longitude: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timezone: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub provider: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub datacenter: Option<String>,
    pub is_public: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub accepts_deployments: Option<bool>,
    pub position: i32,
}

#[derive(Clone, Debug, Default, Serialize)]
pub struct UpdateLocation {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    /// Omit with None, clear with Some(None), or set with Some(Some(value)).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<Option<String>>,
    /// Omit with None, clear with Some(None), or set with Some(Some(value)).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub color_hex: Option<Option<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub slug: Option<String>,
    /// Omit with None, clear with Some(None), or set with Some(Some(value)).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub country_code: Option<Option<String>>,
    /// Omit with None, clear with Some(None), or set with Some(Some(value)).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub city: Option<Option<String>>,
    /// Omit with None, clear with Some(None), or set with Some(Some(value)).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub region: Option<Option<String>>,
    /// Omit with None, clear with Some(None), or set with Some(Some(value)).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub latitude: Option<Option<f64>>,
    /// Omit with None, clear with Some(None), or set with Some(Some(value)).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub longitude: Option<Option<f64>>,
    /// Omit with None, clear with Some(None), or set with Some(Some(value)).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timezone: Option<Option<String>>,
    /// Omit with None, clear with Some(None), or set with Some(Some(value)).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub provider: Option<Option<String>>,
    /// Omit with None, clear with Some(None), or set with Some(Some(value)).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub datacenter: Option<Option<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_public: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub accepts_deployments: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub position: Option<i32>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Location {
    pub id: String,
    pub label: String,
    pub description: Option<String>,
    pub color_hex: Option<String>,
    pub slug: String,
    pub country_code: Option<String>,
    pub city: Option<String>,
    pub region: Option<String>,
    pub latitude: Option<f64>,
    pub longitude: Option<f64>,
    pub timezone: Option<String>,
    pub provider: Option<String>,
    pub datacenter: Option<String>,
    pub is_public: bool,
    pub accepts_deployments: bool,
    pub position: i32,
    pub has_eligible_nodes: Option<bool>,
    pub created_by: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Clone, Debug, Deserialize)]
pub struct PublicLocation {
    pub id: String,
    pub label: String,
    pub slug: String,
    pub country_code: Option<String>,
    pub city: Option<String>,
    pub region: Option<String>,
    pub latitude: Option<f64>,
    pub longitude: Option<f64>,
    pub timezone: Option<String>,
    pub position: i32,
    pub accepts_deployments: bool,
    pub has_eligible_nodes: bool,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Page {
    pub locations: Vec<Location>,
    pub next_cursor: Option<String>,
}

#[derive(Clone, Debug, Default, Serialize)]
pub struct DirectoryQuery {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub country_code: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub city: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub before: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Directory {
    pub locations: Vec<PublicLocation>,
    pub next_cursor: Option<String>,
}
