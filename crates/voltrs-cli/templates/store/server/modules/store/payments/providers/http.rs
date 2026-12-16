use voltrs::prelude::*;

/// One HTTP client for every provider: it keeps connections alive and verifies TLS with rustls.
pub fn client() -> reqwest::Client {
    static CLIENT: std::sync::OnceLock<reqwest::Client> = std::sync::OnceLock::new();
    CLIENT
        .get_or_init(|| {
            reqwest::Client::builder().timeout(std::time::Duration::from_secs(15)).build().unwrap_or_default()
        })
        .clone()
}

/// Maps a provider failure to a 502 and logs the provider's answer; the customer sees a generic message.
pub fn provider_error(provider: &str, detail: impl std::fmt::Display) -> Error {
    voltrs::log::error(&format!("{provider}: {detail}"));
    Error::new(StatusCode::BAD_GATEWAY, "the payment provider is unavailable, try again")
}

/// Sends a request and decodes the JSON answer, turning non-2xx answers into provider errors.
pub async fn send_json(provider: &str, request: reqwest::RequestBuilder) -> Result<Value> {
    let response = request.send().await.map_err(|e| provider_error(provider, e))?;
    let status = response.status();
    let body: Value = response.json().await.map_err(|e| provider_error(provider, e))?;
    if !status.is_success() {
        return Err(provider_error(provider, format!("{status}: {body}")));
    }
    Ok(body)
}
