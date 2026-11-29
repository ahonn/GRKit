//! Short links of shares: the share endpoint of the site makes one from a
//! payload, and the short link host answers its payload in the redirect.
//! Both need the Internet: on the camera Wi-Fi, the phone reaches them over
//! cellular data.

use std::time::Duration;

use nsh_core::{platform::HttpRequest, prelude::fetch};

use crate::domain::share::{SHORT_HOST, ShareError, payload_of_location, share_error};
use crate::store::APP_VERSION;

const TIMEOUT: Duration = Duration::from_secs(15);

fn share_endpoint() -> String {
    let base = crate::platform::config_value("GRKIT_RELEASE_BASE")
        .unwrap_or_else(|| "https://grkit.app".into());
    format!("{}/api/share", base.trim_end_matches('/'))
}

/// The short link of `payload`, `https://s.grkit.app/<code>`.
pub async fn create(payload: Vec<u8>) -> Result<String, ShareError> {
    let request = HttpRequest::post(share_endpoint(), payload)
        .header("Content-Type", "application/octet-stream")
        .header("X-GRKit-Client", format!("app/{APP_VERSION}"));
    let response = crate::platform::with_timeout(fetch(request), TIMEOUT)
        .await
        .ok_or(ShareError::Offline)?
        .map_err(|_| ShareError::Offline)?;
    if !response.ok() {
        return Err(share_error(response.status(), &response.text()));
    }
    let value: serde_json::Value =
        serde_json::from_slice(&response.body).map_err(|e| ShareError::Service(e.to_string()))?;
    value["url"]
        .as_str()
        .filter(|url| url.contains(SHORT_HOST))
        .map(str::to_owned)
        .ok_or_else(|| ShareError::Service("no url".into()))
}

/// The payload text of the short link `code`, from its redirect. A removed or
/// unknown code redirects without a payload.
pub async fn resolve(code: &str) -> Result<String, ShareError> {
    let mut request = HttpRequest::get(format!("https://{SHORT_HOST}/{code}"));
    request.follow_redirects = false;
    let response = crate::platform::with_timeout(fetch(request), TIMEOUT)
        .await
        .ok_or(ShareError::Offline)?
        .map_err(|_| ShareError::Offline)?;
    if !(300..400).contains(&response.status()) {
        return Err(ShareError::Service(format!("HTTP {}", response.status())));
    }
    response
        .header("location")
        .and_then(payload_of_location)
        .ok_or(ShareError::Removed)
}
