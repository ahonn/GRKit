//! The link to a camera: how the app finds a camera, reaches it, checks that
//! it still answers, and lets it go. [`CameraLink`] is the one way in, as
//! `camera_api::CameraApi` is for what the camera holds. Three links
//! implement it:
//!
//! - [`NativeLink`]: the phone's Bluetooth and Wi-Fi (`platform`);
//! - [`HttpOnlyLink`]: HTTP alone to `GRKIT_CAMERA_URL`, in a development
//!   build (`cfg(demo)`);
//! - the demo camera's link (`dev::SimulatedLink`).
//!
//! The camera service half of a link (probes, the reads of a connect, the
//! end of a session over the camera's own API) defaults to HTTP at
//! `camera_api::camera_http_base`; the demo camera answers it from memory.

use std::time::Duration;

use async_channel::Sender;

use crate::camera_api::{Fut, changes, service};
use crate::domain::connect_policy::NetworkSnapshot;
use crate::domain::nearby_watch::Frame;
use crate::domain::{
    CameraModel, CameraStatus, ConnectOptions, ConnectStep, LinkError, NearbyCamera, PackageInfo,
    PeripheralId, Probe, PropsResponse,
};
use crate::platform;
pub use crate::platform::Connected;

/// The steps of a connect as it reaches them.
pub type OnStep = Box<dyn FnMut(ConnectStep)>;

/// How the app finds, reaches and lets go of a camera.
pub trait CameraLink {
    // Finding a camera.

    /// The link cannot use Bluetooth (off, denied, or none in this build).
    fn bluetooth_unavailable(&self) -> bool {
        false
    }
    /// Send each advertisement frame on `frames`. Only `ask` may show the
    /// system's Bluetooth permission request. `remembered` is retrieved so a
    /// reconnect works before a fresh advertisement.
    fn start_scanning(&self, frames: Sender<Frame>, remembered: Option<&str>, ask: bool) {
        let _ = (frames, remembered, ask);
    }
    fn stop_scanning(&self) {}
    /// The cameras that the link knows without a scan; `None` for a link
    /// whose cameras come from its frames.
    fn listed(&self) -> Option<Vec<NearbyCamera>> {
        None
    }
    /// The one camera that the link reaches without a scan; a connect goes
    /// straight to it.
    fn fixed_camera(&self) -> Option<PeripheralId> {
        None
    }
    /// The app may look for the camera on the phone's network without the
    /// person asking (`AppState::auto_connect`).
    fn connects_silently(&self) -> bool {
        false
    }
    /// A saved camera is reached by the network first and a Bluetooth wake
    /// after (`domain::saved_connect`); otherwise the person picks it from
    /// the scan.
    fn wakes_saved(&self) -> bool {
        false
    }

    // What happens to the link.

    /// Send the ID of each camera whose Bluetooth link drops on
    /// `disconnects`, and a value on `network_loss` each time the phone drops
    /// the camera network. A link that hears neither drops the senders, which
    /// ends the link watch.
    fn watch(&self, disconnects: Sender<String>, network_loss: Sender<()>) {
        let _ = (disconnects, network_loss);
    }
    /// The route the phone's camera traffic takes now.
    fn network(&self) -> Fut<NetworkSnapshot> {
        Box::pin(platform::network_snapshot())
    }

    // Reaching the camera.

    /// Connect to `camera`, within `deadline` of foreground time when given.
    fn connect(
        &self,
        camera: &str,
        model_hint: CameraModel,
        options: ConnectOptions,
        deadline: Option<Duration>,
        on_step: OnStep,
    ) -> Fut<Result<Connected, LinkError>>;
    /// What must follow a connect that woke the camera, before its session
    /// starts: a woken camera waits in `bleStartup`.
    fn after_wake(&self) -> Fut<()> {
        Box::pin(service::leave_ble_startup())
    }
    /// One readiness probe of the GRKit service within `timeout`.
    fn probe(&self, timeout: Duration) -> Fut<Probe> {
        Box::pin(service::probe_props(timeout))
    }
    /// The service's properties within `timeout`; `None` when it did not
    /// answer with them.
    fn read_props(&self, timeout: Duration) -> Fut<Option<PropsResponse>> {
        Box::pin(service::read_props(timeout))
    }
    /// The camera and its GRKit, read within `timeout`.
    fn read_camera(
        &self,
        model: CameraModel,
        timeout: Duration,
    ) -> Fut<Result<(CameraStatus, PackageInfo), LinkError>> {
        Box::pin(service::read_package_within(model, timeout))
    }
    /// The change stream of the connected camera; `None` where the build or
    /// the link has none.
    fn change_stream(&self) -> Option<changes::ChangeStream> {
        changes::supported().then(|| changes::open(&crate::camera_api::camera_http_base()))
    }

