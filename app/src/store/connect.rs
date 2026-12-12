//! Connect attempts: a new camera over Bluetooth, the remembered camera
//! through the network first and a Bluetooth wake after, and silent
//! connects when the phone may already be on the camera network. Also the
//! saved cameras that a connect reaches, and the state of the link.

use std::{
    cell::{Cell, RefCell},
    time::{Duration, Instant},
};

use nsh_core::prelude::*;

use super::session::{SessionEvent, now_ms};
use super::{AppState, Sheet};
use crate::domain::auto_connect::{self, AutoTrigger, LEASE_DEBOUNCE, LeaseWatch, Reach};
use crate::domain::connect_policy::OUTER_TIMEOUT;
use crate::domain::link_health::{LinkHealth, LinkState};
use crate::domain::nearby_watch::{AdvertisedPower, NearbyWatch};
use crate::domain::saved_connect::{
    PEEK_TIMEOUT, Peek, SavedRoute, SavedTransport, WakePlan, plan_saved,
};
use crate::domain::{
    BoxFut, CameraModel, CameraStatus, ConnectOptions, ConnectStep, LinkError, NearbyCamera,
    PackageInfo, PeripheralId, Probe, RememberedCamera, UpdatePhase, same_camera,
};
use crate::link::{CameraLink, Connected};
use crate::platform::{self, link_support};

/// The connect, the cameras nearby, and the link of a session, kept in the
/// app state (`Copy` handles). The connect and the nearby watch
/// (`nearby`), the link watch (`liveness`) and the change stream
/// (`changes`) share it.
#[derive(Clone, Copy)]
pub(super) struct ConnectStore {
    /// The connect under way, shown or silent.
    pub(super) attempt: Signal<ConnectAttempt>,
    /// The first connect of a link with a fixed camera runs without a
    /// sheet: the camera tab waits for it instead of showing Connect.
    pub(super) initial_connect: Signal<bool>,
    /// The cameras that the scan sees (`nearby`).
    pub(super) nearby: Signal<Vec<NearbyCamera>>,
    /// The camera that a connect reaches, as it was when it was picked.
    pub(super) selected: Signal<Option<SelectedCamera>>,
    /// Moves on with each connect attempt and cancel: an answer for an
    /// earlier attempt is dropped (`session`).
    pub(super) connect_generation: Signal<u64>,
    /// Aborts the connect task while it runs, with the connect generation
    /// that the task started at; the task clears its own when it has
    /// unwound, so a new task waits for the previous one.
    pub(super) connect_abort: Stored<RefCell<Option<(u64, futures_util::future::AbortHandle)>>>,
    /// Suppresses the automatic nearby sheet until the camera powers off.
    pub(super) nearby_watch: Stored<RefCell<NearbyWatch>>,
    /// A saved-camera connect waiting for this camera's advertisement.
    pub(super) peek_waiter: Stored<RefCell<Option<PeekWaiter>>>,
    /// The flow of the person's last attempt: a retry repeats it, and the
    /// connect sheets name its first step.
    pub(super) attempt_kind: Signal<AttemptKind>,
    /// The user disconnected: no silent connect until the user connects again.
    pub(super) auto_suppressed: Signal<bool>,
    /// Add Camera has looked for a while and found no camera; moves on with
    /// each opening of the list, so that an earlier one's wait ends nothing.
    pub(super) scan_slow: Signal<bool>,
    pub(super) scan_opened: Stored<Cell<u64>>,
    /// The user went back from the one camera found to the camera list.
    pub(super) scan_list_pinned: Signal<bool>,
    /// Camera leases seen while disconnected.
    pub(super) lease: Stored<RefCell<LeaseWatch>>,
    /// The probe policy of the current camera session.
    pub(super) health: Stored<RefCell<LinkHealth>>,
    pub(super) link_state: Signal<LinkState>,
    /// How far up from the bottom of the content the Connect page's buttons
    /// reach, so notices show above them.
    pub(super) connect_foot: Signal<f32>,
    /// When the change stream last got a frame; `None` while it is closed.
    pub(super) stream_heard: Stored<Cell<Option<Instant>>>,
}

