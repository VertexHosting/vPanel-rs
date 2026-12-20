use crate::{ApiResult, response::json};
use reqwest::Method;

mod models;
pub use models::*;

mod networking;

pub struct VNodes<'a> {
    client: &'a crate::VPanel,
}

impl crate::VPanel {
    pub fn vnodes(&self) -> VNodes<'_> {
        VNodes { client: self }
    }
}

impl VNodes<'_> {
    /// `GET /v1/vnodes`
    pub async fn list(&self) -> ApiResult<Page> {
        json(self.client.request(Method::GET, "vnodes", &[])?).await
    }

    /// `GET /v1/vnodes`
    pub async fn list_with(&self, query: &Filter) -> ApiResult<Page> {
        json(
            self.client
                .request(Method::GET, "vnodes", &[])?
                .query(query),
        )
        .await
    }

    /// `GET /v1/vnodes/{id}`
    pub async fn get(&self, id: &str) -> ApiResult<VNode> {
        json(self.client.request(Method::GET, "vnodes", &[id])?).await
    }

    /// `POST /v1/vnodes`
    pub async fn create(&self, input: &Create) -> ApiResult<VNode> {
        json(
            self.client
                .request(Method::POST, "vnodes", &[])?
                .json(input),
        )
        .await
    }

    /// `PATCH /v1/vnodes/{id}`
    pub async fn update(&self, id: &str, input: &Update) -> ApiResult<VNode> {
        json(
            self.client
                .request(Method::PATCH, "vnodes", &[id])?
                .json(input),
        )
        .await
    }

    /// `DELETE /v1/vnodes/{id}`
    pub async fn delete(&self, id: &str) -> ApiResult<String> {
        json(self.client.request(Method::DELETE, "vnodes", &[id])?).await
    }

    /// `PUT /v1/vnodes/{id}/endpoint`
    pub async fn change_endpoint(
        &self,
        id: &str,
        endpoint: &str,
        api_token: &str,
    ) -> ApiResult<VNode> {
        json(
            self.client
                .request(Method::PUT, "vnodes", &[id, "endpoint"])?
                .json(&serde_json::json!({"endpoint": endpoint, "api_token": api_token})),
        )
        .await
    }

    /// `PUT /v1/vnodes/{id}/credentials`
    pub async fn rotate_credentials(&self, id: &str, api_token: &str) -> ApiResult<VNode> {
        json(
            self.client
                .request(Method::PUT, "vnodes", &[id, "credentials"])?
                .json(&serde_json::json!({"api_token": api_token})),
        )
        .await
    }

    /// `POST /v1/vnodes/{id}/credentials/rewrap`
    pub async fn rewrap_credentials(&self, id: &str) -> ApiResult<VNode> {
        json(
            self.client
                .request(Method::POST, "vnodes", &[id, "credentials", "rewrap"])?,
        )
        .await
    }

    /// `PUT /v1/vnodes/{id}/maintenance`
    pub async fn set_maintenance(&self, id: &str, maintenance_mode: bool) -> ApiResult<VNode> {
        json(
            self.client
                .request(Method::PUT, "vnodes", &[id, "maintenance"])?
                .json(&serde_json::json!({"maintenance_mode": maintenance_mode})),
        )
        .await
    }

    /// `GET /v1/vnodes/{id}/health`
    pub async fn health(&self, id: &str) -> ApiResult<Health> {
        json(
            self.client
                .request(Method::GET, "vnodes", &[id, "health"])?,
        )
        .await
    }

    /// `GET /v1/vnodes/{id}/report`
    pub async fn report(&self, id: &str) -> ApiResult<Report> {
        json(
            self.client
                .request(Method::GET, "vnodes", &[id, "report"])?,
        )
        .await
    }

    /// `GET /v1/vnodes/{id}/instances/stats`
    pub async fn instance_stats(&self, id: &str) -> ApiResult<GuestSample> {
        json(
            self.client
                .request(Method::GET, "vnodes", &[id, "instances", "stats"])?,
        )
        .await
    }

    /// `GET /v1/vnodes/{id}/networking/capacity`
    pub async fn capacity(&self, id: &str) -> ApiResult<Pools> {
        json(
            self.client
                .request(Method::GET, "vnodes", &[id, "networking", "capacity"])?,
        )
        .await
    }
}
