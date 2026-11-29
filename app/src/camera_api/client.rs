//! The one client of the camera's GRKit service: each request waits for its
//! turn (`transport`), and an answer of 400 or more becomes its problem
//! document (`domain::service`). The resource modules map the answers and
//! the problems into their own types.

use std::time::Duration;

use grkit_protocol::BOOT_ID_HEADER;
use nsh_core::element::HttpResponse;
use serde::{Serialize, de::DeserializeOwned};

use super::transport::{camera_http_base, camera_request};
use crate::domain::service::{ServiceError, TransportError, read_problem};

/// Requests to the service, each within `timeout`.
#[derive(Clone, Copy, Debug)]
pub(crate) struct ServiceClient {
    timeout: Duration,
}

impl ServiceClient {
    pub(crate) const fn new(timeout: Duration) -> Self {
        Self { timeout }
    }

    /// `GET path`.
    pub(crate) async fn get(&self, path: &str) -> Result<HttpResponse, ServiceError> {
        self.send("GET", path, Vec::new(), Vec::new(), None).await
    }

    /// `method path` with `body` as JSON, or no body. A change names the
    /// camera start `boot_id` that the phone read.
    pub(crate) async fn send_json<T: Serialize + ?Sized>(
        &self,
        method: &str,
        path: &str,
        body: Option<&T>,
        boot_id: Option<&str>,
    ) -> Result<HttpResponse, ServiceError> {
        let (body, headers) = match body {
            Some(body) => (
                serde_json::to_vec(body).expect("JSON encodes"),
                vec![("Content-Type", "application/json".to_owned())],
            ),
            None => (Vec::new(), Vec::new()),
        };
        self.send(method, path, body, headers, boot_id).await
    }

    /// `method path` with `body` and `headers`, such as its content type.
    pub(crate) async fn send(
        &self,
        method: &str,
        path: &str,
        body: Vec<u8>,
        mut headers: Vec<(&str, String)>,
        boot_id: Option<&str>,
    ) -> Result<HttpResponse, ServiceError> {
        if let Some(boot_id) = boot_id {
            headers.push((BOOT_ID_HEADER, boot_id.to_owned()));
        }
        let response = self.answer(method, path, body, &headers).await?;
        if response.status() >= 400 {
            let problem = read_problem(response.status(), &response.body);
            log::info!(
                "{method} {path}: HTTP {} {:?}: {}",
                problem.status,
                problem.code,
                problem.detail
            );
            return Err(ServiceError::Problem(problem));
        }
        Ok(response)
    }

    /// The answer of `method path` whatever its status, for a probe that
    /// reads the status itself.
    pub(crate) async fn answer(
        &self,
        method: &str,
        path: &str,
        body: Vec<u8>,
        headers: &[(&str, String)],
    ) -> Result<HttpResponse, TransportError> {
        let url = format!("{}{path}", camera_http_base());
        camera_request(method, url, body, self.timeout, headers).await
    }
}

/// The JSON body of an answer as `T`.
pub(crate) fn decode<T: DeserializeOwned>(response: &HttpResponse) -> Result<T, ServiceError> {
    serde_json::from_slice(&response.body).map_err(|error| ServiceError::Decode(error.to_string()))
}
