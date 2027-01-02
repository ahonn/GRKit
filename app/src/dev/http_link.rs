//! HTTP alone to the camera service at `GRKIT_CAMERA_URL`: no Bluetooth and
//! no Wi-Fi join (the iOS simulator, a local server). A connect runs the
//! shared flow against the URL, as on the camera network.

use std::cell::Cell;
use std::rc::Rc;
use std::time::{Duration, Instant};

use crate::camera_api::{Fut, camera_http_base};
use crate::domain::connect_policy::NetworkSnapshot;
use crate::domain::{
    BleSetup, BoxFut, CameraModel, ConnectOptions, ConnectStep, Join, LinkError, PeripheralId,
    RememberedCamera, WifiCredentials, run_connect,
};
use crate::link::{CameraLink, Connected, OnStep};
use crate::platform::link_support::{Radio, ServiceTransport};
use crate::platform::{AttemptEnd, within};

/// The peripheral ID of the camera of a development URL.
const DEV_CAMERA: &str = "dev-url";

/// The link of a build that talks to a real camera: HTTP alone when the
/// development build has `GRKIT_CAMERA_URL`, else the phone's own.
pub fn real_link() -> Rc<dyn CameraLink> {
    let dev_url = crate::platform::config_value("GRKIT_CAMERA_URL");
    if dev_url.is_some_and(|url| !url.trim().is_empty()) {
        app_info!(
            "GRKIT_CAMERA_URL set; no Bluetooth ({})",
            camera_http_base()
        );
        return Rc::new(HttpOnlyLink);
    }
    crate::link::real()
}

/// HTTP alone to the camera service at `GRKIT_CAMERA_URL`.
pub struct HttpOnlyLink;

impl CameraLink for HttpOnlyLink {
    fn fixed_camera(&self) -> Option<PeripheralId> {
        Some(DEV_CAMERA.into())
    }

    /// No Bluetooth reports a loss, but the senders stay open: the link
    /// check probes the service as it does on a phone.
    fn watch(
        &self,
        disconnects: async_channel::Sender<String>,
        network_loss: async_channel::Sender<()>,
    ) {
        nsh_core::prelude::spawn(async move {
            let _open = (disconnects, network_loss);
            std::future::pending::<()>().await
        });
    }

    fn connect(
        &self,
        _camera: &str,
        model_hint: CameraModel,
        _options: ConnectOptions,
        deadline: Option<Duration>,
        mut on_step: OnStep,
    ) -> Fut<Result<Connected, LinkError>> {
        Box::pin(async move { connect_over_http(model_hint, deadline, &mut on_step).await })
    }
}

/// Skip Bluetooth and Wi-Fi: the connect flow against
/// `camera_api::camera_http_base`, as on the camera network.
async fn connect_over_http(
    model_hint: CameraModel,
    deadline: Option<Duration>,
    on_step: &mut dyn FnMut(ConnectStep),
) -> Result<Connected, LinkError> {
    app_info!("connect HTTP-only against {}", camera_http_base());
    let last = Cell::new(ConnectStep::Bluetooth);
    let mut steps = |step| {
        last.set(step);
        on_step(step);
    };
    let mut transport = ServiceTransport(HttpOnly::new(model_hint));
    let attempt = run_connect(
        &mut transport,
        DEV_CAMERA,
        ConnectOptions::default(),
        &mut steps,
    );
    let report = within(deadline, &AttemptEnd::default(), &last, attempt).await?;
    Ok(Connected {
        remembered: Some(
            RememberedCamera::new(DEV_CAMERA, report.status.camera.model, "dev".to_owned())
                .with_monochrome(report.status.camera.monochrome),
        ),
        status: report.status,
        package: report.package,
        report: None,
    })
}

/// The radio of a development URL: no Bluetooth and no join, a camera
/// network route, and wall-clock time.
struct HttpOnly {
    model: CameraModel,
    started: Instant,
}

impl HttpOnly {
    fn new(model: CameraModel) -> Self {
        Self {
            model,
            started: Instant::now(),
        }
    }
}

impl Radio for HttpOnly {
    fn ble_setup(&mut self, peripheral_id: &str) -> BoxFut<'_, Result<BleSetup, LinkError>> {
        let setup = BleSetup {
            peripheral_id: peripheral_id.to_owned(),
            model: self.model,
            powered_on_already: true,
            credentials: WifiCredentials {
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
        _creds: &WifiCredentials,
        _force: bool,
    ) -> BoxFut<'_, Result<Join, LinkError>> {
        Box::pin(async { Ok(Join::Joined) })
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
