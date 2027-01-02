//! Camera and update flow models, and the requests and answers of the
//! camera service.
//!
//! Kept free of NSH so unit tests run without an engine.

mod advertisement;
pub mod auto_connect;
mod ble_setup;
mod camera;
pub mod camera_settings;
pub mod changes;
mod connect_flow;
pub mod connect_policy;
mod event_filter;
pub(crate) mod http_api;
pub mod images;
pub mod library;
mod link;
pub mod link_health;
pub mod look_media;
pub mod look_preview;
pub mod looks;
pub mod modules;
pub mod nearby_watch;
mod peripheral;
pub mod recipes;
pub mod release_notes;
mod remembered;
pub mod saved_connect;
pub mod service;
pub mod share;
pub mod shutdown_picture;
mod update;
mod update_api;
pub(crate) mod update_monitor;
pub use update_api::{
    JournalState, SoftwareRequestSummary, UpdateIntent, UpdateObservation, UpdateResource,
    UpdateSnapshot, observe_update, stage_error, waits,
};
pub mod uuids;
mod wifi_cred;

pub use advertisement::{Advertisement, is_supported_camera, model_from_code, parse_advertisement};
pub use ble_setup::{GattPort, run_ble_setup};
pub use camera::{Camera, CameraModel, PackageInfo};
pub use connect_flow::{
    BleSetup, ConnectOptions, ConnectReport, ConnectStep, ConnectTransport, Join,
    LocalNetworkAccess, Probe, WifiCredentials, run_connect,
};
pub use connect_policy::timing;
pub use event_filter::{ApReadyLatch, is_ble_pairing_error, matches_operation};
pub use http_api::{
    CAMERA_HTTP_BASE, PackageCamera, PackageMapError, PackageResponse, PropsResponse,
    bluetooth_off_with_camera, classify_props, in_ble_startup, installed_to_models,
    package_to_models, parse_package, parse_props, should_retry_status, version_at_least,
};
pub use link::{CameraStatus, ErrorAction, LinkError, NearbyCamera};
pub use looks::{
    Catalog, CatalogLook, CoverGroup, Look, LookError, LookFilter, LookGroup, LookSource,
    LooksSnapshot, PendingChange, group_of, parse_catalog, parse_looks, valid_name,
};
pub use peripheral::PeripheralId;
pub use remembered::{
    RememberedCamera, SAVED_MAX, decode as decode_saved, encode as encode_saved,
    remove as remove_saved, same_camera, upsert as upsert_saved,
};
pub use service::{ServiceError, TransportError};
pub use update::{
    CARD_SPARE_BYTES, ReleaseProblem, RestartStep, SERVICE_PROTOCOL, SiteFailure, UpdateError,
    UpdateKind, UpdatePhase, UpdateStep, card_shortfall, firmware_problem, needs_newer_app,
    refuses_updates, update_step,
};
pub use wifi_cred::decode_cred;

/// Move the item at `from` to `to` (an Edit move of a list). Either index
/// out of range leaves the list as it is.
pub fn move_item<T>(items: &mut Vec<T>, from: usize, to: usize) {
    if from < items.len() && to < items.len() {
        let item = items.remove(from);
        items.insert(to, item);
    }
}

/// A future that may borrow for `'a`: an operation that a flow drives
/// through its transport trait. `camera_api::Fut` is the `'static` kind.
pub type BoxFut<'a, T> = std::pin::Pin<Box<dyn std::future::Future<Output = T> + 'a>>;

/// Poll a future that is known to be ready (unit tests of the flows, whose
/// scripted transports never wait).
#[cfg(test)]
pub(crate) fn block_on_ready<T>(fut: impl std::future::Future<Output = T>) -> T {
    use std::task::{Context, Poll, Waker};
    let mut fut = std::pin::pin!(fut);
    let mut cx = Context::from_waker(Waker::noop());
    match fut.as_mut().poll(&mut cx) {
        Poll::Ready(v) => v,
        Poll::Pending => panic!("future was not ready"),
    }
}
