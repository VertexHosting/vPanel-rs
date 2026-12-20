use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Deserialize)]
pub struct Workspace {
    pub id: String,
    pub name: String,
    pub owner: String,
    pub owner_name: String,
    pub created_at: String,
    pub is_owner: bool,
    pub permissions: String,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Details {
    pub workspace: Workspace,
    pub grantable: String,
    pub members: Vec<Member>,
    pub overrides: Vec<Override>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Member {
    pub id: String,
    pub user_id: String,
    pub username: String,
    pub name: String,
    pub permissions: String,
    pub accepted_at: Option<String>,
    pub expires_at: String,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Invitation {
    pub id: String,
    pub workspace_id: String,
    pub name: String,
    pub owner: String,
    pub owner_name: String,
    pub inviter: String,
    pub inviter_name: String,
    pub permissions: String,
    pub expires_at: String,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Override {
    pub user_id: String,
    pub instance_id: String,
    pub allowed: String,
    pub denied: String,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Destination {
    pub id: String,
    pub name: String,
    pub owner: String,
    pub owner_name: String,
}

#[derive(Clone, Debug, Serialize)]
pub struct Invite {
    pub identifier: String,
    pub permissions: String,
}

#[derive(Clone, Debug, Serialize)]
pub struct InstancePermissions {
    pub allowed: String,
    pub denied: String,
}
