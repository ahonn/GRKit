//! Where the camera service is, and the turns its requests take.

use std::sync::LazyLock;

use crate::domain::{CAMERA_HTTP_BASE, TransportError};

/// Base URL for camera HTTP. In a development build, `GRKIT_CAMERA_URL`
/// overrides the on-camera default when set.
pub fn camera_http_base() -> String {
    dev_camera_url()
        .map(|s| s.trim().trim_end_matches('/').to_owned())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| CAMERA_HTTP_BASE.to_owned())
}

/// `GRKIT_CAMERA_URL`, which only a development build (`cfg(demo)`) reads.
fn dev_camera_url() -> Option<String> {
    if cfg!(demo) {
        crate::platform::config_value("GRKIT_CAMERA_URL")
    } else {
        None
    }
}

/// The camera service answers at most `MAX_CONNECTIONS` connections at
/// once; a connection beyond them waits until a request ends. The change
/// feed holds one and the link check (`platform::camera_request_now`) one,
/// so the other requests to the service take turns in the rest.
const SERVICE_SLOTS: usize = grkit_protocol::MAX_CONNECTIONS - 2;

/// The free turns at the service. A request takes one from the channel and
/// puts it back when it ends; the channel wakes the requests that wait in
/// the order they came.
static TURNS: LazyLock<(async_channel::Sender<()>, async_channel::Receiver<()>)> =
    LazyLock::new(|| {
        let (tx, rx) = async_channel::bounded(SERVICE_SLOTS);
        for _ in 0..SERVICE_SLOTS {
            tx.try_send(()).expect("the channel holds each turn");
        }
        (tx, rx)
    });

/// A turn at the camera service, given back when dropped.
struct ServiceTurn;

impl ServiceTurn {
    async fn take() -> Self {
        // The sender lives in the static, so the channel stays open.
        let _ = TURNS.1.recv().await;
        Self
    }
}

impl Drop for ServiceTurn {
    fn drop(&mut self) {
        let _ = TURNS.0.try_send(());
    }
}

/// A request to the camera. One to the GRKit service waits for its turn
/// first, and names the protocol of the app (`service_headers`); `budget`
/// counts from the send.
pub(crate) async fn camera_request(
    method: &str,
    url: String,
    body: Vec<u8>,
    budget: std::time::Duration,
    headers: &[(&str, String)],
) -> Result<nsh_core::element::HttpResponse, TransportError> {
    if !url.starts_with(&camera_http_base()) {
        return crate::platform::camera_request_now(method, url, body, budget, headers).await;
    }
    let _turn = ServiceTurn::take().await;
    let headers = service_headers(headers);
    crate::platform::camera_request_now(method, url, body, budget, &headers).await
}

/// `headers` and the protocol of the app (`APP_PROTOCOL_HEADER`), which each
/// request to the GRKit service names.
pub(crate) fn service_headers<'a>(headers: &[(&'a str, String)]) -> Vec<(&'a str, String)> {
    std::iter::once((
        grkit_protocol::APP_PROTOCOL_HEADER,
        crate::domain::SERVICE_PROTOCOL.to_string(),
    ))
    .chain(headers.iter().cloned())
    .collect()
}
