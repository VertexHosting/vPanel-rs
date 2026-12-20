use crate::Error;
use reqwest::{RequestBuilder, Response, StatusCode};
use serde::{Deserialize, de::DeserializeOwned};

pub type ApiResult<T> = Result<ApiResponse<T>, Error>;

#[derive(Debug, Deserialize)]
pub struct ApiResponse<T> {
    pub code: String,
    pub status: u16,
    pub data: T,
}

#[derive(Deserialize)]
struct Problem {
    message: String,
    reason: Option<String>,
}

pub(crate) async fn checked(response: Response) -> Result<Response, Error> {
    let status = response.status();
    if status.is_success() {
        return Ok(response);
    }
    if status == StatusCode::UNAUTHORIZED {
        return Err(Error::Unauthorized);
    }
    // Proxies can return HTML instead of the panel's error envelope.
    let problem = response.json::<ApiResponse<Problem>>().await.ok();
    Err(Error::Api {
        status: status.as_u16(),
        code: problem.as_ref().map(|p| p.code.clone()),
        reason: problem.as_ref().and_then(|p| p.data.reason.clone()),
        message: problem.map(|p| p.data.message).unwrap_or_else(|| {
            status
                .canonical_reason()
                .unwrap_or("Unexpected response")
                .into()
        }),
    })
}

pub(crate) async fn stream(request: RequestBuilder) -> Result<Response, Error> {
    checked(request.send().await?).await
}

pub(crate) async fn json<T: DeserializeOwned>(request: RequestBuilder) -> ApiResult<T> {
    stream(request).await?.json().await.map_err(Error::Response)
}
