use crate::{ApiResult, response::json};
use reqwest::Method;

mod models;
pub use models::*;

pub struct Access<'a> {
    client: &'a crate::VPanel,
}

impl crate::VPanel {
    pub fn access(&self) -> Access<'_> {
        Access { client: self }
    }
}

impl Access<'_> {
    /// `GET /v1/permissions`
    pub async fn permissions(&self) -> ApiResult<Vec<Permission>> {
        json(self.client.request(Method::GET, "permissions", &[])?).await
    }

    /// `GET /v1/access/audit-log`
    pub async fn audit_log(&self, query: &crate::Pagination) -> ApiResult<AuditPage> {
        json(
            self.client
                .request(Method::GET, "access", &["audit-log"])?
                .query(query),
        )
        .await
    }

    /// `GET /v1/help`
    pub async fn help(&self) -> ApiResult<Vec<Guide>> {
        json(self.client.request(Method::GET, "help", &[])?).await
    }

    /// `GET /v1/roles`
    pub async fn roles(&self) -> ApiResult<Vec<Role>> {
        json(self.client.request(Method::GET, "roles", &[])?).await
    }

    /// `GET /v1/roles/{id}`
    pub async fn role(&self, id: &str) -> ApiResult<Role> {
        json(self.client.request(Method::GET, "roles", &[id])?).await
    }

    /// `POST /v1/roles`
    pub async fn create_role(&self, input: &CreateRole) -> ApiResult<Role> {
        json(self.client.request(Method::POST, "roles", &[])?.json(input)).await
    }

    /// `PATCH /v1/roles/{id}`
    pub async fn update_role(&self, id: &str, input: &UpdateRole) -> ApiResult<Role> {
        json(
            self.client
                .request(Method::PATCH, "roles", &[id])?
                .json(input),
        )
        .await
    }

    /// `DELETE /v1/roles/{id}`
    pub async fn delete_role(&self, id: &str) -> ApiResult<String> {
        json(self.client.request(Method::DELETE, "roles", &[id])?).await
    }

    /// `PATCH /v1/roles/{id}/position`
    pub async fn move_role(&self, id: &str, position: i32) -> ApiResult<Role> {
        json(
            self.client
                .request(Method::PATCH, "roles", &[id, "position"])?
                .json(&serde_json::json!({"position": position})),
        )
        .await
    }

    /// `GET /v1/roles/{id}/members`
    pub async fn members(&self, id: &str, query: &crate::Search) -> ApiResult<Members> {
        json(
            self.client
                .request(Method::GET, "roles", &[id, "members"])?
                .query(query),
        )
        .await
    }
}
