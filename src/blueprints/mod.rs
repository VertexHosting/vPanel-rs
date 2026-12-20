use crate::response::stream;
use crate::{ApiResult, response::json};
use reqwest::Method;

mod models;
pub use crate::package::{Install, Source};
pub use models::*;

pub struct Blueprints<'a> {
    client: &'a crate::VPanel,
}

impl crate::VPanel {
    pub fn blueprints(&self) -> Blueprints<'_> {
        Blueprints { client: self }
    }
}

impl Blueprints<'_> {
    /// `GET /v1/blueprints`
    pub async fn list(&self) -> ApiResult<Directory> {
        json(self.client.request(Method::GET, "blueprints", &[])?).await
    }

    /// `GET /v1/blueprints`
    pub async fn list_with(&self, query: &crate::Search) -> ApiResult<Directory> {
        json(
            self.client
                .request(Method::GET, "blueprints", &[])?
                .query(query),
        )
        .await
    }

    /// `GET /v1/blueprints/{id}`
    pub async fn preview(&self, id: &str) -> ApiResult<Preview> {
        json(self.client.request(Method::GET, "blueprints", &[id])?).await
    }

    /// `GET /v1/blueprints/{id}/download`
    pub async fn download(&self, id: &str) -> Result<reqwest::Response, crate::Error> {
        stream(
            self.client
                .request(Method::GET, "blueprints", &[id, "download"])?,
        )
        .await
    }

    /// `DELETE /v1/blueprints/{id}`
    pub async fn delete(&self, id: &str) -> ApiResult<()> {
        json(self.client.request(Method::DELETE, "blueprints", &[id])?).await
    }

    /// `GET /v1/blueprints/{id}/editor`
    pub async fn editor(&self, id: &str) -> ApiResult<Document> {
        json(
            self.client
                .request(Method::GET, "blueprints", &[id, "editor"])?,
        )
        .await
    }

    /// `POST /v1/blueprints`
    pub async fn upload(&self, file: crate::Upload) -> ApiResult<Summary> {
        json(
            self.client
                .request(Method::POST, "blueprints", &[])?
                .multipart(file.form("blueprint")),
        )
        .await
    }

    /// `PUT /v1/blueprints/{id}`
    pub async fn replace(
        &self,
        id: &str,
        expected_sha256: &str,
        file: crate::Upload,
    ) -> ApiResult<Summary> {
        json(
            self.client
                .request(Method::PUT, "blueprints", &[id])?
                .query(&[("expected_sha256", expected_sha256)])
                .multipart(file.form("blueprint")),
        )
        .await
    }

    /// `POST /v1/blueprints/editor/open`
    pub async fn open(&self, file: crate::Upload) -> ApiResult<Document> {
        json(
            self.client
                .request(Method::POST, "blueprints", &["editor", "open"])?
                .multipart(file.form("blueprint")),
        )
        .await
    }

    /// Pass raw files keyed by their path, including the manifest.
    /// `POST /v1/blueprints/editor/build`
    pub async fn build(
        &self,
        files: crate::PackageFiles,
    ) -> Result<reqwest::Response, crate::Error> {
        stream(
            self.client
                .request(Method::POST, "blueprints", &["editor", "build"])?
                .multipart(crate::package::build(files)?),
        )
        .await
    }

    /// `POST /v1/blueprints/inspect`
    pub async fn inspect(&self, file: crate::Upload) -> ApiResult<Preview> {
        json(
            self.client
                .request(Method::POST, "blueprints", &["inspect"])?
                .multipart(file.form("blueprint")),
        )
        .await
    }
}
