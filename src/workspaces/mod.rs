use crate::{ApiResult, response::json};
use reqwest::Method;

mod models;
pub use models::*;

pub struct Workspaces<'a> {
    client: &'a crate::VPanel,
}

impl crate::VPanel {
    pub fn workspaces(&self) -> Workspaces<'_> {
        Workspaces { client: self }
    }
}

impl Workspaces<'_> {
    /// `GET /v1/workspaces`
    pub async fn list(&self) -> ApiResult<Vec<Workspace>> {
        json(self.client.request(Method::GET, "workspaces", &[])?).await
    }

    /// `POST /v1/workspaces`
    pub async fn create(&self, name: &str) -> ApiResult<Workspace> {
        json(
            self.client
                .request(Method::POST, "workspaces", &[])?
                .json(&serde_json::json!({"name": name})),
        )
        .await
    }

    /// `GET /v1/workspaces/{id}`
    pub async fn get(&self, id: &str) -> ApiResult<Details> {
        json(self.client.request(Method::GET, "workspaces", &[id])?).await
    }

    /// `PATCH /v1/workspaces/{id}`
    pub async fn rename(&self, id: &str, name: &str) -> ApiResult<String> {
        json(
            self.client
                .request(Method::PATCH, "workspaces", &[id])?
                .json(&serde_json::json!({"name": name})),
        )
        .await
    }

    /// `DELETE /v1/workspaces/{id}`
    pub async fn delete(&self, id: &str) -> ApiResult<String> {
        json(self.client.request(Method::DELETE, "workspaces", &[id])?).await
    }

    /// `POST /v1/workspaces/{id}/invitations`
    pub async fn invite(&self, id: &str, input: &Invite) -> ApiResult<String> {
        json(
            self.client
                .request(Method::POST, "workspaces", &[id, "invitations"])?
                .json(input),
        )
        .await
    }

    /// `DELETE /v1/workspaces/{id}/invitations/{user}`
    pub async fn cancel_invitation(&self, id: &str, user: &str) -> ApiResult<String> {
        json(
            self.client
                .request(Method::DELETE, "workspaces", &[id, "invitations", user])?,
        )
        .await
    }

    /// `PUT /v1/workspaces/{id}/members/{user}`
    pub async fn update_member(
        &self,
        id: &str,
        user: &str,
        permissions: &str,
    ) -> ApiResult<String> {
        json(
            self.client
                .request(Method::PUT, "workspaces", &[id, "members", user])?
                .json(&serde_json::json!({"permissions": permissions})),
        )
        .await
    }

    /// `DELETE /v1/workspaces/{id}/members/{user}`
    pub async fn remove_member(&self, id: &str, user: &str) -> ApiResult<String> {
        json(
            self.client
                .request(Method::DELETE, "workspaces", &[id, "members", user])?,
        )
        .await
    }

    /// `PUT /v1/workspaces/{id}/members/{user}/instances/{instance}`
    pub async fn override_instance(
        &self,
        id: &str,
        user: &str,
        instance: &str,
        input: &InstancePermissions,
    ) -> ApiResult<String> {
        json(
            self.client
                .request(
                    Method::PUT,
                    "workspaces",
                    &[id, "members", user, "instances", instance],
                )?
                .json(input),
        )
        .await
    }

    /// `GET /v1/me/workspace-invitations`
    pub async fn invitations(&self) -> ApiResult<Vec<Invitation>> {
        json(
            self.client
                .request(Method::GET, "me", &["workspace-invitations"])?,
        )
        .await
    }

    /// `POST /v1/me/workspace-invitations/{id}`
    pub async fn accept(&self, id: &str) -> ApiResult<String> {
        json(
            self.client
                .request(Method::POST, "me", &["workspace-invitations", id])?,
        )
        .await
    }

    /// `DELETE /v1/me/workspace-invitations/{id}`
    pub async fn decline(&self, id: &str) -> ApiResult<String> {
        json(
            self.client
                .request(Method::DELETE, "me", &["workspace-invitations", id])?,
        )
        .await
    }

    /// `GET /v1/workspaces/lookup`
    pub async fn lookup(&self, q: &str) -> ApiResult<Vec<Destination>> {
        json(
            self.client
                .request(Method::GET, "workspaces", &["lookup"])?
                .query(&[("q", q)]),
        )
        .await
    }
}
