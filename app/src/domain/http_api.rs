//! Parse camera HTTP props/package JSON and classify readiness answers.
//!
//! The props have the shapes of the wire contract
//! (`grkit_protocol::props`); the package matches `grkit-serve`
//! (`GET /v1/update` inventory).

pub use grkit_protocol::props::{PropsCamera, PropsResponse};
use serde::Deserialize;

use super::PackageInfo;
use super::camera::{Camera, CameraModel};
use super::connect_flow::Probe;
use super::link::LinkError;

/// Base URL of the GRKit service on the camera access point.
pub const CAMERA_HTTP_BASE: &str = "http://192.168.0.1:8080";

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct PackageCamera {
    pub model: Option<String>,
    pub firmware: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct PackageResponse {
    pub version: Option<String>,
    pub modules: Option<serde_json::Value>,
    pub effects: Option<serde_json::Value>,
    pub left_out: Option<serde_json::Value>,
    /// Null when the camera's own API has not answered yet (still a valid package).
    pub camera: Option<PackageCamera>,
}

/// Parse a `/v1/props` body.
pub fn parse_props(body: &str) -> Result<PropsResponse, String> {
    serde_json::from_str(body).map_err(|e| e.to_string())
}

/// Parse an inventory package object (from `GET /v1/update`).
pub fn parse_package(body: &str) -> Result<PackageResponse, String> {
    serde_json::from_str(body).map_err(|e| e.to_string())
}

/// 503 means the card or runtime is not ready or busy, and 409 that the
/// card identity became known during the request; keep retrying within the
/// poll budget.
pub fn should_retry_status(status_code: u16) -> bool {
    matches!(status_code, 409 | 503)
}

/// Classify an answer to `GET /v1/props`, the one readiness check: the
/// connect's polls, the silent connect and the iOS check inside a join.
/// A transport failure is [`Probe::Failed`] before it gets here.
pub fn classify_props(status: u16, body: &str) -> Probe {
    if should_retry_status(status) {
        return Probe::CardNotReady;
    }
    if non_camera_answer(status, body) {
        return Probe::NotCamera;
    }
    if !(200..300).contains(&status) {
        return Probe::Failed;
    }
    match parse_props(body) {
        Ok(_) => Probe::Reachable,
        Err(error) => Probe::Fatal(LinkError::Http(format!(
            "props body ({} bytes): {error}",
            body.len()
        ))),
    }
}

/// Whether an HTTP answer is something other than camera JSON: an HTML
/// router page or another non-JSON body under 500.
fn non_camera_answer(status: u16, body: &str) -> bool {
    status < 500
        && !body.trim().is_empty()
        && !serde_json::from_str::<serde_json::Value>(body).is_ok_and(|v| v.is_object())
}

/// Whether the camera's own `/v1/props` says it is in `bleStartup`, the mode
/// a Bluetooth wake starts it in. GRKit does not load in that mode; the
/// camera loads it once switched to playback.
pub fn in_ble_startup(native_props: &str) -> bool {
    serde_json::from_str::<serde_json::Value>(native_props)
        .ok()
        .and_then(|body| {
            body.get("operationMode")
                .and_then(|m| m.as_str())
                .map(|m| m == "bleStartup")
        })
        .unwrap_or(false)
}

/// Whether the camera's own `/v1/props` says that its Bluetooth goes off with
/// the camera, so that the phone cannot turn it on again. `None` when it does
/// not say. Only GR III and GR IIIx have this setting (Bluetooth Setting,
/// Action Mode).
pub fn bluetooth_off_with_camera(native_props: &str) -> Option<bool> {
    let body: serde_json::Value = serde_json::from_str(native_props).ok()?;
    if model_from_name(body.get("model")?.as_str()?)? == CameraModel::Gr4 {
        return None;
    }
    match body.get("bleEnableCondition")?.as_str()? {
        "enableAnytime" => Some(false),
        "enablePowerOn" | "disable" => Some(true),
        _ => None,
    }
}

/// Compare dotted numeric versions (`1.7.0`). Non-numeric parts sort as 0.
pub fn version_at_least(version: &str, minimum: &str) -> bool {
    let a = parse_version_parts(version);
    let b = parse_version_parts(minimum);
    a >= b
}

fn parse_version_parts(v: &str) -> [u32; 3] {
    let mut parts = [0u32; 3];
    for (i, piece) in v.split('.').take(3).enumerate() {
        let digits: String = piece.chars().take_while(|c| c.is_ascii_digit()).collect();
        parts[i] = digits.parse().unwrap_or(0);
    }
    parts
}

/// Map installed version + camera metadata into UI models.
pub fn installed_to_models(
    version: &str,
    camera: Option<&PropsCamera>,
    fallback_model: CameraModel,
) -> Result<(Camera, PackageInfo), PackageMapError> {
    if version.trim().is_empty() {
        return Err(PackageMapError::NeedsGrkit);
    }
    let installed = version.to_owned();
    // Only GRKit 1.7.0 and later run this service, so an answer is enough:
    // the reported version is not checked again (development builds report
    // the version of their branch).
    let model = camera
        .and_then(|c| c.model.as_deref())
        .and_then(model_from_name)
        .unwrap_or(fallback_model);
    let monochrome = camera
        .and_then(|c| c.model.as_deref())
        .is_some_and(|name| name.to_ascii_uppercase().contains("MONOCHROME"));
    let firmware = camera
        .and_then(|c| c.firmware_version.clone())
        .filter(|s| !s.is_empty());
    let camera = Camera {
        model,
        monochrome,
        firmware: firmware.clone(),
        installed_version: installed.clone(),
    };
    let info = PackageInfo {
        installed,
        available: None,
        firmware,
        release_notes: String::new(),
        package_bytes: 0,
    };
    Ok((camera, info))
}

/// Map a package response into UI models. `fallback_model` is used when the
/// package omits camera info or a recognizable model string.
pub fn package_to_models(
    package: &PackageResponse,
    fallback_model: CameraModel,
) -> Result<(Camera, PackageInfo), PackageMapError> {
    let installed = package
        .version
        .clone()
        .filter(|v| !v.is_empty())
        .ok_or(PackageMapError::NeedsGrkit)?;
    let props_camera = package.camera.as_ref().map(|c| PropsCamera {
        model: c.model.clone(),
        firmware_version: c.firmware.clone(),
    });
    installed_to_models(&installed, props_camera.as_ref(), fallback_model)
}

/// Why package JSON cannot become a usable camera session.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PackageMapError {
    NeedsGrkit,
}

