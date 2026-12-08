//! The link of the demo camera: no Bluetooth or Wi-Fi. The camera is always
//! listed nearby; a connect steps through its checklist on a timer and
//! starts the camera, and a power off advertises standby, so an update's
//! restart runs as it does with a real camera.

use std::{cell::RefCell, rc::Rc, time::Duration};

use async_channel::Sender;
use nsh_core::prelude::timer;

use super::FakeCamera;
use crate::camera_api::{CameraApi, Fut, changes::ChangeStream};
use crate::domain::connect_policy::NetworkSnapshot;
use crate::domain::nearby_watch::{AdvertisedPower, Frame};
use crate::domain::{
    CameraModel, CameraStatus, ConnectOptions, ConnectStep, LinkError, NearbyCamera, PackageInfo,
    Probe, PropsResponse,
};
use crate::link::{CameraLink, Connected, OnStep};

/// The peripheral ID of the demo camera.
pub const SIMULATED_ID: &str = "demo";
/// Its Bluetooth name.
const NAME: &str = "GR_A1B2C3";
/// How long each step of a connect takes.
const CONNECT_STEP: Duration = Duration::from_millis(250);

/// The link of the demo camera ([`FakeCamera`]).
pub struct SimulatedLink {
    camera: FakeCamera,
    /// Where the scans send frames while they run. Each watch that is still
    /// open hears a frame: a watch that a page started ends with the page.
    frames: RefCell<Vec<Sender<Frame>>>,
}

impl SimulatedLink {
    pub fn new(camera: FakeCamera) -> Rc<Self> {
        Rc::new(Self {
            camera,
            frames: RefCell::new(Vec::new()),
        })
    }

    fn model(&self) -> CameraModel {
        self.camera.config().model
    }
}

impl CameraLink for SimulatedLink {
    fn start_scanning(&self, frames: Sender<Frame>, _remembered: Option<&str>, _ask: bool) {
        let mut all = self.frames.borrow_mut();
        all.retain(|sender| !sender.is_closed());
        all.push(frames);
    }

    fn stop_scanning(&self) {
        self.frames.borrow_mut().clear();
    }

    fn listed(&self) -> Option<Vec<NearbyCamera>> {
        if self.camera.config().away {
            return Some(Vec::new());
        }
        Some(vec![NearbyCamera {
            peripheral_id: SIMULATED_ID.into(),
            model: self.model(),
            powered_on: true,
            name: Some(NAME.into()),
            rssi: Some(-45),
        }])
    }

    fn network(&self) -> Fut<NetworkSnapshot> {
        Box::pin(std::future::ready(NetworkSnapshot::default()))
    }

    fn connect(
        &self,
        _camera: &str,
        model_hint: CameraModel,
        _options: ConnectOptions,
        _deadline: Option<Duration>,
        mut on_step: OnStep,
    ) -> Fut<Result<Connected, LinkError>> {
        let camera = self.camera.clone();
        Box::pin(async move {
            for step in [
                ConnectStep::Bluetooth,
                ConnectStep::Wifi,
                ConnectStep::Version,
            ] {
                on_step(step);
                timer(CONNECT_STEP).await;
            }
            // The camera is on: an update it confirmed installs.
            camera.start();
            let (status, package) = camera.read_package(model_hint).await?;
            Ok(Connected {
                status,
                package,
                // The demo camera is not saved.
                remembered: None,
                report: None,
            })
        })
    }

    fn after_wake(&self) -> Fut<()> {
        Box::pin(std::future::ready(()))
    }

    fn probe(&self, _timeout: Duration) -> Fut<Probe> {
        Box::pin(std::future::ready(Probe::Reachable))
    }

    fn read_props(&self, _timeout: Duration) -> Fut<Option<PropsResponse>> {
        // The demo camera's link is not checked (`watch` hears nothing).
        Box::pin(std::future::ready(None))
    }

    fn read_camera(
        &self,
        model: CameraModel,
        _timeout: Duration,
    ) -> Fut<Result<(CameraStatus, PackageInfo), LinkError>> {
        self.camera.read_package(model)
    }

    fn change_stream(&self) -> Option<ChangeStream> {
        None
    }

    fn finish(&self, power_off: bool) -> Fut<bool> {
        if power_off {
            // The camera is off at once, and says so.
            let frame = Frame {
                peripheral_id: SIMULATED_ID.into(),
                model: self.model(),
                power: AdvertisedPower::Standby,
                name: Some(NAME.into()),
                rssi: Some(-45),
            };
            for frames in self.frames.borrow().iter() {
                let _ = frames.try_send(frame.clone());
            }
        }
        Box::pin(std::future::ready(true))
    }
}