impl ConnectStore {
    /// `fixed_camera`: the link reaches one camera, which it connects to at
    /// launch (`initial_connect`).
    pub(super) fn new(fixed_camera: bool) -> Self {
        Self {
            attempt: signal(ConnectAttempt::Idle),
            initial_connect: signal(fixed_camera),
            nearby: signal(Vec::new()),
            selected: signal(None),
            connect_generation: signal(0),
            connect_abort: stored(RefCell::new(None)),
            nearby_watch: stored(RefCell::new(NearbyWatch::new())),
            peek_waiter: stored(RefCell::new(None)),
            attempt_kind: signal(AttemptKind::Device),
            auto_suppressed: signal(false),
            scan_list_pinned: signal(false),
            scan_slow: signal(false),
            scan_opened: stored(Cell::new(0)),
            lease: stored(RefCell::new(LeaseWatch::new())),
            health: stored(RefCell::new(LinkHealth::default())),
            link_state: signal(LinkState::Idle),
            connect_foot: signal(0.0),
            stream_heard: stored(Cell::new(None)),
        }
    }
}

/// The camera that a connect reaches. Its model is read when the camera is
/// picked: a camera stops advertising once Bluetooth connects and then
/// leaves the scan, and the sheets must keep naming the camera that was
/// picked.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct SelectedCamera {
    pub(super) peripheral_id: PeripheralId,
    /// `None` when neither the scan nor the saved cameras named the model.
    pub(super) model: Option<CameraModel>,
}

/// The connect under way.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum ConnectAttempt {
    Idle,
    /// The person's connect, which the connect sheet shows (unless it is
    /// the initial connect of a fixed camera).
    Manual,
    /// A silent connect: no sheet and no error.
    Silent,
}

/// Which flow an attempt runs; a retry runs the same one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum AttemptKind {
    /// A camera picked from a scan: Bluetooth setup and a Wi-Fi join.
    Device,
    /// The remembered camera: the network, then a look for its
    /// advertisement, then a Bluetooth wake.
    Saved,
}

/// How an attempt reached the camera.
pub(super) enum Reached {
    /// The camera answered on the network the phone is on.
    Network {
        status: CameraStatus,
        package: PackageInfo,
    },
    /// The link connected: Bluetooth woke the camera and the phone joined
    /// its Wi-Fi, or the link reaches it without them.
    Wake(Box<Connected>),
}

/// A peek waiting for one camera's next advertisement.
pub(super) type PeekWaiter = (
    PeripheralId,
    futures_channel::oneshot::Sender<AdvertisedPower>,
);

impl AppState {
    /// Open the app's page in the phone's Settings, where a connect that
    /// failed for a permission is allowed.
    pub fn open_app_settings(self) {
        self.spawn_task(platform::open_app_settings());
    }

    /// The first connect of a link with a fixed camera runs: the camera
    /// tab waits for it instead of showing Connect.
    pub fn initial_connect(self) -> bool {
        self.connect.initial_connect.get()
    }

    /// The camera a saved connect reaches: the most recent one.
    pub fn remembered(self) -> Option<RememberedCamera> {
        self.saved.with(|cams| cams.first().cloned())
    }

    /// The saved cameras, the most recent first.
    pub fn saved_cameras(self) -> Vec<RememberedCamera> {
        self.saved.get()
    }

    /// Save `camera` as the most recent one.
    pub(crate) fn remember_camera(self, camera: RememberedCamera) {
        let mut cams = self.saved.get();
        crate::domain::upsert_saved(&mut cams, camera);
        self.store_saved(cams);
    }

    /// Remove a saved camera and what the phone keeps about it
    /// (`PhoneRecords::forget`). The connected camera stays.
    pub fn forget_camera(self, peripheral_id: &PeripheralId) {
        let connected = self.camera_online()
            && self
                .remembered()
                .is_some_and(|c| c.peripheral_id == *peripheral_id);
        if connected {
            return;
        }
        let mut cams = self.saved.get();
        crate::domain::remove_saved(&mut cams, peripheral_id);
        if let Err(error) = self.records().forget(peripheral_id) {
            app_warn!("Could not save the cameras: {error}");
        }
        self.saved.set(cams);
    }

    fn store_saved(self, cams: Vec<RememberedCamera>) {
        if let Err(error) = self.records().save_cameras(&cams) {
            app_warn!("Could not save the cameras: {error}");
        }
        self.saved.set(cams);
    }

