//! Desktop placeholder: no Bluetooth and no camera link in this build.

use crate::domain::{CameraModel, ConnectOptions, ConnectStep, LinkError};

pub(super) use super::generic::{
    camera_request, config, connect_socket, network_snapshot, open_app_settings, watch_network_loss,
};

pub fn bluetooth_unavailable() -> bool {
    true
}

pub async fn end_session(_peripheral_id: &str, _power_off: bool) -> bool {
    false
}

pub fn start_scanning(
    _tx: async_channel::Sender<crate::domain::nearby_watch::Frame>,
    _remembered_id: Option<&str>,
    _ask: bool,
) {
}

pub fn stop_scanning() {}

pub fn release_link(_peripheral_id: &str) {}

pub fn watch_disconnects(_tx: async_channel::Sender<String>) {}

pub async fn connect_camera(
    _peripheral_id: &str,
    _model_hint: CameraModel,
    _options: ConnectOptions,
    _on_step: &mut dyn FnMut(ConnectStep),
    _end: super::AttemptEnd,
) -> Result<crate::domain::ConnectReport, LinkError> {
    Err(LinkError::BluetoothUnavailable)
}

/// No system share sheet here: the app copies the link.
pub async fn share_sheet(_sheet: super::ShareSheet) -> bool {
    false
}

/// No store here.
pub async fn request_review() {}

/// No system text alert here. Tests of a development build (`cfg(demo)`)
/// answer through `GRKIT_TEST_NAME`; `<keep>` saves the text the alert
/// opened with.
pub async fn ask_name(prompt: super::NamePrompt) -> Option<String> {
    if !cfg!(demo) {
        return None;
    }
    let answer = std::env::var("GRKIT_TEST_NAME").ok()?;
    Some(if answer == "<keep>" {
        prompt.value
    } else {
        answer
    })
}
