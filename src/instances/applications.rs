use super::*;

impl<const PERSONAL: bool> Instances<'_, PERSONAL> {
    /// `GET /v1[/me]/instances/{id}/agent`
    pub async fn agent(&self, id: &str) -> ApiResult<AgentStatus> {
        json(
            self.client
                .request(Method::GET, self.resource(), &[id, "agent"])?,
        )
        .await
    }

    /// `POST /v1[/me]/instances/{id}/agent/install`
    pub async fn install_agent(&self, id: &str) -> ApiResult<AgentStatus> {
        json(
            self.client
                .request(Method::POST, self.resource(), &[id, "agent", "install"])?,
        )
        .await
    }

    /// `POST /v1[/me]/instances/{id}/agent/repair`
    pub async fn repair_agent(&self, id: &str) -> ApiResult<AgentStatus> {
        json(
            self.client
                .request(Method::POST, self.resource(), &[id, "agent", "repair"])?,
        )
        .await
    }

    /// `POST /v1[/me]/instances/{id}/agent/update`
    pub async fn update_agent(&self, id: &str) -> ApiResult<AgentStatus> {
        json(
            self.client
                .request(Method::POST, self.resource(), &[id, "agent", "update"])?,
        )
        .await
    }

    /// `DELETE /v1[/me]/instances/{id}/agent`
    pub async fn remove_agent(&self, id: &str) -> ApiResult<crate::Complete> {
        json(
            self.client
                .request(Method::DELETE, self.resource(), &[id, "agent"])?,
        )
        .await
    }

    /// `GET /v1[/me]/instances/{id}/applications`
    pub async fn applications(&self, id: &str) -> ApiResult<Vec<Application>> {
        json(
            self.client
                .request(Method::GET, self.resource(), &[id, "applications"])?,
        )
        .await
    }

    /// `GET /v1[/me]/instances/{id}/applications/{app}`
    pub async fn application(&self, id: &str, app: &str) -> ApiResult<Application> {
        json(
            self.client
                .request(Method::GET, self.resource(), &[id, "applications", app])?,
        )
        .await
    }

    /// `POST /v1[/me]/instances/{id}/applications`
    pub async fn create_application(
        &self,
        id: &str,
        input: &ApplicationConfig,
    ) -> ApiResult<Application> {
        json(
            self.client
                .request(Method::POST, self.resource(), &[id, "applications"])?
                .json(input),
        )
        .await
    }

    /// `PUT /v1[/me]/instances/{id}/applications/{app}`
    pub async fn update_application(
        &self,
        id: &str,
        app: &str,
        input: &ApplicationConfig,
    ) -> ApiResult<Application> {
        json(
            self.client
                .request(Method::PUT, self.resource(), &[id, "applications", app])?
                .json(input),
        )
        .await
    }

    /// `DELETE /v1[/me]/instances/{id}/applications/{app}`
    pub async fn delete_application(&self, id: &str, app: &str) -> ApiResult<crate::Complete> {
        json(
            self.client
                .request(Method::DELETE, self.resource(), &[id, "applications", app])?,
        )
        .await
    }

    /// `PUT /v1[/me]/instances/{id}/primary-application`
    pub async fn set_primary_application(&self, id: &str, application_id: &str) -> ApiResult<()> {
        json(
            self.client
                .request(Method::PUT, self.resource(), &[id, "primary-application"])?
                .json(&serde_json::json!({"application_id": application_id})),
        )
        .await
    }

    /// `POST /v1[/me]/instances/{id}/applications/{app}/start`
    pub async fn start_application(&self, id: &str, app: &str) -> ApiResult<ApplicationStatus> {
        json(self.client.request(
            Method::POST,
            self.resource(),
            &[id, "applications", app, "start"],
        )?)
        .await
    }

    /// `POST /v1[/me]/instances/{id}/applications/{app}/stop`
    pub async fn stop_application(&self, id: &str, app: &str) -> ApiResult<ApplicationStatus> {
        json(self.client.request(
            Method::POST,
            self.resource(),
            &[id, "applications", app, "stop"],
        )?)
        .await
    }

    /// `POST /v1[/me]/instances/{id}/applications/{app}/restart`
    pub async fn restart_application(&self, id: &str, app: &str) -> ApiResult<ApplicationStatus> {
        json(self.client.request(
            Method::POST,
            self.resource(),
            &[id, "applications", app, "restart"],
        )?)
        .await
    }

    /// `POST /v1[/me]/instances/{id}/applications/{app}/kill`
    pub async fn kill_application(&self, id: &str, app: &str) -> ApiResult<ApplicationStatus> {
        json(self.client.request(
            Method::POST,
            self.resource(),
            &[id, "applications", app, "kill"],
        )?)
        .await
    }

    /// `GET /v1[/me]/instances/{id}/applications/{app}/console`
    pub async fn console(&self, id: &str, app: &str) -> Result<crate::Socket, crate::Error> {
        crate::socket::connect(self.client.request(
            Method::GET,
            self.resource(),
            &[id, "applications", app, "console"],
        )?)
        .await
    }
}
