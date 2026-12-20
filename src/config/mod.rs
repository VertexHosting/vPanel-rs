use crate::{ApiResult, response::json};
use reqwest::Method;

mod models;
pub use models::*;

mod current;

pub struct Config<'a> {
    client: &'a crate::VPanel,
}

impl crate::VPanel {
    pub fn config(&self) -> Config<'_> {
        Config { client: self }
    }
}

impl Config<'_> {
    /// `GET /v1/panel-config/settings`
    pub async fn settings(&self) -> ApiResult<Settings> {
        json(
            self.client
                .request(Method::GET, "panel-config", &["settings"])?,
        )
        .await
    }

    /// `PATCH /v1/panel-config/settings`
    pub async fn update_settings(&self, input: &SettingsUpdate) -> ApiResult<Settings> {
        json(
            self.client
                .request(Method::PATCH, "panel-config", &["settings"])?
                .json(input),
        )
        .await
    }

    /// `POST /v1/panel-config/settings/smtp/check`
    pub async fn check_smtp(&self, revision: &str) -> ApiResult<()> {
        json(
            self.client
                .request(Method::POST, "panel-config", &["settings", "smtp", "check"])?
                .json(&serde_json::json!({"revision": revision})),
        )
        .await
    }

    /// `GET /v1/panel-config/presets`
    pub async fn presets(&self) -> ApiResult<Vec<Preset>> {
        json(
            self.client
                .request(Method::GET, "panel-config", &["presets"])?,
        )
        .await
    }

    /// `POST /v1/panel-config/presets`
    pub async fn create_preset(&self, input: &PresetInput) -> ApiResult<String> {
        json(
            self.client
                .request(Method::POST, "panel-config", &["presets"])?
                .json(input),
        )
        .await
    }

    /// `PUT /v1/panel-config/presets/{id}`
    pub async fn update_preset(&self, id: &str, input: &PresetInput) -> ApiResult<()> {
        json(
            self.client
                .request(Method::PUT, "panel-config", &["presets", id])?
                .json(input),
        )
        .await
    }

    /// `POST /v1/panel-config/presets/{id}/activate`
    pub async fn activate_preset(&self, id: &str) -> ApiResult<()> {
        json(
            self.client
                .request(Method::POST, "panel-config", &["presets", id, "activate"])?,
        )
        .await
    }

    /// `DELETE /v1/panel-config/presets/{id}`
    pub async fn delete_preset(&self, id: &str) -> ApiResult<()> {
        json(
            self.client
                .request(Method::DELETE, "panel-config", &["presets", id])?,
        )
        .await
    }
}
