//! The phone's own services: the Bluetooth and Wi-Fi link to a camera,
//! system alerts and settings, and the HTTP and socket transport (and on
//! Android the host's storage of the saved cameras). Each OS module (`ios`, `android`, and `stub` for the desktop)
//! has the same functions; this module forwards to the one it builds for.
//! The camera service's clients over that transport are in `camera_api`.

#[cfg(target_os = "android")]
mod android;
#[cfg(not(target_os = "android"))]
mod generic;
#[cfg(target_os = "ios")]
mod ios;
#[cfg(not(any(target_os = "ios", target_os = "android")))]
mod stub;

pub(crate) mod link_support;

#[cfg(target_os = "android")]
use android as imp;
#[cfg(target_os = "ios")]
use ios as imp;
#[cfg(not(any(target_os = "ios", target_os = "android")))]
use stub as imp;

use std::cell::Cell;
use std::io;
use std::net::{SocketAddr, TcpStream};
use std::rc::Rc;
use std::time::Duration;

#[cfg(demo)]
use crate::domain::BoxFut;
use crate::domain::connect_policy::NetworkSnapshot;
use crate::domain::nearby_watch::Frame;
use crate::domain::{
    CameraModel, CameraStatus, ConnectOptions, ConnectReport, ConnectStep, LinkError, PackageInfo,
    RememberedCamera,
};

/// Registers the app's native views on an iOS surface (`lib.rs`).
#[cfg(target_os = "ios")]
pub(crate) fn register_ios_components(components: &nsh_platform_ios::Components) {
    ios::activity::register(components);
}

/// A text alert that asks for a name.
#[cfg_attr(not(target_os = "android"), allow(dead_code))]
pub(crate) struct NamePrompt {
    pub title: String,
    pub message: String,
    pub value: String,
    pub max: usize,
    /// An empty name is a valid answer (a recipe then takes its automatic
    /// name).
    pub allow_empty: bool,
    pub save: String,
    pub cancel: String,
}

/// Ask for a name in the platform's own alert: the text on Save, `None` on
/// Cancel.
pub(crate) async fn ask_name(prompt: NamePrompt) -> Option<String> {
    imp::ask_name(prompt).await
}

/// A link for the system share sheet: its title, and the PNG of the cover as
/// the preview where the platform shows one.
#[cfg_attr(not(any(target_os = "ios", target_os = "android")), allow(dead_code))]
pub(crate) struct ShareSheet {
    pub url: String,
    pub title: String,
    #[cfg_attr(not(target_os = "ios"), allow(dead_code))]
    pub image: Option<Vec<u8>>,
}

/// Opens the system share sheet with a link: false where the platform has
/// none, and the caller copies the link instead.
pub(crate) async fn share_sheet(sheet: ShareSheet) -> bool {
    imp::share_sheet(sheet).await
}

/// A connected camera.
pub struct Connected {
    pub status: CameraStatus,
    pub package: PackageInfo,
    /// The record a saved connect reaches the camera by; `None` for a camera
    /// the phone does not save (the demo camera).
    pub remembered: Option<RememberedCamera>,
    /// What the attempt taught the warm-up learner; none for a connect
    /// without a Wi-Fi join.
    pub report: Option<ConnectReport>,
}

impl Connected {
    /// A camera that a Bluetooth wake and a Wi-Fi join reached.
    fn joined(report: ConnectReport) -> Self {
        let remembered = RememberedCamera::new(
            report.setup.peripheral_id.clone(),
            report.status.camera.model,
            report.setup.credentials.ssid.clone(),
        )
        .with_device_id(report.status.device_id.clone());
        Self {
            status: report.status.clone(),
            package: report.package.clone(),
            remembered: Some(remembered),
            report: Some(report),
        }
    }
}

/// True when the central has reported that Bluetooth cannot be used (e.g. simulator Unsupported).
pub fn bluetooth_unavailable() -> bool {
    imp::bluetooth_unavailable()
}

/// The saved cameras in the host's storage, the most recent first
/// (`records::PhoneRecords`).
#[cfg(target_os = "android")]
pub fn load_saved() -> Vec<RememberedCamera> {
    imp::load_saved()
}

#[cfg(target_os = "android")]
pub fn save_saved(cameras: &[RememberedCamera]) -> Result<(), String> {
    imp::save_saved(cameras)
}

/// End the session over Bluetooth, when the camera's API did not: close the
/// camera's access point, or turn the camera off. Best effort and bounded.
pub async fn end_session_over_bluetooth(peripheral_id: &str, power_off: bool) -> bool {
    imp::end_session(peripheral_id, power_off).await
}

