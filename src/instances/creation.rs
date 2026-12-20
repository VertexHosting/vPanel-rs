use super::*;

#[derive(serde::Serialize)]
struct Reinstall<'a> {
    provisioning: Option<&'a Instructions>,
}

impl Instances<'_, false> {
    /// Review the proposed node and allocations before calling create.
    /// `POST /v1/instances/placement`
    pub async fn preview_placement(&self, input: &Create) -> ApiResult<Proposal> {
        json(
            self.client
                .request(Method::POST, self.resource(), &["placement"])?
                .json(input),
        )
        .await
    }

    /// `POST /v1/instances`
    pub async fn create(&self, input: &Create) -> ApiResult<Summary> {
        json(
            self.client
                .request(Method::POST, self.resource(), &[])?
                .json(input),
        )
        .await
    }

    /// `POST /v1/vnodes/{vnode_id}/instances`
    pub async fn create_on(&self, vnode_id: &str, input: &Create) -> ApiResult<Summary> {
        json(
            self.client
                .request(Method::POST, "vnodes", &[vnode_id, "instances"])?
                .json(input),
        )
        .await
    }

    /// `POST /v1/vnodes/{vnode_id}/instances/import`
    pub async fn import(&self, vnode_id: &str, input: &Import) -> ApiResult<Summary> {
        json(
            self.client
                .request(Method::POST, "vnodes", &[vnode_id, "instances", "import"])?
                .json(input),
        )
        .await
    }

    /// `POST /v1/instances`
    pub async fn create_with_blueprint(
        &self,
        input: &Create,
        install: crate::blueprints::Install,
    ) -> ApiResult<Summary> {
        json(
            self.client
                .request(Method::POST, self.resource(), &[])?
                .multipart(
                    install
                        .form()?
                        .text("instance", serde_json::to_string(input)?),
                ),
        )
        .await
    }

    /// `POST /v1/vnodes/{vnode_id}/instances`
    pub async fn create_on_with_blueprint(
        &self,
        vnode_id: &str,
        input: &Create,
        install: crate::blueprints::Install,
    ) -> ApiResult<Summary> {
        json(
            self.client
                .request(Method::POST, "vnodes", &[vnode_id, "instances"])?
                .multipart(
                    install
                        .form()?
                        .text("instance", serde_json::to_string(input)?),
                ),
        )
        .await
    }
}

impl Instances<'_, true> {
    /// `POST /v1/me/instances/{id}/blueprints/inspect`
    pub async fn inspect_blueprint(
        &self,
        id: &str,
        file: crate::Upload,
    ) -> ApiResult<crate::blueprints::Preview> {
        json(
            self.client
                .request(
                    Method::POST,
                    self.resource(),
                    &[id, "blueprints", "inspect"],
                )?
                .multipart(file.form("blueprint")),
        )
        .await
    }
}

impl<const PERSONAL: bool> Instances<'_, PERSONAL> {
    /// `POST /v1[/me]/instances/{id}/reinstall`
    pub async fn reinstall(
        &self,
        id: &str,
        provisioning: Option<&Instructions>,
    ) -> ApiResult<Attempt> {
        json(
            self.client
                .request(Method::POST, self.resource(), &[id, "reinstall"])?
                .json(&Reinstall { provisioning }),
        )
        .await
    }

    /// `POST /v1[/me]/instances/{id}/reinstall`
    pub async fn reinstall_with_blueprint(
        &self,
        id: &str,
        install: crate::blueprints::Install,
        replacement: Option<&crate::menus::Replacement>,
    ) -> ApiResult<Attempt> {
        json(
            self.client
                .request(Method::POST, self.resource(), &[id, "reinstall"])?
                .multipart(crate::package::with_menus(install.form()?, replacement)?),
        )
        .await
    }
}