    pub fn link_state(self) -> LinkState {
        self.connect.link_state.get()
    }

    /// A camera is connected and its link has not gone down: the one test
    /// of a camera in hand. The status stays after the link goes down, for
    /// the pages without a camera.
    pub fn camera_online(self) -> bool {
        self.connect.link_state.get().connected() && self.status.with(|s| s.is_some())
    }

    pub fn model_name(self) -> String {
        self.status
            .get()
            .map(|s| s.camera.model.display_name().to_owned())
            .or_else(|| self.selected_model().map(|m| m.display_name().to_owned()))
            .unwrap_or_else(|| CameraModel::Gr3.display_name().to_owned())
    }

    /// Whether this camera is a saved one.
    pub fn is_saved(self, peripheral_id: &PeripheralId) -> bool {
        self.saved
            .with(|cams| cams.iter().any(|c| c.peripheral_id == *peripheral_id))
    }

    /// Whether the selected camera is a saved one.
    pub fn selected_is_saved(self) -> bool {
        self.selected_id().is_some_and(|id| self.is_saved(&id))
    }

    /// The connect under way reaches a saved camera (its first step wakes
    /// it) rather than pairing a new one.
    pub fn connecting_saved(self) -> bool {
        self.connect.attempt_kind.get() == AttemptKind::Saved
    }

    /// A camera from the scan list.
    pub fn select_nearby(self, peripheral_id: PeripheralId) {
        if self.is_saved(&peripheral_id) {
            self.connect_camera(&peripheral_id);
            return;
        }
        self.select_camera(peripheral_id);
        self.start_connect();
    }

    /// Connect from the nearby prompt: a saved camera takes the
    /// saved-camera steps, as it does from the scan list; any other camera
    /// is set up as new.
    pub fn connect_nearby(self) {
        match self.selected_id() {
            Some(id) if self.is_saved(&id) => self.connect_camera(&id),
            _ => self.start_connect(),
        }
    }

    /// Set up the selected camera over Bluetooth.
    pub fn start_connect(self) {
        self.begin_connect(AttemptKind::Device);
    }

    /// Connect to the remembered camera, or add one when there is none. A
    /// link that does not wake saved cameras connects from the scan.
    pub fn connect_saved(self) {
        let link = self.link();
        let remembered = self.remembered().filter(|_| link.wakes_saved());
        let Some(remembered) = remembered else {
            self.open_scan();
            return;
        };
        // The wake needs Bluetooth, and the camera Wi-Fi is never joined
        // without it.
        if link.bluetooth_unavailable() {
            self.set_sheet(Some(Sheet::ConnectError(LinkError::BluetoothUnavailable)));
            return;
        }
        self.suppress_nearby(&remembered.peripheral_id);
        self.select_camera(remembered.peripheral_id);
        self.begin_connect(AttemptKind::Saved);
    }

    /// The phone may have joined the camera Wi-Fi in Settings: look for the
    /// camera on this network now.
    pub fn detect_now(self) {
        self.connect.auto_suppressed.set(false);
        self.auto_connect(AutoTrigger::Foreground);
    }

    /// Connect to a saved camera: it becomes the most recent one.
    pub fn connect_camera(self, peripheral_id: &PeripheralId) {
        if let Some(camera) = self
            .saved_cameras()
            .into_iter()
            .find(|c| c.peripheral_id == *peripheral_id)
        {
            self.remember_camera(camera);
        }
        self.connect_saved();
    }

    pub fn retry_connect(self) {
        match self.connect.attempt_kind.get() {
            AttemptKind::Saved => self.connect_saved(),
            AttemptKind::Device => self.start_connect(),
        }
    }

    pub fn dismiss_connect_error(self) {
        self.sheet.set(None);
        // A silent connect may run over the error: it stays one, so that the
        // person's connect replaces it instead of waiting for it.
        if !self.auto_connecting() {
            self.connect.attempt.set(ConnectAttempt::Idle);
        }
    }