    // Letting the camera go.

    /// Close the camera's access point, or turn the camera off, over its own
    /// API. Whether the camera took it.
    fn finish(&self, power_off: bool) -> Fut<bool> {
        Box::pin(service::camera_finish(power_off))
    }
    /// The same over Bluetooth, when the camera's API did not take it. Best
    /// effort and bounded.
    fn end_session_over_bluetooth(&self, camera: &str, power_off: bool) -> Fut<bool> {
        let _ = (camera, power_off);
        Box::pin(std::future::ready(false))
    }
    /// The session ended: drop the Bluetooth link the connect kept, so the
    /// camera advertises again. Its access point and the phone's Wi-Fi stay.
    fn release(&self, camera: &str) {
        let _ = camera;
    }
}

/// The phone's Bluetooth and Wi-Fi.
pub struct NativeLink;

impl CameraLink for NativeLink {
    fn bluetooth_unavailable(&self) -> bool {
        platform::bluetooth_unavailable()
    }

    fn start_scanning(&self, frames: Sender<Frame>, remembered: Option<&str>, ask: bool) {
        platform::start_scanning(frames, remembered, ask);
    }

    fn stop_scanning(&self) {
        platform::stop_scanning();
    }

    fn connects_silently(&self) -> bool {
        true
    }

    fn wakes_saved(&self) -> bool {
        true
    }

    fn watch(&self, disconnects: Sender<String>, network_loss: Sender<()>) {
        platform::watch_disconnects(disconnects);
        platform::watch_network_loss(network_loss);
    }

    fn connect(
        &self,
        camera: &str,
        model_hint: CameraModel,
        options: ConnectOptions,
        deadline: Option<Duration>,
        mut on_step: OnStep,
    ) -> Fut<Result<Connected, LinkError>> {
        let camera = camera.to_owned();
        Box::pin(async move {
            platform::connect_camera(&camera, model_hint, options, deadline, &mut on_step).await
        })
    }

    fn end_session_over_bluetooth(&self, camera: &str, power_off: bool) -> Fut<bool> {
        let camera = camera.to_owned();
        Box::pin(async move { platform::end_session_over_bluetooth(&camera, power_off).await })
    }

    fn release(&self, camera: &str) {
        platform::release_link(camera);
    }
}

/// HTTP alone to the camera service at `GRKIT_CAMERA_URL`: no Bluetooth
/// and no Wi-Fi join (the iOS simulator, a local server). A connect runs
/// the shared flow against the URL.
#[cfg(demo)]
pub struct HttpOnlyLink;

#[cfg(demo)]
impl CameraLink for HttpOnlyLink {
    fn fixed_camera(&self) -> Option<PeripheralId> {
        Some(platform::DEV_CAMERA.into())
    }

    fn connect(
        &self,
        _camera: &str,
        model_hint: CameraModel,
        _options: ConnectOptions,
        deadline: Option<Duration>,
        mut on_step: OnStep,
    ) -> Fut<Result<Connected, LinkError>> {
        Box::pin(
            async move { platform::connect_over_http(model_hint, deadline, &mut on_step).await },
        )
    }
}

/// The link of a build that talks to a real camera: the development URL
/// when a development build has `GRKIT_CAMERA_URL`, else the phone's own.
pub fn real() -> std::rc::Rc<dyn CameraLink> {
    #[cfg(demo)]
    if crate::camera_api::has_dev_camera_url() {
        app_info!(
            "GRKIT_CAMERA_URL set; no Bluetooth ({})",
            crate::camera_api::camera_http_base()
        );
        return std::rc::Rc::new(HttpOnlyLink);
    }
    std::rc::Rc::new(NativeLink)
}
