use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Deserialize)]
pub struct ApiKey {
    pub id: String,
    pub creator: Option<String>,
    pub name: String,
    pub prefix: String,
    pub permissions: String,
    pub instance_permissions: String,
    pub created_at: String,
    pub last_used_at: Option<String>,
    pub expires_at: String,
}

#[derive(Clone, Serialize)]
pub struct CreateKey {
    pub name: String,
    pub current_password: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expires_in_days: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub permissions: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub instance_permissions: Option<String>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Keys {
    pub keys: Vec<ApiKey>,
    pub catalog: Vec<crate::access::Permission>,
}

#[derive(Clone, Deserialize)]
pub struct Issued {
    pub key: ApiKey,
    pub token: String,
}
