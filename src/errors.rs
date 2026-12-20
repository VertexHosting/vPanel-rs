use thiserror::Error;

#[derive(Debug, Error)]
pub enum Error {
    #[error("Request failed: {0}")]
    Request(#[from] reqwest::Error),

    #[error("Invalid response: {0}")]
    Response(#[source] reqwest::Error),

    #[error("Unauthorized")]
    Unauthorized,

    #[error("vPanel returned HTTP {status}: {message}")]
    Api {
        status: u16,
        code: Option<String>,
        message: String,
        reason: Option<String>,
    },

    #[error("Expected an HTTP(S) API base URL without credentials, query or fragment")]
    InvalidUrl,

    #[error("Invalid path segment")]
    InvalidPath,

    #[error("Could not encode multipart field: {0}")]
    Encode(#[from] serde_json::Error),

    #[error("Invalid base64 in an editor file")]
    InvalidAsset(#[from] base64::DecodeError),

    #[error("Invalid WebSocket upgrade response")]
    Upgrade,
}
