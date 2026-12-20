use crate::{ApiResult, response::json};
use reqwest::Method;

mod models;
pub use models::*;

mod applications;
mod backups;
mod creation;
mod files;
mod list;
mod networking;

/// The default inventory uses admin routes. Use VPanel::my_instances for personal and workspace access.
pub struct Instances<'a, const PERSONAL: bool = false> {
    client: &'a crate::VPanel,
}

impl crate::VPanel {
    pub fn instances(&self) -> Instances<'_> {
        Instances { client: self }
    }

    pub fn my_instances(&self) -> Instances<'_, true> {
        Instances { client: self }
    }
}

impl<'a, const PERSONAL: bool> Instances<'a, PERSONAL> {
    fn resource(&self) -> &'static str {
        if PERSONAL {
            "me/instances"
        } else {
            "instances"
        }
    }

    pub fn menus<'b>(&self, instance_id: &'b str) -> crate::menus::Menus<'b>
    where
        'a: 'b,
    {
        crate::menus::Menus {
            client: self.client,
            resource: self.resource(),
            instance_id,
        }
    }
}

impl<const PERSONAL: bool> Instances<'_, PERSONAL> {
    /// `PUT /v1[/me]/instances/{id}`
    pub async fn assign(&self, id: &str, input: &Destination) -> ApiResult<String> {
        json(
            self.client
                .request(Method::PUT, self.resource(), &[id])?
                .json(input),
        )
        .await
    }

    /// `PUT /v1[/me]/instances/{id}/name`
    pub async fn rename(&self, id: &str, name: &str) -> ApiResult<()> {
        json(
            self.client
                .request(Method::PUT, self.resource(), &[id, "name"])?
                .json(&serde_json::json!({"name": name})),
        )
        .await
    }

    /// `POST /v1[/me]/instances/{id}/favorite`
    pub async fn favorite(&self, id: &str) -> ApiResult<String> {
        json(
            self.client
                .request(Method::POST, self.resource(), &[id, "favorite"])?,
        )
        .await
    }

    /// `POST /v1[/me]/instances/{id}/unfavorite`
    pub async fn unfavorite(&self, id: &str) -> ApiResult<String> {
        json(
            self.client
                .request(Method::POST, self.resource(), &[id, "unfavorite"])?,
        )
        .await
    }

    /// `GET /v1[/me]/instances/{id}/status`
    pub async fn status(&self, id: &str) -> ApiResult<Status> {
        json(
            self.client
                .request(Method::GET, self.resource(), &[id, "status"])?,
        )
        .await
    }

    /// `GET /v1[/me]/instances/{id}/stats`
    pub async fn stats(&self, id: &str) -> ApiResult<Stats> {
        json(
            self.client
                .request(Method::GET, self.resource(), &[id, "stats"])?,
        )
        .await
    }

    /// `POST /v1[/me]/instances/{id}/start`
    pub async fn start(&self, id: &str) -> ApiResult<crate::Complete> {
        json(
            self.client
                .request(Method::POST, self.resource(), &[id, "start"])?,
        )
        .await
    }

    /// `POST /v1[/me]/instances/{id}/stop`
    pub async fn stop(&self, id: &str) -> ApiResult<crate::Complete> {
        json(
            self.client
                .request(Method::POST, self.resource(), &[id, "stop"])?,
        )
        .await
    }

    /// `POST /v1[/me]/instances/{id}/force-stop`
    pub async fn force_stop(&self, id: &str) -> ApiResult<crate::Complete> {
        json(
            self.client
                .request(Method::POST, self.resource(), &[id, "force-stop"])?,
        )
        .await
    }

    /// `POST /v1[/me]/instances/{id}/restart`
    pub async fn restart(&self, id: &str) -> ApiResult<crate::Complete> {
        json(
            self.client
                .request(Method::POST, self.resource(), &[id, "restart"])?,
        )
        .await
    }

    /// `DELETE /v1[/me]/instances/{id}`
    pub async fn delete(&self, id: &str) -> ApiResult<crate::Deleted> {
        json(
            self.client
                .request(Method::DELETE, self.resource(), &[id])?,
        )
        .await
    }

    /// `GET /v1[/me]/instances/{id}/provisioning`
    pub async fn provisioning(&self, id: &str) -> ApiResult<InstallationStatus> {
        json(
            self.client
                .request(Method::GET, self.resource(), &[id, "provisioning"])?,
        )
        .await
    }

    /// `POST /v1[/me]/instances/{id}/exec`
    pub async fn exec(&self, id: &str, input: &Exec) -> ApiResult<CommandOutput> {
        json(
            self.client
                .request(Method::POST, self.resource(), &[id, "exec"])?
                .json(input),
        )
        .await
    }

    /// `GET /v1[/me]/instances/{id}/terminal`
    pub async fn terminal(
        &self,
        id: &str,
        query: &TerminalSize,
    ) -> Result<crate::Socket, crate::Error> {
        crate::socket::connect(
            self.client
                .request(Method::GET, self.resource(), &[id, "terminal"])?
                .query(query),
        )
        .await
    }

    /// `GET /v1[/me]/instances/{id}/logs`
    pub async fn logs(&self, id: &str, query: &LogQuery) -> Result<crate::Socket, crate::Error> {
        crate::socket::connect(
            self.client
                .request(Method::GET, self.resource(), &[id, "logs"])?
                .query(query),
        )
        .await
    }
}

impl Instances<'_, false> {
    /// `GET /v1/instances/{id}/details`
    pub async fn details(&self, id: &str) -> ApiResult<InstanceInfo> {
        json(
            self.client
                .request(Method::GET, self.resource(), &[id, "details"])?,
        )
        .await
    }

    /// `DELETE /v1/instances/{id}/registration`
    pub async fn forget(&self, id: &str) -> ApiResult<crate::Deleted> {
        json(
            self.client
                .request(Method::DELETE, self.resource(), &[id, "registration"])?,
        )
        .await
    }

    /// `PATCH /v1/instances/{id}/resources`
    pub async fn update_resources(
        &self,
        id: &str,
        input: &ResourcePatch,
    ) -> ApiResult<crate::Complete> {
        json(
            self.client
                .request(Method::PATCH, self.resource(), &[id, "resources"])?
                .json(input),
        )
        .await
    }

    /// `POST /v1/instances/{id}/suspend`
    pub async fn suspend(&self, id: &str) -> ApiResult<String> {
        json(
            self.client
                .request(Method::POST, self.resource(), &[id, "suspend"])?,
        )
        .await
    }

    /// `POST /v1/instances/{id}/unsuspend`
    pub async fn unsuspend(&self, id: &str) -> ApiResult<String> {
        json(
            self.client
                .request(Method::POST, self.resource(), &[id, "unsuspend"])?,
        )
        .await
    }

    /// `PUT /v1/instances/{id}/allocation-name`
    pub async fn rename_allocation(
        &self,
        id: &str,
        name: &str,
        display_name: &str,
    ) -> ApiResult<()> {
        json(
            self.client
                .request(Method::PUT, self.resource(), &[id, "allocation-name"])?
                .json(&serde_json::json!({"name": name, "display_name": display_name})),
        )
        .await
    }
}
