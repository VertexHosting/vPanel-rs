use crate::{ApiResult, response::json};
use reqwest::Method;

mod models;
pub use models::*;

pub struct Locations<'a> {
    client: &'a crate::VPanel,
}

impl crate::VPanel {
    pub fn locations(&self) -> Locations<'_> {
        Locations { client: self }
    }
}

impl Locations<'_> {
    /// `GET /v1/vnode-locations`
    pub async fn list(&self) -> ApiResult<Page> {
        json(self.client.request(Method::GET, "vnode-locations", &[])?).await
    }

    /// `GET /v1/vnode-locations`
    pub async fn list_with(&self, query: &crate::Pagination) -> ApiResult<Page> {
        json(
            self.client
                .request(Method::GET, "vnode-locations", &[])?
                .query(query),
        )
        .await
    }

    /// `GET /v1/public/locations`
    pub async fn directory(&self) -> ApiResult<Directory> {
        json(
            self.client
                .public_request(Method::GET, "public", &["locations"])?,
        )
        .await
    }

    /// `GET /v1/public/locations`
    pub async fn directory_with(&self, query: &DirectoryQuery) -> ApiResult<Directory> {
        json(
            self.client
                .public_request(Method::GET, "public", &["locations"])?
                .query(query),
        )
        .await
    }

    /// `POST /v1/vnode-locations`
    pub async fn create(&self, input: &CreateLocation) -> ApiResult<Location> {
        json(
            self.client
                .request(Method::POST, "vnode-locations", &[])?
                .json(input),
        )
        .await
    }

    /// `GET /v1/vnode-locations/{id}`
    pub async fn get(&self, id: &str) -> ApiResult<Location> {
        json(self.client.request(Method::GET, "vnode-locations", &[id])?).await
    }

    /// `PATCH /v1/vnode-locations/{id}`
    pub async fn update(&self, id: &str, input: &UpdateLocation) -> ApiResult<Location> {
        json(
            self.client
                .request(Method::PATCH, "vnode-locations", &[id])?
                .json(input),
        )
        .await
    }

    /// `DELETE /v1/vnode-locations/{id}`
    pub async fn delete(&self, id: &str) -> ApiResult<String> {
        json(
            self.client
                .request(Method::DELETE, "vnode-locations", &[id])?,
        )
        .await
    }
}
