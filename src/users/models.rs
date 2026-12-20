use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Deserialize)]
pub struct Account {
    pub id: String,
    pub username: String,
    pub name: String,
    pub email: String,
    pub email_verified_at: Option<String>,
    pub acc_disabled_at: Option<String>,
    pub needs_setup: bool,
    pub created_at: String,
}

#[derive(Clone, Debug, Deserialize)]
pub struct DirectoryUser {
    pub id: String,
    pub username: String,
    pub name: String,
    pub email: String,
    pub acc_disabled_at: Option<String>,
    pub assigned: Option<bool>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Details {
    #[serde(flatten)]
    pub account: Account,
    pub can_manage: bool,
    pub can_manage_roles: bool,
}

#[derive(Clone, Serialize)]
pub struct Create {
    pub name: String,
    pub username: String,
    pub email: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub password: Option<String>,
}

#[derive(Clone, Debug, Default, Serialize)]
pub struct Update {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub username: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct MailResult {
    pub id: String,
    pub email_queued: Option<bool>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Page<T> {
    pub users: Vec<T>,
    pub next_cursor: Option<String>,
}

#[derive(Clone, Debug, Default, Serialize)]
pub struct Lookup {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub q: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub role_id: Option<String>,
}
