use super::*;
use crate::response::stream;

impl<const PERSONAL: bool> Instances<'_, PERSONAL> {
    /// `GET /v1[/me]/instances/{id}/backups`
    pub async fn backups(&self, id: &str) -> ApiResult<Backups> {
        json(
            self.client
                .request(Method::GET, self.resource(), &[id, "backups"])?,
        )
        .await
    }

    /// `POST /v1[/me]/instances/{id}/backups`
    pub async fn create_backup(&self, id: &str, input: &CreateBackup) -> ApiResult<BackupJob> {
        json(
            self.client
                .request(Method::POST, self.resource(), &[id, "backups"])?
                .json(input),
        )
        .await
    }

    /// `GET /v1[/me]/instances/{id}/backups/{backup}/download`
    pub async fn download_backup(
        &self,
        id: &str,
        backup: &str,
    ) -> Result<reqwest::Response, crate::Error> {
        stream(self.client.request(
            Method::GET,
            self.resource(),
            &[id, "backups", backup, "download"],
        )?)
        .await
    }

    /// `POST /v1[/me]/instances/{id}/backups/{backup}/restore`
    pub async fn restore_backup(
        &self,
        id: &str,
        backup: &str,
        destination: &str,
    ) -> ApiResult<BackupJob> {
        json(
            self.client
                .request(
                    Method::POST,
                    self.resource(),
                    &[id, "backups", backup, "restore"],
                )?
                .json(&serde_json::json!({"destination": destination})),
        )
        .await
    }

    /// `DELETE /v1[/me]/instances/{id}/backups/{backup}`
    pub async fn delete_backup(&self, id: &str, backup: &str) -> ApiResult<crate::Complete> {
        json(
            self.client
                .request(Method::DELETE, self.resource(), &[id, "backups", backup])?,
        )
        .await
    }
}

impl Instances<'_, false> {
    /// `POST /v1/instances/{id}/backups/slots`
    pub async fn create_slot(&self, id: &str, input: &SlotConfig) -> ApiResult<Slot> {
        json(
            self.client
                .request(Method::POST, self.resource(), &[id, "backups", "slots"])?
                .json(input),
        )
        .await
    }

    /// `PUT /v1/instances/{id}/backups/slots/{slot}`
    pub async fn update_slot(&self, id: &str, slot: &str, input: &SlotConfig) -> ApiResult<Slot> {
        json(
            self.client
                .request(
                    Method::PUT,
                    self.resource(),
                    &[id, "backups", "slots", slot],
                )?
                .json(input),
        )
        .await
    }

    /// `DELETE /v1/instances/{id}/backups/slots/{slot}`
    pub async fn delete_slot(&self, id: &str, slot: &str) -> ApiResult<crate::Complete> {
        json(self.client.request(
            Method::DELETE,
            self.resource(),
            &[id, "backups", "slots", slot],
        )?)
        .await
    }
}
