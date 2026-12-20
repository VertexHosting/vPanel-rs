use crate::response::stream;
use crate::{ApiResult, response::json};
use reqwest::Method;

mod models;
pub use models::*;

pub struct Themes<'a> {
    client: &'a crate::VPanel,
}

impl crate::VPanel {
    pub fn themes(&self) -> Themes<'_> {
        Themes { client: self }
    }
}

fn asset_path<'a>(parts: &[&'a str], path: &'a str) -> Vec<&'a str> {
    parts.iter().copied().chain(path.split('/')).collect()
}

impl Themes<'_> {
    /// `GET /v1/themes`
    pub async fn list(&self) -> ApiResult<Vec<Summary>> {
        json(self.client.request(Method::GET, "themes", &[])?).await
    }

    /// `GET /v1/themes/{id}/preview`
    pub async fn preview(&self, id: &str) -> ApiResult<Vec<Part>> {
        json(
            self.client
                .request(Method::GET, "themes", &[id, "preview"])?,
        )
        .await
    }

    /// `GET /v1/themes/{id}/thumbnail`
    pub async fn thumbnail(&self, id: &str) -> Result<reqwest::Response, crate::Error> {
        stream(
            self.client
                .request(Method::GET, "themes", &[id, "thumbnail"])?,
        )
        .await
    }

    /// `GET /v1/themes/{id}/preview/assets/{path}`
    pub async fn preview_asset(
        &self,
        id: &str,
        path: &str,
    ) -> Result<reqwest::Response, crate::Error> {
        stream(self.client.request(
            Method::GET,
            "themes",
            &asset_path(&[id, "preview", "assets"], path),
        )?)
        .await
    }

    /// `GET /v1/themes/{id}/theme.css`
    pub async fn stylesheet(&self, id: &str) -> Result<reqwest::Response, crate::Error> {
        stream(
            self.client
                .public_request(Method::GET, "themes", &[id, "theme.css"])?,
        )
        .await
    }

    /// `GET /v1/themes/{id}/assets/{path}`
    pub async fn asset(&self, id: &str, path: &str) -> Result<reqwest::Response, crate::Error> {
        stream(self.client.public_request(
            Method::GET,
            "themes",
            &asset_path(&[id, "assets"], path),
        )?)
        .await
    }

    /// `GET /v1/themes/{id}/download`
    pub async fn download(&self, id: &str) -> Result<reqwest::Response, crate::Error> {
        stream(
            self.client
                .request(Method::GET, "themes", &[id, "download"])?,
        )
        .await
    }

    /// `DELETE /v1/themes/{id}`
    pub async fn delete(&self, id: &str) -> ApiResult<()> {
        json(self.client.request(Method::DELETE, "themes", &[id])?).await
    }

    /// `GET /v1/themes/{id}/editor`
    pub async fn editor(&self, id: &str) -> ApiResult<Document> {
        json(
            self.client
                .request(Method::GET, "themes", &[id, "editor"])?,
        )
        .await
    }

    /// `POST /v1/themes`
    pub async fn upload(&self, file: crate::Upload) -> ApiResult<String> {
        json(
            self.client
                .request(Method::POST, "themes", &[])?
                .multipart(file.form("theme")),
        )
        .await
    }

    /// `PUT /v1/themes/{id}`
    pub async fn replace(
        &self,
        id: &str,
        expected_sha256: &str,
        file: crate::Upload,
    ) -> ApiResult<()> {
        json(
            self.client
                .request(Method::PUT, "themes", &[id])?
                .query(&[("expected_sha256", expected_sha256)])
                .multipart(file.form("theme")),
        )
        .await
    }

    /// `POST /v1/themes/editor/open`
    pub async fn open(&self, file: crate::Upload) -> ApiResult<Document> {
        json(
            self.client
                .request(Method::POST, "themes", &["editor", "open"])?
                .multipart(file.form("theme")),
        )
        .await
    }

    /// Pass raw files keyed by their path, including the manifest.
    /// `POST /v1/themes/editor/build`
    pub async fn build(
        &self,
        files: crate::PackageFiles,
    ) -> Result<reqwest::Response, crate::Error> {
        stream(
            self.client
                .request(Method::POST, "themes", &["editor", "build"])?
                .multipart(crate::package::build(files)?),
        )
        .await
    }

    /// `POST /v1/themes/editor/preview`
    pub async fn preview_upload(&self, file: crate::Upload) -> ApiResult<Vec<Part>> {
        json(
            self.client
                .request(Method::POST, "themes", &["editor", "preview"])?
                .multipart(file.form("theme")),
        )
        .await
    }
}