/// Start scanning for nearby cameras. Each advertisement frame is pushed on `tx`.
/// When `remembered_id` is set, retrieve that peripheral so reconnect works before a fresh advertisement.
/// Only `ask` may show the system's Bluetooth permission request: a scan
/// without it waits until the user has allowed Bluetooth.
pub fn start_scanning(tx: async_channel::Sender<Frame>, remembered_id: Option<&str>, ask: bool) {
    imp::start_scanning(tx, remembered_id, ask);
}

/// Sends the id of each camera that disconnects on `tx`.
pub fn watch_disconnects(tx: async_channel::Sender<String>) {
    imp::watch_disconnects(tx);
}

/// Sends a value on `tx` each time the phone drops the camera network the
/// app requested. Only Android reports this; elsewhere the probes notice.
pub fn watch_network_loss(tx: async_channel::Sender<()>) {
    imp::watch_network_loss(tx);
}

/// The route the phone's camera traffic takes now.
pub async fn network_snapshot() -> NetworkSnapshot {
    imp::network_snapshot().await
}

/// Stop an active scan.
pub fn stop_scanning() {
    imp::stop_scanning();
}

/// The camera session ended: drop the Bluetooth link the connect kept, so the
/// camera advertises again and the nearby watch sees it power off and on.
/// The camera's access point and the phone's Wi-Fi are left as they are.
pub fn release_link(peripheral_id: &str) {
    imp::release_link(peripheral_id);
}

/// How the caller ended a connect attempt that had not returned: a cancel,
/// unless its time ran out. The attempt's native teardown reads it when it is
/// dropped: a cancel closes the camera's access point, a timeout leaves it
/// on.
#[derive(Clone, Default)]
pub(crate) struct AttemptEnd(Rc<Cell<bool>>);

impl AttemptEnd {
    /// The attempt is dropped because its time ran out.
    #[cfg_attr(not(any(target_os = "ios", target_os = "android")), allow(dead_code))]
    pub(crate) fn timed_out(&self) -> bool {
        self.0.get()
    }

    fn time_out(&self) {
        self.0.set(true);
    }
}

/// Full connect: Bluetooth wake, Wi-Fi join, then status and package.
/// `deadline` bounds the attempt in foreground time; the step it was on
/// when the time ran out names the timeout.
pub async fn connect_camera(
    peripheral_id: &str,
    model_hint: CameraModel,
    options: ConnectOptions,
    deadline: Option<Duration>,
    on_step: &mut dyn FnMut(ConnectStep),
) -> Result<Connected, LinkError> {
    let end = AttemptEnd::default();
    let last = Cell::new(ConnectStep::Bluetooth);
    let mut steps = |step| {
        last.set(step);
        on_step(step);
    };
    let attempt = imp::connect_camera(peripheral_id, model_hint, options, &mut steps, end.clone());
    within(deadline, &end, &last, attempt)
        .await
        .map(Connected::joined)
}

/// The peripheral ID of the camera of a development URL.
#[cfg(demo)]
pub(crate) const DEV_CAMERA: &str = "dev-url";

/// Skip Bluetooth and Wi-Fi: the connect flow against
/// `camera_api::camera_http_base`, as on the camera network.
#[cfg(demo)]
pub(crate) async fn connect_over_http(
    model_hint: CameraModel,
    deadline: Option<Duration>,
    on_step: &mut dyn FnMut(ConnectStep),
) -> Result<Connected, LinkError> {
    app_info!(
        "connect HTTP-only against {}",
        crate::camera_api::camera_http_base()
    );
    let last = Cell::new(ConnectStep::Bluetooth);
    let mut steps = |step| {
        last.set(step);
        on_step(step);
    };
    let mut transport = link_support::ServiceTransport(HttpOnly::new(model_hint));
    let attempt = crate::domain::run_connect(
        &mut transport,
        DEV_CAMERA,
        ConnectOptions::default(),
        &mut steps,
    );
    let report = within(deadline, &AttemptEnd::default(), &last, attempt).await?;
    Ok(Connected {
        remembered: Some(RememberedCamera::new(
            DEV_CAMERA,
            report.status.camera.model,
            "dev".to_owned(),
        )),
        status: report.status,
        package: report.package,
        report: None,
    })
}

/// The radio of a development URL: no Bluetooth and no join, a camera
/// network route, and wall-clock time.
#[cfg(demo)]
struct HttpOnly {
    model: CameraModel,
    started: std::time::Instant,
}

