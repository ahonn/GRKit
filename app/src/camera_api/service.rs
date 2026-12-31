//! The GRKit service of the camera: the readiness probe of a connect and of
//! the link check, the reads that a connect makes, and the end of a
//! session.

use std::time::Duration;

use grkit_protocol::routes;
use nsh_core::prelude::*;

use crate::domain::{
    CameraModel, CameraStatus, LinkError, PackageInfo, PackageMapError, Probe,
    bluetooth_off_with_camera, classify_props, in_ble_startup, installed_to_models, parse_props,
};

use super::{camera_http_base, client::ServiceClient};
use crate::domain::TransportError;

const REQUEST_TIMEOUT: Duration = Duration::from_secs(3);

/// One GET of the GRKit service within `timeout`, whatever its status.
async fn service_get(
    path: &str,
    timeout: Duration,
) -> Result<nsh_core::element::HttpResponse, TransportError> {
    ServiceClient::new(timeout)
        .answer("GET", path, Vec::new(), &[])
        .await
}

/// One GET of the camera's own HTTP API (port 80) at `url`.
async fn camera_api_get(url: String) -> Result<nsh_core::element::HttpResponse, TransportError> {
    super::camera_request("GET", url, Vec::new(), REQUEST_TIMEOUT, &[]).await
}

/// A valid GRKit props answer is stronger evidence than iOS association
/// bookkeeping: the check inside a join, which takes its turn at the service
/// like any request.
#[cfg(target_os = "ios")]
pub(crate) async fn service_ready() -> bool {
    match service_get(routes::PROPS, REQUEST_TIMEOUT).await {
        Ok(response) => classify_props(response.status(), &response.text()) == Probe::Reachable,
        Err(e) => {
            app_warn!("HTTP props unreachable: {e:?}");
            false
        }
    }
}

/// GET `/v1/props` and map installed GRKit into UI models.
pub async fn read_package(
    fallback_model: CameraModel,
) -> Result<(CameraStatus, PackageInfo), LinkError> {
    read_package_within(fallback_model, REQUEST_TIMEOUT).await
}

/// [`read_package`] with one request bounded by `timeout`.
pub async fn read_package_within(
    fallback_model: CameraModel,
    timeout: Duration,
) -> Result<(CameraStatus, PackageInfo), LinkError> {
    app_info!("HTTP read props at {}", camera_http_base());
    // No answer over HTTP is a failed check of the camera, not a lost
    // Bluetooth link.
    let response = service_get(routes::PROPS, timeout)
        .await
        .map_err(|_| LinkError::VerifyFailed)?;
    if crate::domain::should_retry_status(response.status()) {
        return Err(LinkError::CardNotReady);
    }
    if !response.ok() {
        return Err(LinkError::Http(format!("props HTTP {}", response.status())));
    }
    if service_needs_newer_app().await {
        return Err(LinkError::AppTooOld);
    }
    let text = response.text();
    let props = parse_props(&text).map_err(|e| {
        app_warn!("HTTP props parse failed len={} err={e}", text.len());
        LinkError::Http(format!("props body ({} bytes): {e}", text.len()))
    })?;
    let Some(version) = props.grkit.version.as_deref().filter(|v| !v.is_empty()) else {
        app_warn!(
            "HTTP props without a GRKit version: {}",
            text.chars().take(600).collect::<String>()
        );
        return Err(LinkError::NeedsGrkit);
    };
    let (camera, info) = installed_to_models(version, props.camera.as_ref(), fallback_model)
        .map_err(|e| match e {
            PackageMapError::NeedsGrkit => LinkError::NeedsGrkit,
        })?;
    Ok((
        CameraStatus {
            camera,
            powered_on: true,
            device_id: props.device_id,
        },
        info,
    ))
}

/// The service speaks a newer protocol than this app (`GET /v1/ping`). A
/// service that does not answer the ping is not newer.
async fn service_needs_newer_app() -> bool {
    match service_get(routes::PING, REQUEST_TIMEOUT).await {
        Ok(response) if response.ok() => crate::domain::needs_newer_app(&response.text()),
        _ => false,
    }
}

/// Whether the camera's own HTTP API (port 80) answers.
#[cfg_attr(not(any(target_os = "ios", target_os = "android")), allow(dead_code))]
pub(crate) async fn camera_api_answers() -> bool {
    probe_camera_api(&camera_http_base()).await
}

/// The host of the camera in a GRKit service base URL.
fn camera_host(base: &str) -> Option<&str> {
    base.strip_prefix("http://")
        .and_then(|rest| rest.split('/').next())
        .and_then(|authority| authority.split(':').next())
}

