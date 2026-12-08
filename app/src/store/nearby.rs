//! The cameras nearby: the Bluetooth scan while the app is in the
//! foreground, the prompt that offers a camera once per power-on, and the
//! scan sheet.

use std::time::Duration;

use nsh_core::prelude::*;

use super::connect::SelectedCamera;
use super::session::now_ms;
use super::{AppState, Sheet};
use crate::domain::nearby_watch::{AdvertisedPower, PRUNE_INTERVAL_MS};
use crate::domain::{CameraModel, LinkError, NearbyCamera, PeripheralId};

/// How long Add Camera looks before it says what can keep a camera away.
const SCAN_HINT_AFTER: Duration = Duration::from_secs(15);

impl AppState {
    /// The cameras nearby: those the link lists, else the scan's.
    pub fn nearby_cameras(self) -> Vec<NearbyCamera> {
        self.link()
            .listed()
            .unwrap_or_else(|| self.connect.nearby.get())
    }

    /// The model of the picked camera, as it was when it was picked; with
    /// no camera picked, the model of the camera a connect would reach.
    pub fn selected_model(self) -> Option<CameraModel> {
        match self.connect.selected.get() {
            Some(selected) => selected.model,
            None => self.nearby_model(),
        }
    }

    pub(super) fn selected_id(self) -> Option<PeripheralId> {
        self.connect
            .selected
            .with(|s| s.as_ref().map(|s| s.peripheral_id.clone()))
    }

    /// Pick the camera that a connect reaches, and keep its model from now
    /// on. A camera that has left the scan keeps the model of its last pick.
    pub(super) fn select_camera(self, peripheral_id: PeripheralId) {
        let model = self
            .nearby_cameras()
            .into_iter()
            .find(|c| c.peripheral_id == peripheral_id)
            .map(|c| c.model)
            .or_else(|| {
                self.saved.with(|cams| {
                    cams.iter()
                        .find(|c| c.peripheral_id == peripheral_id)
                        .map(|c| c.model)
                })
            })
            .or_else(|| {
                self.connect.selected.with(|s| {
                    s.as_ref()
                        .filter(|s| s.peripheral_id == peripheral_id)
                        .and_then(|s| s.model)
                })
            });
        self.connect.selected.set(Some(SelectedCamera {
            peripheral_id,
            model,
        }));
    }

    pub fn nearby_model(self) -> Option<CameraModel> {
        self.nearby_cameras()
            .first()
            .map(|c| c.model)
            .or_else(|| self.remembered().map(|r| r.model))
    }

    /// Watch for cameras nearby while the app is in the foreground: a
    /// background scan keeps the radio busy for a prompt nobody can see.
    pub(super) fn start_ble_scan(self) {
        spawn(async move {
            let mut scanning = false;
            loop {
                let active = lifecycle() == nsh_core::platform::Lifecycle::Active;
                if active && !scanning {
                    self.resume_nearby_watch(false);
                    scanning = true;
                } else if !active && scanning {
                    self.link().stop_scanning();
                    self.connect.nearby_watch.with(|w| w.borrow_mut().clear());
                    self.connect.nearby.set(Vec::new());
                    scanning = false;
                }
                if scanning {
                    let changed = self
                        .connect
                        .nearby_watch
                        .with(|w| w.borrow_mut().prune(now_ms()));
                    if changed {
                        self.publish_nearby();
                    }
                }
                timer(Duration::from_millis(PRUNE_INTERVAL_MS)).await;
            }
        });
    }

    /// Watch advertisements. Only `ask`, from a user action, may show the
    /// Bluetooth permission request.
    fn resume_nearby_watch(self, ask: bool) {
        let (tx, rx) = async_channel::unbounded();
        let remembered_id = self.remembered().map(|r| r.peripheral_id.clone());
        self.link()
            .start_scanning(tx, remembered_id.as_deref(), ask);
        // The native side keeps only the newest sender, so this task is the
        // only listener: it runs under the root, not under the page or sheet
        // that asked for the scan.
        self.spawn_task(async move {
            while let Ok(frame) = rx.recv().await {
                if frame.power == AdvertisedPower::Standby {
                    self.camera_powered_off(&frame.peripheral_id);
                }
                self.answer_peek(&frame.peripheral_id, frame.power);
                let changed = self
                    .connect
                    .nearby_watch
                    .with(|w| w.borrow_mut().frame(&frame, now_ms()));
                if changed {
                    self.publish_nearby();
                }
            }
        });
    }

