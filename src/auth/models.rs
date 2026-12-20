use serde::{Deserialize, Serialize};

#[derive(Clone, Serialize)]
pub struct Login {
    pub email: String,
    pub password: String,
}

#[derive(Clone, Deserialize)]
pub struct SessionToken {
    pub token: String,
    pub token_type: String,
    pub session_id: String,
    pub expires_at: String,
}

#[derive(Clone, Serialize)]
pub struct Registration {
    pub username: String,
    pub name: String,
    pub email: String,
    pub password: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub accepted_tos_version: Option<String>,
}

#[derive(Clone, Serialize)]
pub struct ResetInput {
    pub token: String,
    pub password: String,
}