#[cfg(demo)]
impl HttpOnly {
    fn new(model: CameraModel) -> Self {
        Self {
            model,
            started: std::time::Instant::now(),
        }
    }
}

#[cfg(demo)]
impl link_support::Radio for HttpOnly {
    fn ble_setup(
        &mut self,
        peripheral_id: &str,
    ) -> BoxFut<'_, Result<crate::domain::BleSetup, LinkError>> {
        let setup = crate::domain::BleSetup {
            peripheral_id: peripheral_id.to_owned(),
            model: self.model,
            powered_on_already: true,
            credentials: crate::domain::WifiCredentials {
                ssid: "dev".into(),
                passphrase: String::new(),
            },
            ap_ready: true,
        };
        Box::pin(async { Ok(setup) })
    }

    fn wait_foreground(&mut self) -> BoxFut<'_, ()> {
        Box::pin(async {})
    }

    fn join_wifi(
        &mut self,
        _creds: &crate::domain::WifiCredentials,
        _force: bool,
    ) -> BoxFut<'_, Result<crate::domain::Join, LinkError>> {
        Box::pin(async { Ok(crate::domain::Join::Joined) })
    }

    fn network(&mut self) -> BoxFut<'_, NetworkSnapshot> {
        // A lease of the camera network: the flow reads the service as on it.
        Box::pin(async {
            NetworkSnapshot {
                wifi: true,
                address: Some(std::net::Ipv4Addr::new(192, 168, 0, 2)),
            }
        })
    }

    fn clock(&mut self) -> Duration {
        self.started.elapsed()
    }
}

/// Await `attempt`, within `deadline` of foreground time when one is given.
/// At the deadline, `end` says so and the attempt is dropped; the step it was
/// on (`last`) names the timeout.
async fn within<T>(
    deadline: Option<Duration>,
    end: &AttemptEnd,
    last: &Cell<ConnectStep>,
    attempt: impl std::future::Future<Output = Result<T, LinkError>>,
) -> Result<T, LinkError> {
    use futures_util::future::{Either, select};
    let Some(deadline) = deadline else {
        return attempt.await;
    };
    match select(Box::pin(attempt), Box::pin(foreground_deadline(deadline))).await {
        Either::Left((result, _)) => result,
        Either::Right((_, attempt)) => {
            end.time_out();
            drop(attempt);
            Err(match last.get() {
                ConnectStep::Wifi => LinkError::WifiJoinTimeout,
                _ => LinkError::BleTimeout,
            })
        }
    }
}

/// Resolves after `limit` of foreground time.
async fn foreground_deadline(limit: Duration) {
    let start = link_support::foreground_clock();
    loop {
        nsh_core::prelude::timer(Duration::from_millis(250)).await;
        if link_support::foreground_clock() - start >= limit {
            return;
        }
    }
}

/// Open this app's page in the system settings (permissions, Local Network).
pub async fn open_app_settings() {
    imp::open_app_settings().await;
}

/// Bound a platform operation even when its native completion never arrives.
pub(crate) async fn with_timeout<T>(
    future: impl std::future::Future<Output = T>,
    duration: Duration,
) -> Option<T> {
    use futures_util::future::{Either, select};
    match select(
        Box::pin(future),
        Box::pin(nsh_core::prelude::timer(duration)),
    )
    .await
    {
        Either::Left((value, _)) => Some(value),
        Either::Right(_) => None,
    }
}

/// A build setting that the host passes in: the debuggable Android host
/// injects them without changing the process environment. `None` elsewhere.
pub(crate) fn host_config(name: &str) -> Option<String> {
    imp::config(name)
}

/// A build setting: from the host ([`host_config`]), else from the process
/// environment.
pub(crate) fn config_value(name: &str) -> Option<String> {
    host_config(name).or_else(|| std::env::var(name).ok())
}

/// A request to the camera over the phone's own HTTP stack, without waiting
/// for a turn at the service (`camera_api::camera_request` waits): the link
/// check, which must not wait behind a slow read. On Android it goes over
/// the network that the app requested for the camera.
pub(crate) async fn camera_request_now(
    method: &str,
    url: String,
    body: Vec<u8>,
    budget: Duration,
    headers: &[(&str, String)],
) -> Result<nsh_core::element::HttpResponse, crate::domain::TransportError> {
    imp::camera_request(method, url, body, budget, headers).await
}

/// A TCP connection to the camera within `timeout`: on Android over the
/// camera network that the app requested, which is not the default route.
pub(crate) fn connect_socket(address: SocketAddr, timeout: Duration) -> io::Result<TcpStream> {
    imp::connect_socket(address, timeout)
}