/// Ask the camera's own API (port 80) to end the session: `wlan/finish`
/// closes its access point, `finish` turns it off. Returns whether the camera
/// accepted. GR III and IIIx may reject the power off.
pub(crate) async fn camera_finish(power_off: bool) -> bool {
    let Some(host) = camera_host(&camera_http_base()).map(str::to_owned) else {
        return false;
    };
    let (path, budget) = if power_off {
        ("device/finish", POWER_OFF_TIMEOUT)
    } else {
        ("device/wlan/finish", FINISH_WLAN_TIMEOUT)
    };
    let url = format!("http://{host}/v1/{path}");
    match super::camera_request("POST", url, Vec::new(), budget, &[]).await {
        Ok(response) if response.ok() => {
            serde_json::from_str::<serde_json::Value>(&response.text())
                .map(|body| {
                    body.get("errCode")
                        .and_then(|c| c.as_i64())
                        .is_none_or(|c| c == 200)
                })
                .unwrap_or(true)
        }
        Ok(response) => {
            app_info!("camera {path} answered {}", response.status());
            false
        }
        Err(error) => {
            app_info!("camera {path} failed: {error}");
            false
        }
    }
}

/// Whether the camera's Bluetooth goes off when the camera turns off, so that
/// no Bluetooth wake reaches it (`bluetooth_off_with_camera`).
pub(crate) async fn bluetooth_goes_off() -> bool {
    let Some(host) = camera_host(&camera_http_base()).map(str::to_owned) else {
        return false;
    };
    let goes_off = match camera_api_get(format!("http://{host}/v1/props")).await {
        Ok(response) if response.ok() => bluetooth_off_with_camera(&response.text()),
        _ => None,
    };
    app_info!("camera Bluetooth goes off with the camera: {goes_off:?}");
    goes_off == Some(true)
}

/// The time the camera gets to answer a request to close its access point.
const FINISH_WLAN_TIMEOUT: Duration = Duration::from_secs(2);
/// The time the camera gets to answer a power off.
const POWER_OFF_TIMEOUT: Duration = Duration::from_secs(3);

/// Logs whether the camera's own HTTP API (port 80) answers, to tell a
/// missing GRKit service from a network the phone cannot reach.
/// A camera that a Bluetooth wake started stays in `bleStartup`, with its
/// screen off. Switch it to playback through its own API, as the camera
/// app does after a wake; the camera accepts the switch only from
/// `bleStartup`.
pub(crate) async fn leave_ble_startup() {
    let base = camera_http_base();
    let Some(host) = camera_host(&base) else {
        return;
    };
    let in_startup = match camera_api_get(format!("http://{host}/v1/props")).await {
        Ok(response) if response.ok() => in_ble_startup(&response.text()),
        _ => false,
    };
    app_info!("camera in bleStartup: {in_startup}");
    if !in_startup {
        return;
    }
    let url = format!("http://{host}/v1/params/device");
    let headers = [(
        "Content-Type",
        "application/x-www-form-urlencoded".to_owned(),
    )];
    for attempt in 1..=PLAYBACK_SWITCH_ATTEMPTS {
        match super::camera_request(
            "PUT",
            url.clone(),
            b"operationMode=playback".to_vec(),
            REQUEST_TIMEOUT,
            &headers,
        )
        .await
        {
            // The camera answers a refusal with HTTP 200 and its errCode.
            Ok(response) if response.ok() && accepted(&response.text()) => {
                app_info!("camera switched to playback (attempt {attempt})");
                return;
            }
            Ok(response) => app_warn!("playback switch HTTP {}", response.status()),
            Err(e) => app_warn!("playback switch failed: {e}"),
        }
        timer(PLAYBACK_SWITCH_RETRY).await;
    }
}

fn accepted(body: &str) -> bool {
    serde_json::from_str::<serde_json::Value>(body)
        .ok()
        .and_then(|b| b.get("errCode").and_then(|c| c.as_i64()))
        .is_none_or(|code| code == 200)
}

const PLAYBACK_SWITCH_ATTEMPTS: u32 = 3;
const PLAYBACK_SWITCH_RETRY: Duration = Duration::from_millis(500);

async fn probe_camera_api(base: &str) -> bool {
    let Some(host) = camera_host(base) else {
        return false;
    };
    match camera_api_get(format!("http://{host}/v1/props")).await {
        Ok(response) if response.ok() => {
            serde_json::from_str::<serde_json::Value>(&response.text())
                .is_ok_and(|body| body.get("model").is_some() || body.get("errCode").is_some())
        }
        _ => false,
    }
}

/// `GET /v1/props` within `timeout`, parsed; `None` when the service did not
/// answer with its properties.
pub async fn read_props(timeout: Duration) -> Option<crate::domain::PropsResponse> {
    let url = format!("{}{}", camera_http_base(), routes::PROPS);
    let response = crate::platform::camera_request_now(
        "GET",
        url,
        Vec::new(),
        timeout,
        &super::transport::service_headers(&[]),
    )
    .await
    .ok()?;
    if !response.ok() {
        return None;
    }
    parse_props(&response.text()).ok()
}

/// One `GET /v1/props` within `timeout`.
pub async fn probe_props(timeout: Duration) -> Probe {
    let url = format!("{}{}", camera_http_base(), routes::PROPS);
    let response = match crate::platform::camera_request_now(
        "GET",
        url,
        Vec::new(),
        timeout,
        &super::transport::service_headers(&[]),
    )
    .await
    {
        Ok(response) => response,
        Err(error) => {
            app_info!("probe /v1/props failed: {error}");
            return Probe::Failed;
        }
    };
    let status = response.status();
    if status != 200 {
        app_info!("probe /v1/props HTTP {status}");
    }
    classify_props(status, &response.text())
}
