use super::*;

impl Config<'_> {
    /// `GET /v1/panel-config`
    pub async fn current(&self) -> ApiResult<PublicConfig> {
        json(
            self.client
                .public_request(Method::GET, "panel-config", &[])?,
        )
        .await
    }
}
