use crate::{ApiResult, response::json};
use reqwest::Method;

mod models;
pub use models::*;

pub struct Users<'a> {
    client: &'a crate::VPanel,
}

impl crate::VPanel {
    pub fn users(&self) -> Users<'_> {
        Users { client: self }
    }
}

impl Users<'_> {
    /// `GET /v1/users`
    pub async fn list(&self) -> ApiResult<Page<Account>> {
        json(self.client.request(Method::GET, "users", &[])?).await
    }

    /// `GET /v1/users`
    pub async fn list_with(&self, query: &crate::Search) -> ApiResult<Page<Account>> {
        json(self.client.request(Method::GET, "users", &[])?.query(query)).await
    }

    /// `GET /v1/users/lookup`
    pub async fn lookup(&self, query: &Lookup) -> ApiResult<Page<DirectoryUser>> {
        json(
            self.client
                .request(Method::GET, "users", &["lookup"])?
                .query(query),
        )
        .await
    }

    /// `GET /v1/users/{id}`
    pub async fn get(&self, id: &str) -> ApiResult<Details> {
        json(self.client.request(Method::GET, "users", &[id])?).await
    }

    /// `POST /v1/users`
    pub async fn create(&self, input: &Create) -> ApiResult<MailResult> {
        json(self.client.request(Method::POST, "users", &[])?.json(input)).await
    }

    /// `PATCH /v1/users/{id}`
    pub async fn update(&self, id: &str, input: &Update) -> ApiResult<MailResult> {
        json(
            self.client
                .request(Method::PATCH, "users", &[id])?
                .json(input),
        )
        .await
    }

    /// `POST /v1/users/{id}/send-link`
    pub async fn send_link(&self, id: &str) -> ApiResult<MailResult> {
        json(
            self.client
                .request(Method::POST, "users", &[id, "send-link"])?,
        )
        .await
    }

    /// `POST /v1/users/{id}/enable`
    pub async fn enable(&self, id: &str) -> ApiResult<()> {
        json(
            self.client
                .request(Method::POST, "users", &[id, "enable"])?,
        )
        .await
    }

    /// `POST /v1/users/{id}/disable`
    pub async fn disable(&self, id: &str) -> ApiResult<()> {
        json(
            self.client
                .request(Method::POST, "users", &[id, "disable"])?,
        )
        .await
    }

    /// `GET /v1/users/{id}/sessions`
    pub async fn sessions(&self, id: &str) -> ApiResult<Vec<crate::account::Session>> {
        json(
            self.client
                .request(Method::GET, "users", &[id, "sessions"])?,
        )
        .await
    }

    /// `DELETE /v1/users/{id}/sessions`
    pub async fn revoke_sessions(&self, id: &str) -> ApiResult<()> {
        json(
            self.client
                .request(Method::DELETE, "users", &[id, "sessions"])?,
        )
        .await
    }

    /// `DELETE /v1/users/{id}/sessions/{session_id}`
    pub async fn revoke_session(&self, id: &str, session_id: &str) -> ApiResult<()> {
        json(
            self.client
                .request(Method::DELETE, "users", &[id, "sessions", session_id])?,
        )
        .await
    }

    /// `GET /v1/users/{id}/roles`
    pub async fn roles(&self, id: &str) -> ApiResult<Vec<crate::access::Role>> {
        json(self.client.request(Method::GET, "users", &[id, "roles"])?).await
    }

    /// `GET /v1/users/{id}/permissions`
    pub async fn permissions(&self, id: &str) -> ApiResult<crate::access::Permissions> {
        json(
            self.client
                .request(Method::GET, "users", &[id, "permissions"])?,
        )
        .await
    }

    /// `PUT /v1/users/{id}/roles/{role_id}`
    pub async fn assign_role(&self, id: &str, role_id: &str) -> ApiResult<String> {
        json(
            self.client
                .request(Method::PUT, "users", &[id, "roles", role_id])?,
        )
        .await
    }

    /// `DELETE /v1/users/{id}/roles/{role_id}`
    pub async fn revoke_role(&self, id: &str, role_id: &str) -> ApiResult<String> {
        json(
            self.client
                .request(Method::DELETE, "users", &[id, "roles", role_id])?,
        )
        .await
    }

    /// Pass true to soft-delete the account.
    /// `DELETE /v1/users/{id}`
    pub async fn delete(&self, id: &str, soft_delete: bool) -> ApiResult<()> {
        json(
            self.client
                .request(Method::DELETE, "users", &[id])?
                .query(&[("soft_delete", soft_delete)]),
        )
        .await
    }
}
