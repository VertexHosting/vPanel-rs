use crate::{ApiResult, response::json};
use reqwest::Method;

mod models;
pub use models::*;

pub struct Auth<'a> {
    client: &'a crate::VPanel,
}

impl crate::VPanel {
    pub fn auth(&self) -> Auth<'_> {
        Auth { client: self }
    }
}

impl Auth<'_> {
    /// `POST /v1/auth/login`
    pub async fn login(&self, input: &Login) -> ApiResult<SessionToken> {
        json(
            self.client
                .public_request(Method::POST, "auth", &["login"])?
                .json(input),
        )
        .await
    }

    /// `POST /v1/auth/logout`
    pub async fn logout(&self) -> ApiResult<String> {
        json(self.client.request(Method::POST, "auth", &["logout"])?).await
    }

    /// `POST /v1/auth/register`
    pub async fn register(&self, input: &Registration) -> ApiResult<String> {
        json(
            self.client
                .public_request(Method::POST, "auth", &["register"])?
                .json(input),
        )
        .await
    }

    /// `POST /v1/auth/setup`
    pub async fn setup(&self, input: &ResetInput) -> ApiResult<String> {
        json(
            self.client
                .public_request(Method::POST, "auth", &["setup"])?
                .json(input),
        )
        .await
    }

    /// `POST /v1/auth/verify-email`
    pub async fn verify_email(&self, token: &str) -> ApiResult<String> {
        json(
            self.client
                .public_request(Method::POST, "auth", &["verify-email"])?
                .json(&serde_json::json!({"token": token})),
        )
        .await
    }

    /// `POST /v1/auth/verify-email-change`
    pub async fn verify_email_change(&self, token: &str) -> ApiResult<String> {
        json(
            self.client
                .public_request(Method::POST, "auth", &["verify-email-change"])?
                .json(&serde_json::json!({"token": token})),
        )
        .await
    }

    /// `POST /v1/auth/resend-verification`
    pub async fn resend_verification(&self, email: &str) -> ApiResult<String> {
        json(
            self.client
                .public_request(Method::POST, "auth", &["resend-verification"])?
                .json(&serde_json::json!({"email": email})),
        )
        .await
    }

    /// `POST /v1/auth/forgot-password`
    pub async fn forgot_password(&self, email: &str) -> ApiResult<String> {
        json(
            self.client
                .public_request(Method::POST, "auth", &["forgot-password"])?
                .json(&serde_json::json!({"email": email})),
        )
        .await
    }

    /// `POST /v1/auth/reset-password`
    pub async fn reset_password(&self, input: &ResetInput) -> ApiResult<String> {
        json(
            self.client
                .public_request(Method::POST, "auth", &["reset-password"])?
                .json(input),
        )
        .await
    }
}
