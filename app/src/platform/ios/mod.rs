//! iOS Bluetooth central, Wi-Fi join, and the system's sheets and alerts.

pub mod activity;
pub mod ble;
pub mod link;
mod local_network;
pub mod name_prompt;
pub mod network_path;
pub mod review;
pub mod share;
pub mod wifi;

pub(super) use super::generic::{
    camera_request, config, connect_socket, network_snapshot, open_app_settings, watch_network_loss,
};
pub(super) use ble::{
    bluetooth_unavailable, end_session, release_link, start_scanning, stop_scanning,
    watch_disconnects,
};
pub(super) use link::connect as connect_camera;
pub(super) use name_prompt::ask as ask_name;
pub(super) use review::request as request_review;
pub(super) use share::share as share_sheet;
