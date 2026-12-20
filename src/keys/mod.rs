use crate::{ApiResult, response::json};
use reqwest::Method;

mod models;
pub use models::*;

pub struct ApiKeys<'a> {
    client: &'a crate::VPanel,
    resource: &'static str,
}

impl crate::VPanel {
    pub fn panel_keys(&self) -> ApiKeys<'_> {
        ApiKeys {
            client: self,
            resource: "api-keys",
        }
    }

    pub fn personal_keys(&self) -> ApiKeys<'_> {
        ApiKeys {
            client: self,
            resource: "me/api-keys",
        }
    }
}

impl ApiKeys<'_> {
    /// `GET /v1[/me]/api-keys`
    pub async fn list(&self) -> ApiResult<Keys> {
        json(self.client.request(Method::GET, self.resource, &[])?).await
    }

    /// `POST /v1[/me]/api-keys`
    pub async fn create(&self, input: &CreateKey) -> ApiResult<Issued> {
        json(
            self.client
                .request(Method::POST, self.resource, &[])?
                .json(input),
        )
        .await
    }

    /// `DELETE /v1[/me]/api-keys/{id}`
    pub async fn revoke(&self, id: &str) -> ApiResult<String> {
        json(self.client.request(Method::DELETE, self.resource, &[id])?).await
    }
}
