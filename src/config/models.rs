use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize, Copy, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Appearance {
    Desktop,
    Cloud,
    Studio,
}

#[derive(Clone, Debug, Deserialize)]
pub struct PublicConfig {
    pub panel_name: String,
    pub appearance: Appearance,
    pub theme_id: Option<String>,
    pub registration_enabled: bool,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Preset {
    pub id: String,
    pub name: String,
    pub panel_name: String,
    pub appearance: Appearance,
    pub theme_id: Option<String>,
    pub registration_enabled: bool,
    pub active: bool,
    pub updated_at: String,
}

#[derive(Clone, Debug, Default, Serialize)]
pub struct PresetInput {
    pub name: String,
    pub panel_name: String,
    pub registration_enabled: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub appearance: Option<Appearance>,
    /// Omit with None, clear with Some(None), or set with Some(Some(value)).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub theme_id: Option<Option<String>>,
}

#[derive(Clone, Default, Serialize)]
pub struct SettingsUpdate {
    pub revision: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub frontend_url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub email_from_address: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub email_from_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub resend_api_key: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mail_provider: Option<Provider>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub smtp: Option<SmtpConfig>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub smtp_password: Option<String>,
    pub clear_smtp: bool,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Settings {
    pub revision: String,
    pub frontend_url: String,
    pub email_from_address: String,
    pub email_from_name: String,
    pub mail_provider: Provider,
    pub resend_configured: bool,
    pub smtp: Option<SmtpConfig>,
    pub smtp_password_configured: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize, Copy, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Provider {
    Resend,
    Smtp,
    Disabled,
}

#[derive(Clone, Debug, Serialize, Deserialize, Copy, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Security {
    StartTls,
    Tls,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SmtpConfig {
    pub host: String,
    pub port: u16,
    pub security: Security,
    pub username: String,
}