    /// Fence progress before aborting so late native callbacks cannot reopen the sheet.
    pub fn cancel_connect(self) {
        self.connect.initial_connect.set(false);
        self.connect
            .connect_generation
            .update(|generation| *generation = generation.wrapping_add(1));
        self.connect.attempt.set(ConnectAttempt::Idle);
        self.connect.connect_abort.with(|slot| {
            if let Some((_, abort)) = slot.borrow().as_ref() {
                abort.abort();
            }
        });
        self.dismiss_nearby();
    }

    /// A silent connect is looking for the camera.
    pub fn auto_connecting(self) -> bool {
        self.connect.attempt.get() == ConnectAttempt::Silent
    }

    /// A connect is under way, shown or silent, or its task has not unwound.
    pub(super) fn connect_in_flight(self) -> bool {
        self.connect.attempt.get() == ConnectAttempt::Manual
            || self
                .connect
                .connect_abort
                .with(|slot| slot.borrow().is_some())
    }

    fn begin_connect(self, kind: AttemptKind) {
        // An update waits for this connect after a restart the person ran.
        if self.update_running() && !matches!(self.flow_phase(), UpdatePhase::ManualRestart { .. })
        {
            return;
        }
        // The user's own attempt replaces a silent one.
        if self.auto_connecting() {
            self.abort_auto_connect();
        }
        if self.connect_in_flight() {
            return;
        }
        self.set_frozen(false);
        self.connect.auto_suppressed.set(false);
        self.connect.attempt_kind.set(kind);
        if !self.connect.initial_connect.get() {
            self.sheet.set(Some(Sheet::Connecting {
                step: ConnectStep::Bluetooth,
            }));
        }
        self.connect.attempt.set(ConnectAttempt::Manual);
        let generation = self.connect.connect_generation.get().wrapping_add(1);
        self.connect.connect_generation.set(generation);

        let peripheral_id = self
            .selected_id()
            .or_else(|| {
                self.nearby_cameras()
                    .first()
                    .map(|c| c.peripheral_id.clone())
            })
            .or_else(|| self.remembered().map(|r| r.peripheral_id.clone()));
        let Some(peripheral_id) = peripheral_id else {
            self.connect.initial_connect.set(false);
            self.connect.attempt.set(ConnectAttempt::Idle);
            self.sheet
                .set(Some(Sheet::ConnectError(LinkError::NotNearby)));
            return;
        };
        // A connect without a pick names the camera it fell back to.
        if self.selected_id().as_ref() != Some(&peripheral_id) {
            self.select_camera(peripheral_id.clone());
        }
        // Whatever this attempt comes to, the person chose this camera just
        // now: it is not also offered as a nearby camera afterwards.
        self.suppress_nearby(&peripheral_id);
        let model_hint = self.selected_model().unwrap_or(CameraModel::Gr3);
        app_info!("connect requested {peripheral_id} model={model_hint:?} {kind:?}");
        let (abort, registration) = futures_util::future::AbortHandle::new_pair();
        self.connect
            .connect_abort
            .with(|slot| *slot.borrow_mut() = Some((generation, abort)));
        self.spawn_task(async move {
            app_info!("connect task started");
            let mut options = ConnectOptions {
                advertised_powered_on: self.advertised_powered_on(&peripheral_id),
                ..self.records().connect_options(&peripheral_id)
            };
            let attempt = async {
                if kind == AttemptKind::Saved {
                    let mut steps = SavedSteps {
                        app: self,
                        peripheral_id: &peripheral_id,
                        model: model_hint,
                        expected: self.remembered().and_then(|r| r.device_id),
                    };
                    match plan_saved(&mut steps).await {
                        SavedRoute::Direct((status, package)) => {
                            app_info!("saved camera answered on the network");
                            return Ok(Reached::Network { status, package });
                        }
                        SavedRoute::Wake(WakePlan {
                            advertised_powered_on,
                            unseen,
                        }) => {
                            app_info!(
                                "saved camera wake powered_on={advertised_powered_on} unseen={unseen}"
                            );
                            options.advertised_powered_on = advertised_powered_on;
                            options.unseen = unseen;
                        }
                    }
                }
                self.wake(&peripheral_id, model_hint, options, generation)
                    .await
                    .map(|connected| Reached::Wake(Box::new(connected)))
            };
            let result = futures_util::future::Abortable::new(attempt, registration).await;
            self.clear_connect_abort(generation);
            if self.connect.connect_generation.get() != generation {
                return;
            }
            self.connect.initial_connect.set(false);
            match result.unwrap_or(Err(LinkError::Cancelled)) {
                Ok(reached) => self.finish_connect(&peripheral_id, reached, options),
                Err(LinkError::Cancelled) => {
                    self.dismiss_nearby();
                    self.connect.attempt.set(ConnectAttempt::Idle);
                }
                Err(LinkError::NeedsGrkit) if self.update_confirmed_for(&peripheral_id) => {
                    self.connect.attempt.set(ConnectAttempt::Idle);
                    if !self.reconnect_after_manual_restart() {
                        self.sheet.set(Some(Sheet::InstallFailed));
                    }
                }
                Err(error) => {
                    let error = self.known_grkit(&peripheral_id, error);
                    // Export Diagnostic Logs gives this line with the log.
                    let step = error
                        .failed_step()
                        .map_or(String::new(), |step| format!(" at {step:?}"));
                    app_info!("connect failed: {}{step}", error.code());
                    let retryable = error.is_auto_retryable();
                    self.sheet.set(Some(Sheet::ConnectError(error)));
                    self.connect.attempt.set(ConnectAttempt::Idle);
                    if retryable {
                        self.rearm_auto_connect();
                    }
                }
            }
        });
    }

