use crate::{ApiResult, response::json};
use reqwest::Method;

mod models;
pub use models::*;

/// Use panel.instances().menus(id) or panel.my_instances().menus(id).
pub struct Menus<'a> {
    pub(crate) client: &'a crate::VPanel,
    pub(crate) resource: &'static str,
    pub(crate) instance_id: &'a str,
}

impl Menus<'_> {
    /// `GET /v1[/me]/instances/{id}/menus`
    pub async fn list(&self, application_id: Option<&str>) -> ApiResult<Vec<Menu>> {
        json(
            self.client
                .request(Method::GET, self.resource, &[self.instance_id, "menus"])?
                .query(&[("application_id", application_id)]),
        )
        .await
    }

    /// `POST /v1[/me]/instances/{id}/menus`
    pub async fn create(&self, application_id: Option<&str>, input: &MenuInput) -> ApiResult<Menu> {
        json(
            self.client
                .request(Method::POST, self.resource, &[self.instance_id, "menus"])?
                .query(&[("application_id", application_id)])
                .json(input),
        )
        .await
    }

    /// `GET /v1[/me]/instances/{id}/menus/applications`
    pub async fn applications(&self) -> ApiResult<Vec<Application>> {
        json(self.client.request(
            Method::GET,
            self.resource,
            &[self.instance_id, "menus", "applications"],
        )?)
        .await
    }

    /// `GET /v1[/me]/instances/{id}/menus/{menu}`
    pub async fn get(&self, menu: &str) -> ApiResult<MenuDetails> {
        json(self.client.request(
            Method::GET,
            self.resource,
            &[self.instance_id, "menus", menu],
        )?)
        .await
    }

    /// `PUT /v1[/me]/instances/{id}/menus/{menu}`
    pub async fn update(&self, menu: &str, input: &MenuInput) -> ApiResult<()> {
        json(
            self.client
                .request(
                    Method::PUT,
                    self.resource,
                    &[self.instance_id, "menus", menu],
                )?
                .json(input),
        )
        .await
    }

    /// `DELETE /v1[/me]/instances/{id}/menus/{menu}`
    pub async fn delete(&self, menu: &str) -> ApiResult<()> {
        json(self.client.request(
            Method::DELETE,
            self.resource,
            &[self.instance_id, "menus", menu],
        )?)
        .await
    }

    /// `PUT /v1[/me]/instances/{id}/menus/{menu}/position`
    pub async fn reorder(&self, menu: &str, position: i32) -> ApiResult<()> {
        json(
            self.client
                .request(
                    Method::PUT,
                    self.resource,
                    &[self.instance_id, "menus", menu, "position"],
                )?
                .json(&serde_json::json!({"position": position})),
        )
        .await
    }

    /// `POST /v1[/me]/instances/{id}/menus/{menu}/values`
    pub async fn values(&self, menu: &str) -> ApiResult<Vec<Reading>> {
        json(self.client.request(
            Method::POST,
            self.resource,
            &[self.instance_id, "menus", menu, "values"],
        )?)
        .await
    }

    /// `POST /v1[/me]/instances/{id}/menus/{menu}/items`
    pub async fn create_item(&self, menu: &str, input: &ItemInput) -> ApiResult<Item> {
        json(
            self.client
                .request(
                    Method::POST,
                    self.resource,
                    &[self.instance_id, "menus", menu, "items"],
                )?
                .json(input),
        )
        .await
    }

    /// `PUT /v1[/me]/instances/{id}/menus/{menu}/items/{item}`
    pub async fn update_item(&self, menu: &str, item: &str, input: &ItemInput) -> ApiResult<()> {
        json(
            self.client
                .request(
                    Method::PUT,
                    self.resource,
                    &[self.instance_id, "menus", menu, "items", item],
                )?
                .json(input),
        )
        .await
    }

    /// `DELETE /v1[/me]/instances/{id}/menus/{menu}/items/{item}`
    pub async fn delete_item(&self, menu: &str, item: &str) -> ApiResult<()> {
        json(self.client.request(
            Method::DELETE,
            self.resource,
            &[self.instance_id, "menus", menu, "items", item],
        )?)
        .await
    }

    /// `PUT /v1[/me]/instances/{id}/menus/{menu}/items/{item}/position`
    pub async fn reorder_item(&self, menu: &str, item: &str, position: i32) -> ApiResult<()> {
        json(
            self.client
                .request(
                    Method::PUT,
                    self.resource,
                    &[self.instance_id, "menus", menu, "items", item, "position"],
                )?
                .json(&serde_json::json!({"position": position})),
        )
        .await
    }

    /// `GET /v1[/me]/instances/{id}/menus/{menu}/items/{item}/script`
    pub async fn script(&self, menu: &str, item: &str) -> ApiResult<Option<String>> {
        json(self.client.request(
            Method::GET,
            self.resource,
            &[self.instance_id, "menus", menu, "items", item, "script"],
        )?)
        .await
    }

    /// `POST /v1[/me]/instances/{id}/menus/{menu}/items/{item}/execute`
    pub async fn execute(&self, menu: &str, item: &str, input: &Execute) -> ApiResult<Reading> {
        json(
            self.client
                .request(
                    Method::POST,
                    self.resource,
                    &[self.instance_id, "menus", menu, "items", item, "execute"],
                )?
                .json(input),
        )
        .await
    }

    /// `GET /v1[/me]/instances/{id}/menus/import`
    pub async fn preview_import(&self, query: &Targets) -> ApiResult<Preview> {
        json(
            self.client
                .request(
                    Method::GET,
                    self.resource,
                    &[self.instance_id, "menus", "import"],
                )?
                .query(query),
        )
        .await
    }

    /// `POST /v1[/me]/instances/{id}/menus/import/inspect`
    pub async fn inspect_import(
        &self,
        file: crate::Upload,
    ) -> ApiResult<crate::blueprints::Preview> {
        json(
            self.client
                .request(
                    Method::POST,
                    self.resource,
                    &[self.instance_id, "menus", "import", "inspect"],
                )?
                .multipart(file.form("blueprint")),
        )
        .await
    }

    /// `POST /v1[/me]/instances/{id}/menus/import`
    pub async fn import(
        &self,
        source: crate::blueprints::Source,
        replacement: &Replacement,
    ) -> ApiResult<Imported> {
        json(
            self.client
                .request(
                    Method::POST,
                    self.resource,
                    &[self.instance_id, "menus", "import"],
                )?
                .multipart(crate::package::with_menus(
                    source.form(),
                    Some(replacement),
                )?),
        )
        .await
    }
}
