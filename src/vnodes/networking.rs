use super::*;

impl VNodes<'_> {
    /// `GET /v1/vnodes/{id}/allocations`
    pub async fn allocations(
        &self,
        id: &str,
        query: &crate::Pagination,
    ) -> ApiResult<AllocationPage> {
        json(
            self.client
                .request(Method::GET, "vnodes", &[id, "allocations"])?
                .query(query),
        )
        .await
    }

    /// `GET /v1/vnodes/{id}/allocation-aliases`
    pub async fn aliases(&self, id: &str) -> ApiResult<Aliases> {
        json(
            self.client
                .request(Method::GET, "vnodes", &[id, "allocation-aliases"])?,
        )
        .await
    }

    /// `PUT /v1/vnodes/{id}/allocation-aliases`
    pub async fn set_alias(&self, id: &str, input: &AliasInput) -> ApiResult<()> {
        json(
            self.client
                .request(Method::PUT, "vnodes", &[id, "allocation-aliases"])?
                .json(input),
        )
        .await
    }

    /// `POST /v1/vnodes/{id}/networking/reconcile`
    pub async fn reconcile(&self, id: &str) -> ApiResult<Reconciled> {
        json(
            self.client
                .request(Method::POST, "vnodes", &[id, "networking", "reconcile"])?,
        )
        .await
    }

    /// `GET /v1/vnodes/{id}/networks`
    pub async fn networks(&self, id: &str) -> ApiResult<Vec<Bridge>> {
        json(
            self.client
                .request(Method::GET, "vnodes", &[id, "networks"])?,
        )
        .await
    }

    /// `GET /v1/vnodes/{id}/networks/{name}`
    pub async fn network(&self, id: &str, name: &str) -> ApiResult<Bridge> {
        json(
            self.client
                .request(Method::GET, "vnodes", &[id, "networks", name])?,
        )
        .await
    }

    /// `POST /v1/vnodes/{id}/networks`
    pub async fn create_network(&self, id: &str, input: &BridgeInput) -> ApiResult<Bridge> {
        json(
            self.client
                .request(Method::POST, "vnodes", &[id, "networks"])?
                .json(input),
        )
        .await
    }

    /// `PUT /v1/vnodes/{id}/networks/{name}`
    pub async fn update_network(
        &self,
        id: &str,
        name: &str,
        input: &BridgeInput,
    ) -> ApiResult<Bridge> {
        json(
            self.client
                .request(Method::PUT, "vnodes", &[id, "networks", name])?
                .json(input),
        )
        .await
    }

    /// `DELETE /v1/vnodes/{id}/networks/{name}`
    pub async fn delete_network(&self, id: &str, name: &str) -> ApiResult<crate::Deleted> {
        json(
            self.client
                .request(Method::DELETE, "vnodes", &[id, "networks", name])?,
        )
        .await
    }

    /// `GET /v1/vnodes/{id}/ip-pools`
    pub async fn ip_pools(&self, id: &str) -> ApiResult<Vec<AddressPool>> {
        json(
            self.client
                .request(Method::GET, "vnodes", &[id, "ip-pools"])?,
        )
        .await
    }

    /// `GET /v1/vnodes/{id}/ip-pools/{name}`
    pub async fn ip_pool(&self, id: &str, name: &str) -> ApiResult<AddressPool> {
        json(
            self.client
                .request(Method::GET, "vnodes", &[id, "ip-pools", name])?,
        )
        .await
    }

    /// `POST /v1/vnodes/{id}/ip-pools`
    pub async fn create_ip_pool(
        &self,
        id: &str,
        input: &AddressPoolInput,
    ) -> ApiResult<AddressPool> {
        json(
            self.client
                .request(Method::POST, "vnodes", &[id, "ip-pools"])?
                .json(input),
        )
        .await
    }

    /// `PUT /v1/vnodes/{id}/ip-pools/{name}`
    pub async fn update_ip_pool(
        &self,
        id: &str,
        name: &str,
        input: &AddressPoolInput,
    ) -> ApiResult<AddressPool> {
        json(
            self.client
                .request(Method::PUT, "vnodes", &[id, "ip-pools", name])?
                .json(input),
        )
        .await
    }

    /// `DELETE /v1/vnodes/{id}/ip-pools/{name}`
    pub async fn delete_ip_pool(&self, id: &str, name: &str) -> ApiResult<crate::Deleted> {
        json(
            self.client
                .request(Method::DELETE, "vnodes", &[id, "ip-pools", name])?,
        )
        .await
    }

    /// `GET /v1/vnodes/{id}/port-pools`
    pub async fn port_pools(&self, id: &str) -> ApiResult<Vec<PortPool>> {
        json(
            self.client
                .request(Method::GET, "vnodes", &[id, "port-pools"])?,
        )
        .await
    }

    /// `GET /v1/vnodes/{id}/port-pools/{name}`
    pub async fn port_pool(&self, id: &str, name: &str) -> ApiResult<PortPool> {
        json(
            self.client
                .request(Method::GET, "vnodes", &[id, "port-pools", name])?,
        )
        .await
    }

    /// `POST /v1/vnodes/{id}/port-pools`
    pub async fn create_port_pool(&self, id: &str, input: &PortPoolInput) -> ApiResult<PortPool> {
        json(
            self.client
                .request(Method::POST, "vnodes", &[id, "port-pools"])?
                .json(input),
        )
        .await
    }

    /// `PUT /v1/vnodes/{id}/port-pools/{name}`
    pub async fn update_port_pool(
        &self,
        id: &str,
        name: &str,
        input: &PortPoolInput,
    ) -> ApiResult<PortPool> {
        json(
            self.client
                .request(Method::PUT, "vnodes", &[id, "port-pools", name])?
                .json(input),
        )
        .await
    }

    /// `DELETE /v1/vnodes/{id}/port-pools/{name}`
    pub async fn delete_port_pool(&self, id: &str, name: &str) -> ApiResult<crate::Deleted> {
        json(
            self.client
                .request(Method::DELETE, "vnodes", &[id, "port-pools", name])?,
        )
        .await
    }
}