    /// `error` for the camera `id`. A camera that this phone saw run GRKit
    /// and that now answers without its service has GRKit on the card: the
    /// service starts slowly or stopped, which a restart fixes, not an
    /// install.
    fn known_grkit(self, id: &PeripheralId, error: LinkError) -> LinkError {
        if error == LinkError::NeedsGrkit && self.records().seen_version(id).is_some() {
            LinkError::GrkitNotResponding
        } else {
            error
        }
    }

    /// The link's connect (the Bluetooth wake and Wi-Fi join), bounded by
    /// `OUTER_TIMEOUT` of foreground time. Each step shows on the sheet.
    async fn wake(
        self,
        peripheral_id: &PeripheralId,
        model_hint: CameraModel,
        options: ConnectOptions,
        generation: u64,
    ) -> Result<Connected, LinkError> {
        let on_step = Box::new(move |step: ConnectStep| {
            if self.connect.connect_generation.get() != generation {
                return;
            }
            if !self.connect.initial_connect.get() {
                self.sheet.set(Some(Sheet::Connecting { step }));
            }
        });
        self.link()
            .connect(
                peripheral_id,
                model_hint,
                options,
                Some(OUTER_TIMEOUT),
                on_step,
            )
            .await
    }

    /// A connected camera, however it was reached.
    pub(super) fn finish_connect(
        self,
        peripheral_id: &PeripheralId,
        reached: Reached,
        options: ConnectOptions,
    ) {
        let (status, package) = match reached {
            Reached::Network { status, package } => {
                self.remember_identity(&status);
                (status, package)
            }
            Reached::Wake(connected) => {
                if let Some(report) = &connected.report {
                    self.records().learn_warmup(
                        peripheral_id,
                        connected.status.camera.model,
                        options,
                        report,
                    );
                }
                if let Some(remembered) = connected.remembered {
                    self.remember_camera(remembered);
                }
                // Steps that must follow a Bluetooth wake go here, before the
                // session starts. A woken camera waits in `bleStartup`.
                self.spawn_task(self.link().after_wake());
                (connected.status, connected.package)
            }
        };
        // A camera just connected to is not offered again.
        self.suppress_nearby(peripheral_id);
        // The camera in session is the picked one from here, of the model it
        // named itself: an update's bookkeeping follows it, also after a
        // silent connect, and a later connect to it names that model.
        if !peripheral_id.is_empty() {
            self.connect.selected.set(Some(SelectedCamera {
                peripheral_id: peripheral_id.clone(),
                model: Some(status.camera.model),
            }));
        }
        let camera_id = peripheral_id.to_owned();
        let installed = package.installed.clone();
        // The status and the link session start together: the camera is
        // online from here.
        batch(|| {
            self.status.set(Some(status));
            self.start_link_session();
        });
        self.package.set(Some(package));
        // An update's reconnect keeps its sheet. The connect sheet ends here.
        if !self.update_running() || matches!(self.sheet.get(), Some(Sheet::Connecting { .. })) {
            self.sheet.set(None);
        }
        self.connect.attempt.set(ConnectAttempt::Idle);
        self.connect.auto_suppressed.set(false);
        self.session_camera
            .with(|camera| *camera = Some(camera_id.clone()));
        self.note_installed_version(&camera_id, &installed);
        // Each part of the store starts its own reads.
        self.session_event(SessionEvent::Started);
    }

