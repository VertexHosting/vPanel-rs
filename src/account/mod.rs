use crate::{ApiResult, response::json};
use reqwest::Method;

mod models;
pub use models::*;

pub struct Account<'a> {
    client: &'a crate::VPanel,
}

impl crate::VPanel {
    pub fn account(&self) -> Account<'_> {
        Account { client: self }
    }
}

impl Account<'_> {
    /// `GET /v1/me`
    pub async fn get(&self) -> ApiResult<Profile> {
        json(self.client.request(Method::GET, "me", &[])?).await
    }

    /// `PATCH /v1/me`
    pub async fn update(&self, input: &Update) -> ApiResult<Profile> {
        json(self.client.request(Method::PATCH, "me", &[])?.json(input)).await
    }

    /// `DELETE /v1/me`
    pub async fn delete(&self, current_password: &str) -> ApiResult<String> {
        json(
            self.client
                .request(Method::DELETE, "me", &[])?
                .json(&serde_json::json!({"current_password": current_password})),
        )
        .await
    }

    /// `PUT /v1/me/password`
    pub async fn change_password(
        &self,
        current_password: &str,
        new_password: &str,
    ) -> ApiResult<String> {
        json(self.client.request(Method::PUT, "me", &["password"])?.json(&serde_json::json!({"current_password": current_password, "new_password": new_password}))).await
    }

    /// `POST /v1/me/email`
    pub async fn change_email(&self, email: &str, current_password: &str) -> ApiResult<String> {
        json(
            self.client
                .request(Method::POST, "me", &["email"])?
                .json(&serde_json::json!({"email": email, "current_password": current_password})),
        )
        .await
    }

    /// `GET /v1/me/permissions`
    pub async fn permissions(&self) -> ApiResult<crate::access::Permissions> {
        json(self.client.request(Method::GET, "me", &["permissions"])?).await
    }

    /// `GET /v1/me/roles`
    pub async fn roles(&self) -> ApiResult<Vec<crate::access::Role>> {
        json(self.client.request(Method::GET, "me", &["roles"])?).await
    }

    /// `GET /v1/me/sessions`
    pub async fn sessions(&self) -> ApiResult<Vec<Session>> {
        json(self.client.request(Method::GET, "me", &["sessions"])?).await
    }

    /// `DELETE /v1/me/sessions/{id}`
    pub async fn revoke_session(&self, id: &str) -> ApiResult<String> {
        json(
            self.client
                .request(Method::DELETE, "me", &["sessions", id])?,
        )
        .await
    }

    /// `DELETE /v1/me/sessions`
    pub async fn revoke_sessions(&self) -> ApiResult<String> {
        json(self.client.request(Method::DELETE, "me", &["sessions"])?).await
    }
}
