use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

#[derive(Clone, Debug, Deserialize)]
pub struct Menu {
    pub id: String,
    pub instance_id: String,
    pub application_id: Option<String>,
    pub name: String,
    pub description: Option<String>,
    pub position: i32,
    pub created_by: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Clone, Debug, Deserialize)]
pub struct MenuDetails {
    #[serde(flatten)]
    pub menu: Menu,
    pub items: Vec<Item>,
}

#[derive(Clone, Debug, Serialize)]
pub struct Execute {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value: Option<Value>,
    pub confirmed: bool,
    pub updated_at: String,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Reading {
    pub id: String,
    pub value: Option<Value>,
    pub error: Option<String>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Application {
    pub id: String,
    pub name: String,
}

#[derive(Clone, Debug, Serialize)]
pub struct Targets {
    pub instance: bool,
    pub application: bool,
}

#[derive(Clone, Debug, Serialize)]
pub struct Replacement {
    pub revision: String,
    pub confirmed: bool,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Preview {
    pub revision: String,
    pub existing: i64,
    pub has_scripts: bool,
}

#[derive(Clone, Debug, Serialize)]
pub struct MenuInput {
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
}

#[derive(Clone, Debug, Serialize)]
pub struct ItemInput {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(rename = "type")]
    pub item_type: MenuItemType,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub script: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timeout_seconds: Option<i32>,
    pub options: Map<String, Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub accent_color: Option<String>,
    pub confirm: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub confirmation_msg: Option<String>,
    pub destructive: bool,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Item {
    pub id: String,
    pub menu_id: String,
    pub name: Option<String>,
    pub description: Option<String>,
    pub position: i32,
    #[serde(rename = "type")]
    pub item_type: MenuItemType,
    pub timeout_seconds: i32,
    pub options: Value,
    pub accent_color: Option<String>,
    pub confirm: bool,
    pub confirmation_msg: Option<String>,
    pub destructive: bool,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, Copy, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum MenuItemType {
    InputInt,
    InputStr,
    Select,
    Bool,
    Slider,
    Button,
    Label,
    #[serde(rename = "readonly")]
    ReadOnly,
    Progress,
    Badge,
    #[serde(rename = "separator")]
    Separator,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Imported {
    pub application_id: Option<String>,
}