pub(crate) fn model_from_name(name: &str) -> Option<CameraModel> {
    let upper = name.to_ascii_uppercase();
    if upper.contains("IIIX") || upper.contains("GR3X") {
        Some(CameraModel::Gr3x)
    } else if upper.contains("IV") || upper.contains("GR4") {
        Some(CameraModel::Gr4)
    } else if upper.contains("III") || upper.contains("GR3") {
        Some(CameraModel::Gr3)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_ble_startup_needs_the_playback_switch() {
        assert!(in_ble_startup(
            r#"{"model":"RICOH GR III","operationMode":"bleStartup"}"#
        ));
        assert!(!in_ble_startup(r#"{"operationMode":"playback"}"#));
        assert!(!in_ble_startup(r#"{"model":"RICOH GR III"}"#));
        assert!(!in_ble_startup("not json"));
    }

    #[test]
    fn a_camera_tells_whether_its_bluetooth_goes_off() {
        let props = |model: &str, value: &str| {
            bluetooth_off_with_camera(
                &json!({"model": model, "bleEnableCondition": value}).to_string(),
            )
        };
        assert_eq!(props("RICOH GR III", "enableAnytime"), Some(false));
        assert_eq!(props("RICOH GR IIIx", "enablePowerOn"), Some(true));
        assert_eq!(props("RICOH GR III", "disable"), Some(true));
        assert_eq!(props("RICOH GR III", "later"), None);
        assert_eq!(props("RICOH GR IV", "enablePowerOn"), None);
        assert_eq!(
            bluetooth_off_with_camera(r#"{"model":"RICOH GR III"}"#),
            None
        );
        assert_eq!(bluetooth_off_with_camera("not json"), None);
    }

    #[test]
    fn a_monochrome_camera_has_its_own_recipes() {
        use crate::domain::recipes::family_of;
        use grkit_core::recipes::Family;
        for (name, family) in [
            ("RICOH GR IV", Family::Gr4),
            ("RICOH GR IV Monochrome", Family::Gr4Monochrome),
            ("RICOH GR III", Family::Gr3),
        ] {
            let props = PropsCamera {
                model: Some(name.into()),
                firmware_version: None,
            };
            let (camera, _) = installed_to_models("1.9.0", Some(&props), CameraModel::Gr4).unwrap();
            assert_eq!(family_of(camera.model, camera.monochrome), family, "{name}");
        }
    }

    use serde_json::json;

    const PROPS_READY: &str = r#"{"bootId":"boot-1","cardId":"card-1","camera":{"model":"RICOH GR III","firmwareVersion":"2.21"},"grkit":{"version":"1.7.0"},"storage":{"state":"ready"}}"#;
    const PACKAGE_WITH_CAMERA: &str = r#"{"version":"1.7.0","modules":[],"effects":[],"left_out":[],"camera":{"model":"RICOH GR III","firmware":"2.21"}}"#;
    const PACKAGE_CAMERA_NULL: &str = r#"{"version":"1.7.0","modules":[],"effects":[],"left_out":["LEFT_OUT.GRF"],"camera":null}"#;

    #[test]
    fn parses_props_like_service() {
        let props = parse_props(PROPS_READY).unwrap();
        assert_eq!(props.boot_id, "boot-1");
        assert_eq!(props.card_id.as_deref(), Some("card-1"));
        assert_eq!(props.grkit.version.as_deref(), Some("1.7.0"));
        assert_eq!(
            props.camera.as_ref().and_then(|c| c.model.as_deref()),
            Some("RICOH GR III")
        );
    }

    #[test]
    fn rejects_wrong_props_types_as_parse_error() {
        let err = parse_props(r#"{"bootId":1,"grkit":{"version":"1.7.0"}}"#).unwrap_err();
        assert!(!err.is_empty());
    }

    #[test]
    fn parse_failure_is_fatal_not_retry() {
        let body = r#"{"bootId":1}"#;
        match classify_props(200, body) {
            Probe::Fatal(LinkError::Http(msg)) => {
                assert!(msg.contains("props body"));
                assert!(msg.contains(&format!("{} bytes", body.len())));
            }
            other => panic!("expected Fatal, got {other:?}"),
        }
    }

    #[test]
    fn classifies_503_as_retry_card() {
        assert_eq!(
            classify_props(
                503,
                r#"{"type":"about:blank","title":"Service Unavailable","status":503,"code":"card_unavailable","detail":"The card is not ready."}"#
            ),
            Probe::CardNotReady
        );
    }

    #[test]
    fn classifies_a_changed_card_context_as_retry() {
        assert_eq!(
            classify_props(
                409,
                r#"{"type":"about:blank","title":"Conflict","status":409,"code":"context_changed","detail":"The card changed while reading properties."}"#
            ),
            Probe::CardNotReady
        );
    }

    #[test]
    fn classifies_ok_props_as_ready() {
        assert_eq!(classify_props(200, PROPS_READY), Probe::Reachable);
    }

    #[test]
    fn router_pages_are_not_camera_answers() {
        assert!(non_camera_answer(404, "<html>Not Found</html>"));
        assert!(non_camera_answer(200, "<html>login</html>"));
        assert!(!non_camera_answer(404, r#"{"errCode":404}"#));
        assert!(!non_camera_answer(502, "<html>bad gateway</html>"));
        assert!(!non_camera_answer(404, ""));
        // A router page is not a camera, and an error the service gives in
        // JSON is retried.
        assert_eq!(classify_props(200, "<html>login</html>"), Probe::NotCamera);
        assert_eq!(classify_props(404, r#"{"errCode":404}"#), Probe::Failed);
    }

    #[test]
    fn parses_package_with_camera() {
        let p = parse_package(PACKAGE_WITH_CAMERA).unwrap();
        let (cam, pkg) = package_to_models(&p, CameraModel::Gr3).unwrap();
        assert_eq!(cam.model, CameraModel::Gr3);
        assert_eq!(pkg.installed, "1.7.0");
        assert_eq!(cam.firmware.as_deref(), Some("2.21"));
    }

    #[test]
    fn null_camera_uses_fallback_model() {
        let p = parse_package(PACKAGE_CAMERA_NULL).unwrap();
        let (cam, pkg) = package_to_models(&p, CameraModel::Gr4).unwrap();
        assert_eq!(cam.model, CameraModel::Gr4);
        assert_eq!(pkg.installed, "1.7.0");
        assert_eq!(cam.firmware, None);
        assert_eq!(pkg.firmware, None);
    }

    #[test]
    fn any_answering_service_is_supported() {
        let p =
            parse_package(r#"{"version":"1.6.1","camera":{"model":"GR III","firmware":"2.00"}}"#)
                .unwrap();
        let (cam, pkg) = package_to_models(&p, CameraModel::Gr3).unwrap();
        assert_eq!(cam.installed_version, "1.6.1");
        assert_eq!(pkg.installed, "1.6.1");
    }

    #[test]
    fn null_version_needs_grkit() {
        let p = parse_package(r#"{"version":null,"camera":null}"#).unwrap();
        assert_eq!(
            package_to_models(&p, CameraModel::Gr3),
            Err(PackageMapError::NeedsGrkit)
        );
    }

    #[test]
    fn props_to_models() {
        let props = parse_props(PROPS_READY).unwrap();
        let (cam, pkg) = installed_to_models(
            props.grkit.version.as_deref().unwrap(),
            props.camera.as_ref(),
            CameraModel::Gr3,
        )
        .unwrap();
        assert_eq!(pkg.installed, "1.7.0");
        assert_eq!(cam.firmware.as_deref(), Some("2.21"));
        assert_eq!(json!(props.storage.as_ref().unwrap().state), json!("ready"));
    }

    #[test]
    fn retries_only_503() {
        assert!(should_retry_status(503));
        assert!(should_retry_status(409));
        assert!(!should_retry_status(200));
        assert!(!should_retry_status(404));
    }

    #[test]
    fn version_compare() {
        assert!(version_at_least("1.7.0", "1.7.0"));
        assert!(version_at_least("1.7.1", "1.7.0"));
        assert!(!version_at_least("1.6.9", "1.7.0"));
    }
}