    /// The camera an update restarted is back: start its session as any
    /// connect does.
    pub(super) fn adopt_update_reconnect(
        self,
        peripheral_id: &PeripheralId,
        connected: Connected,
        options: ConnectOptions,
    ) {
        self.finish_connect(peripheral_id, Reached::Wake(Box::new(connected)), options);
    }

    /// Keep the remembered camera's identity current after a connect that
    /// had no Bluetooth step. Another camera body leaves the record alone.
    fn remember_identity(self, status: &CameraStatus) {
        let Some(remembered) = self.remembered() else {
            return;
        };
        let Some(answered) = status.device_id.clone() else {
            return;
        };
        if remembered
            .device_id
            .as_ref()
            .is_some_and(|known| *known != answered)
            || remembered.device_id.as_ref() == Some(&answered)
            || remembered.model != status.camera.model
        {
            return;
        }
        self.remember_camera(remembered.with_device_id(Some(answered)));
    }

    /// Connect without Bluetooth, a sheet or an error when the phone may
    /// already be on the camera network. A miss leaves everything as it was,
    /// including an error sheet it ran over.
    pub(super) fn auto_connect(self, trigger: AutoTrigger) {
        if !self.link().connects_silently()
            || self.camera_online()
            || self.connect.auto_suppressed.get()
        {
            return;
        }
        if self.update_running()
            || !matches!(self.flow_phase(), UpdatePhase::Idle)
            || self.connect_in_flight()
        {
            return;
        }
        match self.sheet() {
            None | Some(Sheet::Nearby | Sheet::Scan) => {}
            Some(Sheet::ConnectError(error))
                if trigger.may_run_over_error() && error.is_auto_retryable() => {}
            _ => return,
        }
        let model = self
            .remembered()
            .map(|r| r.model)
            .unwrap_or(CameraModel::Gr3);
        let generation = self.connect.connect_generation.get().wrapping_add(1);
        self.connect.connect_generation.set(generation);
        let (abort, registration) = futures_util::future::AbortHandle::new_pair();
        self.connect
            .connect_abort
            .with(|slot| *slot.borrow_mut() = Some((generation, abort)));
        self.connect.attempt.set(ConnectAttempt::Silent);
        app_info!("auto connect {trigger:?}");
        let link = self.link();
        self.spawn_task(async move {
            let attempt = async {
                let mut reach = ServiceReach(link.as_ref());
                if !auto_connect::poll_until_reachable(&mut reach).await {
                    return None;
                }
                link.read_camera(model, auto_connect::VERIFY_TIMEOUT)
                    .await
                    .ok()
            };
            let result = futures_util::future::Abortable::new(attempt, registration).await;
            self.clear_connect_abort(generation);
            if self.connect.connect_generation.get() != generation {
                return;
            }
            self.connect.attempt.set(ConnectAttempt::Idle);
            match result {
                Ok(Some((status, package))) => {
                    let remembered = self.remembered();
                    // The network the phone is on may be another camera's:
                    // its answer is not the remembered camera, whose update
                    // and records must not meet it.
                    if let Some(camera) = &remembered
                        && !same_camera(camera.device_id.as_deref(), camera.model, &status)
                    {
                        app_info!("auto connect reached another camera");
                        return;
                    }
                    app_info!("auto connect reached the camera");
                    let id = remembered.map(|r| r.peripheral_id).unwrap_or_default();
                    self.finish_connect(
                        &id,
                        Reached::Network { status, package },
                        ConnectOptions::default(),
                    );
                }
                _ => app_info!("auto connect found no camera ({trigger:?})"),
            }
        });
    }

    fn abort_auto_connect(self) {
        self.connect
            .connect_generation
            .update(|generation| *generation = generation.wrapping_add(1));
        self.connect.connect_abort.with(|slot| {
            if let Some((_, abort)) = slot.borrow_mut().take() {
                abort.abort();
            }
        });
        self.connect.attempt.set(ConnectAttempt::Idle);
    }

