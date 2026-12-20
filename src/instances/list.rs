use super::*;

impl<const PERSONAL: bool> Instances<'_, PERSONAL> {
    /// `GET /v1[/me]/instances`
    pub async fn list(&self) -> ApiResult<Page> {
        json(self.client.request(Method::GET, self.resource(), &[])?).await
    }

    /// `GET /v1[/me]/instances`
    pub async fn list_with(&self, query: &Filter) -> ApiResult<Page> {
        json(
            self.client
                .request(Method::GET, self.resource(), &[])?
                .query(query),
        )
        .await
    }

    /// `GET /v1[/me]/instances/{id}`
    pub async fn get(&self, id: &str) -> ApiResult<Summary> {
        json(self.client.request(Method::GET, self.resource(), &[id])?).await
    }
}
