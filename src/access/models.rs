use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Clone, Debug, Deserialize)]
pub struct Permission {
    pub bit: u16,
    pub instance_scoped: bool,
    pub value: String,
    pub name: String,
    pub description: String,
    pub default: bool,
    pub available: bool,
}

#[derive(Clone, Debug, Deserialize, Copy, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    Owner,
    Everyone,
    Custom,
}

#[derive(Clone, Debug, Deserialize)]
pub struct AuditRecord {
    pub id: String,
    pub actor_id: Option<String>,
    pub target_user_id: Option<String>,
    pub role_id: Option<String>,
    pub action: String,
    pub metadata: Value,
    pub created_at: String,
}

#[derive(Clone, Debug, Deserialize)]
pub struct AuditPage {
    pub events: Vec<AuditRecord>,
    pub next_cursor: Option<String>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Role {
    pub id: String,
    pub name: String,
    pub description: Option<String>,
    pub color_hex: Option<String>,
    pub kind: Kind,
    pub position: i32,
    pub permissions: String,
    pub instance_permissions: String,
    pub created_by: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Clone, Debug, Default, Serialize)]
pub struct CreateRole {
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub color_hex: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub permissions: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub instance_permissions: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub position: Option<i32>,
}

#[derive(Clone, Debug, Default, Serialize)]
pub struct UpdateRole {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Omit with None, clear with Some(None), or set with Some(Some(value)).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<Option<String>>,
    /// Omit with None, clear with Some(None), or set with Some(Some(value)).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub color_hex: Option<Option<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub permissions: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub instance_permissions: Option<String>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct GrantOutput {
    pub id: String,
    pub kind: Kind,
    pub position: i32,
    pub permissions: String,
    pub instance_permissions: String,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Permissions {
    pub user_id: Option<String>,
    pub panel_api_key_id: Option<String>,
    pub granted_permissions: String,
    pub effective_permissions: String,
    pub granted_instance_permissions: String,
    pub effective_instance_permissions: String,
    pub highest_position: Option<i32>,
    pub is_owner: bool,
    pub roles: Vec<GrantOutput>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct MemberOutput {
    pub user_id: String,
    pub username: String,
    pub name: String,
    pub assigned_by: Option<String>,
    pub assigned_at: String,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Members {
    pub members: Vec<MemberOutput>,
    pub next_cursor: Option<String>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Guide {
    pub topic: String,
    pub slug: String,
    pub keywords: String,
    pub markdown: String,
}
