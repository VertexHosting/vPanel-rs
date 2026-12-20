use crate::{Error, response::checked};
use reqwest::{RequestBuilder, StatusCode, Version, header};
use tokio_tungstenite::tungstenite::{
    handshake::{client::generate_key, derive_accept_key},
    protocol::Role,
};

/// Use futures_util::StreamExt and SinkExt to read and write WebSocket messages.
pub type Socket = tokio_tungstenite::WebSocketStream<reqwest::Upgraded>;

pub(crate) async fn connect(request: RequestBuilder) -> Result<Socket, Error> {
    let key = generate_key();
    let expected = derive_accept_key(key.as_bytes());
    let response = request
        .version(Version::HTTP_11)
        .header(header::CONNECTION, "Upgrade")
        .header(header::UPGRADE, "websocket")
        .header(header::SEC_WEBSOCKET_VERSION, "13")
        .header(header::SEC_WEBSOCKET_KEY, key)
        .send()
        .await?;
    if response.status() != StatusCode::SWITCHING_PROTOCOLS {
        checked(response).await?;
        return Err(Error::Upgrade);
    }
    let headers = response.headers();
    if !headers
        .get(header::SEC_WEBSOCKET_ACCEPT)
        .is_some_and(|v| v == expected.as_str())
        || !headers
            .get(header::UPGRADE)
            .is_some_and(|v| v.as_bytes().eq_ignore_ascii_case(b"websocket"))
        || !headers.get_all(header::CONNECTION).iter().any(|h| {
            h.to_str().is_ok_and(|s| {
                s.split(',')
                    .any(|token| token.trim().eq_ignore_ascii_case("upgrade"))
            })
        })
    {
        return Err(Error::Upgrade);
    }
    Ok(Socket::from_raw_socket(response.upgrade().await?, Role::Client, None).await)
}
