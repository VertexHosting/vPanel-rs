use crate::{Error, response::stream};
use reqwest::{Client, Method, RequestBuilder, Url, redirect::Policy};

/// Reuses one HTTP connection pool. The credential may be a personal key,
/// a panel key, or a session token issued by the login endpoint.
#[derive(Clone)]
pub struct VPanel {
    api_url: String,
    api_key: String,
    http: Client,
}

#[derive(Clone, Copy, Debug, strum::Display)]
#[strum(serialize_all = "lowercase")]
pub enum Version {
    V1,
}

impl VPanel {
    /// Pass the API root, e.g. `https://panel.example.com/api`. The SDK appends /v1.
    pub fn new(api_url: &str, api_key: &str, api_version: Version) -> Self {
        Self {
            api_url: format!("{}/{api_version}", api_url.trim_end_matches('/')),
            api_key: api_key.into(),
            http: Client::builder()
                .redirect(Policy::none())
                .build()
                .expect("failed to initialize the HTTP client"),
        }
    }

    /// For public resources and signing in without an existing credential.
    pub fn public(api_url: &str, version: Version) -> Self {
        Self::new(api_url, "", version)
    }

    /// Create a client for a new credential, keeping the same API and connection pool.
    pub fn with_token(&self, token: &str) -> Self {
        Self {
            api_key: token.into(),
            api_url: self.api_url.clone(),
            http: self.http.clone(),
        }
    }

    /// Check if the API process is alive.
    pub async fn health(&self) -> Result<(), Error> {
        stream(self.public_request(Method::GET, "health", &[])?).await?;
        Ok(())
    }

    /// Check if the API is ready to serve requests.
    pub async fn ready(&self) -> Result<(), Error> {
        stream(self.public_request(Method::GET, "ready", &[])?).await?;
        Ok(())
    }

    pub(crate) fn request(
        &self,
        method: Method,
        resource: &str,
        path: &[&str],
    ) -> Result<RequestBuilder, Error> {
        let request = self.public_request(method, resource, path)?;
        if self.api_key.is_empty() {
            return Err(Error::Unauthorized);
        }
        Ok(request.bearer_auth(&self.api_key))
    }

    pub(crate) fn public_request(
        &self,
        method: Method,
        resource: &str,
        path: &[&str],
    ) -> Result<RequestBuilder, Error> {
        let mut url = Url::parse(&self.api_url).map_err(|_| Error::InvalidUrl)?;
        if !matches!(url.scheme(), "http" | "https")
            || !url.username().is_empty()
            || url.password().is_some()
            || url.query().is_some()
            || url.fragment().is_some()
        {
            return Err(Error::InvalidUrl);
        }
        {
            let mut segments = url.path_segments_mut().map_err(|_| Error::InvalidUrl)?;
            for part in resource.split('/').chain(path.iter().copied()) {
                if matches!(part, "" | "." | "..") || part.contains(['/', '\\']) {
                    return Err(Error::InvalidPath);
                }
                segments.push(part);
            }
        }
        Ok(self.http.request(method, url))
    }
}