    /// Show the sightings and offer the nearby prompt once per power-on.
    fn publish_nearby(self) {
        let list = self
            .connect
            .nearby_watch
            .with(|w| w.borrow().sightings().to_vec());
        self.connect.nearby.set(list);
        // Only an idle, disconnected app offers a camera.
        if self.sheet().is_some() || self.camera_online() || self.connect_in_flight() {
            return;
        }
        // The camera restarted for an update: the update joins it again
        // without a prompt.
        if self.update_restart_pending() {
            let back = self
                .remembered()
                .is_some_and(|r| self.advertised_powered_on(&r.peripheral_id));
            if back {
                self.reconnect_for_update();
            }
            return;
        }
        let remembered = self.remembered().map(|r| r.peripheral_id);
        let candidate = self
            .connect
            .nearby_watch
            .with(|w| w.borrow().candidate(remembered.as_ref()));
        if let Some(camera) = candidate {
            self.suppress_nearby(&camera.peripheral_id);
            self.select_camera(camera.peripheral_id);
            self.set_sheet(Some(Sheet::Nearby));
        }
    }

    /// Keep a camera out of the nearby prompt for its current power-on.
    pub(super) fn suppress_nearby(self, peripheral_id: &PeripheralId) {
        self.connect
            .nearby_watch
            .with(|w| w.borrow_mut().suppress(peripheral_id, now_ms()));
    }

    /// Whether a fresh advertisement says this camera is on.
    pub(super) fn advertised_powered_on(self, peripheral_id: &PeripheralId) -> bool {
        self.connect.nearby_watch.with(|w| {
            w.borrow()
                .sightings()
                .iter()
                .any(|c| c.powered_on && c.peripheral_id == *peripheral_id)
        })
    }

    pub fn dismiss_nearby(self) {
        if let Some(id) = self.selected_id().or_else(|| {
            self.nearby_cameras()
                .first()
                .map(|c| c.peripheral_id.clone())
        }) {
            self.suppress_nearby(&id);
        }
        self.set_sheet(None);
    }

    pub fn open_scan(self) {
        let link = self.link();
        if let Some(camera) = link.fixed_camera() {
            self.select_camera(camera);
            self.start_connect();
            return;
        }
        if link.bluetooth_unavailable() {
            self.set_sheet(Some(Sheet::ConnectError(LinkError::BluetoothUnavailable)));
            return;
        }
        // The first scan the user asks for may show the permission request.
        self.resume_nearby_watch(true);
        self.connect.scan_list_pinned.set(false);
        self.set_sheet(Some(Sheet::Scan));
        self.connect.scan_slow.set(false);
        let opened = self.connect.scan_opened.with(|n| {
            n.set(n.get() + 1);
            n.get()
        });
        spawn(async move {
            timer(SCAN_HINT_AFTER).await;
            if self.connect.scan_opened.with(|n| n.get()) == opened
                && self.sheet() == Some(Sheet::Scan)
            {
                self.connect.scan_slow.set(true);
            }
        });
    }

    /// Add Camera has looked for a while (demo screens).
    #[cfg(demo)]
    pub(crate) fn seed_scan_slow(self) {
        self.connect.scan_slow.set(true);
    }

    /// Add Camera has found no camera for [`SCAN_HINT_AFTER`]: its list
    /// says what keeps a camera from showing.
    pub fn scan_slow(self) -> bool {
        self.connect.scan_slow.get() && self.nearby_cameras().is_empty()
    }

    /// Add Camera shows the camera list even when it has one camera.
    pub fn pin_scan_list(self) {
        self.connect.scan_list_pinned.set(true);
    }

    pub fn scan_list_pinned(self) -> bool {
        self.connect.scan_list_pinned.get()
    }

    /// Spawn a light poll loop: a scan notices that Bluetooth went away.
    pub fn ensure_ticker(self) {
        spawn(async move {
            loop {
                timer(Duration::from_millis(150)).await;
                if self.frozen() {
                    continue;
                }
                if self.sheet() == Some(Sheet::Scan) && self.link().bluetooth_unavailable() {
                    self.set_sheet(Some(Sheet::ConnectError(LinkError::BluetoothUnavailable)));
                }
            }
        });
    }
}
