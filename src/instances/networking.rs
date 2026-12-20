use super::*;

impl<const PERSONAL: bool> Instances<'_, PERSONAL> {
    /// `GET /v1[/me]/instances/{id}/networking`
    pub async fn networking(&self, id: &str) -> ApiResult<Networking> {
        json(
            self.client
                .request(Method::GET, self.resource(), &[id, "networking"])?,
        )
        .await
    }
}

impl Instances<'_, false> {
    /// `POST /v1/instances/{id}/networking/interfaces`
    pub async fn attach_interface(
        &self,
        id: &str,
        input: &InterfaceInput,
    ) -> ApiResult<crate::vnodes::Assignment> {
        json(
            self.client
                .request(
                    Method::POST,
                    self.resource(),
                    &[id, "networking", "interfaces"],
                )?
                .json(input),
        )
        .await
    }

    /// `POST /v1/instances/{id}/networking/ports`
    pub async fn forward_port(
        &self,
        id: &str,
        input: &PortInput,
    ) -> ApiResult<crate::vnodes::Assignment> {
        json(
            self.client
                .request(Method::POST, self.resource(), &[id, "networking", "ports"])?
                .json(input),
        )
        .await
    }

    /// `DELETE /v1/instances/{id}/networking/interfaces/{name}`
    pub async fn detach_interface(&self, id: &str, name: &str) -> ApiResult<crate::Complete> {
        json(self.client.request(
            Method::DELETE,
            self.resource(),
            &[id, "networking", "interfaces", name],
        )?)
        .await
    }

    /// `DELETE /v1/instances/{id}/networking/ports/{name}`
    pub async fn release_port(&self, id: &str, name: &str) -> ApiResult<crate::Complete> {
        json(self.client.request(
            Method::DELETE,
            self.resource(),
            &[id, "networking", "ports", name],
        )?)
        .await
    }
}
