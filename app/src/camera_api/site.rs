//! The release site: its address, and the files of the official Look
//! catalog. The release (`release`) and the share links (`share`) are on the
//! same site.

use std::{fmt, time::Duration};

use nsh_core::{platform::HttpRequest, prelude::fetch};

use crate::domain::SiteFailure;

const TIMEOUT: Duration = Duration::from_secs(15);

/// The base URL of the release site: in a development build (`cfg(demo)`),
/// `GRKIT_RELEASE_BASE` when it is set (a local release fixture,
/// `scripts/mock-release.py`); else the public site.
pub(crate) fn base() -> String {
    cfg!(demo)
        .then(|| crate::platform::config_value("GRKIT_RELEASE_BASE"))
        .flatten()
        .unwrap_or_else(|| "https://grkit.app".into())
        .trim_end_matches('/')
        .to_owned()
}

/// Why a file of the site is not there.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SiteError {
    /// The site did not answer: the phone has no Internet, or the request
    /// timed out.
    Offline(String),
    /// The site answered with this HTTP status.
    Status(u16),
    /// The file is not what the catalog says: too large, another digest,
    /// or another form.
    Invalid(String),
}

impl SiteError {
    /// Whether the site answered at all.
    pub fn failure(&self) -> SiteFailure {
        match self {
            SiteError::Offline(_) => SiteFailure::NoAnswer,
            SiteError::Status(_) | SiteError::Invalid(_) => SiteFailure::Refused,
        }
    }
}

impl fmt::Display for SiteError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SiteError::Offline(reason) => write!(f, "The site did not answer: {reason}"),
            SiteError::Status(status) => write!(f, "The site answered HTTP {status}"),
            SiteError::Invalid(reason) => f.write_str(reason),
        }
    }
}

/// The file at `path` of the site, at most `limit` bytes.
pub(crate) async fn get(path: &str, limit: usize) -> Result<Vec<u8>, SiteError> {
    let mut request =
        HttpRequest::get(format!("{}/{path}", base())).header("Cache-Control", "no-cache");
    request.follow_redirects = false;
    let response = crate::platform::with_timeout(fetch(request), TIMEOUT)
        .await
        .ok_or_else(|| SiteError::Offline(format!("Timed out downloading {path}")))?
        .map_err(|error| SiteError::Offline(error.to_string()))?;
    if !response.ok() {
        return Err(SiteError::Status(response.status()));
    }
    if response.body.len() > limit {
        return Err(SiteError::Invalid(format!("{path} exceeds its size limit")));
    }
    Ok(response.body)
}
