use super::*;
use crate::response::stream;

impl<const PERSONAL: bool> Instances<'_, PERSONAL> {
    /// `GET /v1[/me]/instances/{id}/files`
    pub async fn files(&self, id: &str, query: &FileLocation) -> ApiResult<Files> {
        json(
            self.client
                .request(Method::GET, self.resource(), &[id, "files"])?
                .query(query),
        )
        .await
    }

    /// `GET /v1[/me]/instances/{id}/files/download`
    pub async fn download(
        &self,
        id: &str,
        query: &FileLocation,
    ) -> Result<reqwest::Response, crate::Error> {
        stream(
            self.client
                .request(Method::GET, self.resource(), &[id, "files", "download"])?
                .query(query),
        )
        .await
    }

    /// `GET /v1[/me]/instances/{id}/files/text`
    pub async fn read_text(&self, id: &str, query: &FileLocation) -> ApiResult<Text> {
        json(
            self.client
                .request(Method::GET, self.resource(), &[id, "files", "text"])?
                .query(query),
        )
        .await
    }

    /// `PUT /v1[/me]/instances/{id}/files/text`
    pub async fn write_text(
        &self,
        id: &str,
        query: &FileLocation,
        text: &str,
    ) -> ApiResult<Written> {
        json(
            self.client
                .request(Method::PUT, self.resource(), &[id, "files", "text"])?
                .query(query)
                .json(&serde_json::json!({"text": text})),
        )
        .await
    }

    /// `PUT /v1[/me]/instances/{id}/files/upload`
    pub async fn upload(
        &self,
        id: &str,
        query: &FileLocation,
        data: impl Into<reqwest::Body>,
    ) -> ApiResult<Written> {
        json(
            self.client
                .request(Method::PUT, self.resource(), &[id, "files", "upload"])?
                .query(query)
                .body(data),
        )
        .await
    }

    /// Inspect Content-Type. Long operations send NDJSON and can fail on the final line.
    /// `POST /v1[/me]/instances/{id}/files`
    pub async fn file_operation(
        &self,
        id: &str,
        input: &FileOperation,
    ) -> Result<reqwest::Response, crate::Error> {
        stream(
            self.client
                .request(Method::POST, self.resource(), &[id, "files"])?
                .json(input),
        )
        .await
    }
}