    /// The connect task of `generation` has unwound: its abort handle goes,
    /// and not the one of a task that started after it.
    fn clear_connect_abort(self, generation: u64) {
        self.connect.connect_abort.with(|slot| {
            let mut slot = slot.borrow_mut();
            if slot.as_ref().is_some_and(|(owner, _)| *owner == generation) {
                *slot = None;
            }
        });
    }

    /// A connect failed while the phone held a camera lease: probe that lease
    /// once more after the debounce.
    fn rearm_auto_connect(self) {
        if !self.connect.lease.with(|l| l.borrow_mut().rearm(now_ms())) {
            return;
        }
        self.spawn_task(async move {
            timer(LEASE_DEBOUNCE).await;
            if self
                .connect
                .lease
                .with(|l| l.borrow_mut().take_due(now_ms()))
            {
                self.auto_connect(AutoTrigger::SubnetRearm);
            }
        });
    }

    /// Listen for this camera's advertisement within `timeout`. A frame from
    /// the last few seconds counts: the camera is advertising now.
    async fn peek(self, peripheral_id: &PeripheralId, timeout: Duration) -> Peek {
        let heard = |power: AdvertisedPower| Peek {
            found: true,
            powered_on: match power {
                AdvertisedPower::On => Some(true),
                AdvertisedPower::Standby => Some(false),
                AdvertisedPower::Unknown => None,
            },
        };
        let recent = self.connect.nearby_watch.with(|w| {
            w.borrow()
                .heard_since(peripheral_id, PEEK_TIMEOUT.as_millis() as u64, now_ms())
        });
        if let Some(power) = recent {
            return heard(power);
        }
        let (tx, rx) = futures_channel::oneshot::channel();
        self.connect
            .peek_waiter
            .with(|slot| *slot.borrow_mut() = Some((peripheral_id.to_owned(), tx)));
        let answer = platform::with_timeout(rx, timeout).await;
        self.connect
            .peek_waiter
            .with(|slot| slot.borrow_mut().take());
        match answer {
            Some(Ok(power)) => heard(power),
            _ => Peek::default(),
        }
    }

    /// A frame arrived: answer a peek waiting for this camera.
    pub(super) fn answer_peek(self, peripheral_id: &PeripheralId, power: AdvertisedPower) {
        self.connect.peek_waiter.with(|slot| {
            let waiting = slot
                .borrow()
                .as_ref()
                .is_some_and(|(id, _)| id == peripheral_id);
            if waiting && let Some((_, tx)) = slot.borrow_mut().take() {
                let _ = tx.send(power);
            }
        });
    }
}

/// The opening steps of a saved-camera connect, on this app.
struct SavedSteps<'a> {
    app: AppState,
    peripheral_id: &'a PeripheralId,
    model: CameraModel,
    /// The remembered camera body, when a connect has read it.
    expected: Option<String>,
}

impl SavedTransport for SavedSteps<'_> {
    type Camera = (CameraStatus, PackageInfo);

    fn direct(&mut self, timeout: Duration) -> BoxFut<'_, Option<Self::Camera>> {
        Box::pin(async move {
            let (status, package) = self
                .app
                .link()
                .read_camera(self.model, timeout)
                .await
                .ok()?;
            let same = same_camera(self.expected.as_deref(), self.model, &status);
            if !same {
                app_info!("another camera answered the saved-camera probe");
            }
            same.then_some((status, package))
        })
    }

    fn peek(&mut self, timeout: Duration) -> BoxFut<'_, Peek> {
        Box::pin(self.app.peek(self.peripheral_id, timeout))
    }
}

/// Reachability of the GRKit service over the link, for the silent connect.
struct ServiceReach<'a>(&'a dyn CameraLink);

impl Reach for ServiceReach<'_> {
    fn probe(&mut self, timeout: Duration) -> BoxFut<'_, Probe> {
        self.0.probe(timeout)
    }

    fn pause(&mut self, duration: Duration) -> BoxFut<'_, ()> {
        Box::pin(timer(duration))
    }

    fn clock(&mut self) -> Duration {
        link_support::foreground_clock()
    }
}
