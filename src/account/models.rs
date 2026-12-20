use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Deserialize)]
pub struct Profile {
    pub id: String,
    pub username: String,
    pub name: String,
    pub email: String,
    pub email_verified_at: Option<String>,
    pub accepted_tos_version: Option<String>,
    pub accepted_tos_at: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Clone, Debug, Default, Serialize)]
pub struct Update {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub username: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Session {
    pub id: String,
    pub current: bool,
    pub created_from_ip: Option<String>,
    pub created_from_user_agent: Option<String>,
    pub last_used_at: String,
    pub created_at: String,
    pub expires_at: String,
}
