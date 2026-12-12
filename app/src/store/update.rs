//! The update of GRKit on the camera: the download and send of the release
//! on offer (`release`), the camera's confirmation, and the restart that
//! installs it. The camera journal is authoritative across reconnects.

use std::time::Duration;

// The engine's clock: the system's, or a test's manual one.
use nsh_core::time::now;

use nsh_core::prelude::*;

use super::release::ReleaseState;
use super::session::{SessionEvent, Surface, now_ms};
use super::{Alert, AppState, Notice, Sheet, Tab, tab_index};
use crate::camera_api::DownloadError;
use crate::domain::link_health::DownReason;
use crate::domain::{
    CameraModel, CameraStatus, JournalState, LinkError, PeripheralId, ReleaseProblem, RestartStep,
    SiteFailure, UpdateError, UpdateIntent, UpdateKind, UpdateObservation, UpdatePhase,
    card_shortfall, observe_update, package_to_models,
};

/// How long the phone waits for a camera it turned off to advertise again
/// before it asks the person to restart the camera.
const STANDBY_WAIT: Duration = Duration::from_secs(15);
/// How long the service of a camera that has just installed an update may
/// take to start, past the connect's own wait.
const FIRST_START_WAIT: Duration = Duration::from_secs(30);

/// The package assembled for an update, kept for a send again: it holds
/// the modules of the camera it was made for, so it serves only that camera
/// with the same package.
struct StagedPackage {
    camera_id: PeripheralId,
    target: String,
    before: crate::domain::PackageResponse,
    body: Vec<u8>,
}

/// The update task of this phone.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum UpdateRun {
    Idle,
    Running,
    /// The person cancelled it: the task ends it.
    Cancelling,
}

/// The update and its sheet, kept in the app state (`Copy` handles). Only
/// this module reads and writes it; the rest of the store asks `AppState`.
#[derive(Clone, Copy)]
pub(super) struct UpdateStore {
    run: Signal<UpdateRun>,
    reconnect: Signal<bool>,
    kind: Signal<UpdateKind>,
    phase: Signal<UpdatePhase>,
    /// The phone restarts the camera for the update.
    restart_request: Signal<bool>,
    /// The person opened the update: its steps show in the sheet.
    shown: Signal<bool>,
    /// Why an update stopped after its send, for Updates to say:
    /// the sheet closes once the camera has the update.
    notice: Signal<Option<UpdateError>>,
    /// The update journal of the connected camera, when one waits.
    journal: Signal<Option<JournalState>>,
    /// The package assembled for the update target, kept for a send again.
    staged: Stored<Option<StagedPackage>>,
    /// The camera that the release check, the journal and the notice above
    /// are for: a session with another camera starts without them.
    camera: Stored<Option<PeripheralId>>,
}

impl UpdateStore {
    pub(super) fn new() -> Self {
        Self {
            run: signal(UpdateRun::Idle),
            reconnect: signal(false),
            kind: signal(UpdateKind::Install),
            phase: signal(UpdatePhase::Idle),
            restart_request: signal(false),
            shown: signal(false),
            notice: signal(None),
            journal: signal(None),
            staged: stored(None),
            camera: stored(None),
        }
    }
}

/// The update state of the camera, as its row on the camera tab says it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum UpdateSummary {
    /// An update waits on the camera for its confirmation, or for a restart
    /// once `confirmed`. Its version, when known.
    Pending {
        version: Option<String>,
        confirmed: bool,
    },
    /// The phone can install `version`.
    Available { version: String },
    /// Module changes wait for an update of the installed release.
    ModuleChanges { count: usize },
    /// Nothing to install: what the release check says, `None` while it
    /// has said nothing yet.
    Current(Option<ReleaseLine>),
}

/// What the release check said, when nothing waits to install.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ReleaseLine {
    UpToDate,
    Problem(ReleaseProblem),
}

impl AppState {
    /// The update phase of this phone.
    pub fn flow_phase(self) -> UpdatePhase {
        self.update.phase.get()
    }

    /// The update state of the camera: one that waits on the camera, one
    /// the phone can install, module changes to send, or what the release
    /// check says. `None` before the camera's package is read.
    pub fn update_summary(self) -> Option<UpdateSummary> {
        let package = self.package.get()?;
        if let Some(journal) = self.camera_journal() {
            return Some(UpdateSummary::Pending {
                version: self.pending_version().filter(|v| !v.is_empty()),
                confirmed: journal == JournalState::Confirmed,
            });
        }
        let release = self.release_state();
        if let ReleaseState::Available(version) = release {
            return Some(UpdateSummary::Available { version });
        }
        let draft = self.module_draft();
        if !draft.is_empty() && package.available.as_deref() == Some(package.installed.as_str()) {
            return Some(UpdateSummary::ModuleChanges {
                count: draft.count(),
            });
        }
        let problem = self.release_problem();
        Some(UpdateSummary::Current(match release {
            ReleaseState::UpToDate if problem.is_none() => Some(ReleaseLine::UpToDate),
            ReleaseState::Problem(problem) => Some(ReleaseLine::Problem(problem)),
            ReleaseState::Checking => None,
            // A known release whose check failed again says why, once the
            // check ends.
            _ => problem
                .filter(|_| !self.release_checking())
                .map(ReleaseLine::Problem),
        }))
    }
    pub fn has_pending_update(self) -> bool {
        self.records()
            .intent()
            .is_some_and(|i| self.camera_id().as_deref() == Some(&i.camera_id))
    }
    /// The update journal of the connected camera: an update that waits for
    /// its confirmation or for a restart.
    pub fn camera_journal(self) -> Option<JournalState> {
        self.update.journal.get()
    }
    /// The version of the update that waits on the camera, when known: this
    /// phone's own, else the release the phone offers.
    pub fn pending_version(self) -> Option<String> {
        self.records()
            .intent()
            .filter(|i| self.camera_id().as_deref() == Some(&i.camera_id) && !i.target.is_empty())
            .map(|i| i.target)
            .or_else(|| self.package.get().and_then(|p| p.available))
    }
    fn camera_id(self) -> Option<PeripheralId> {
        self.selected_id()
            .or_else(|| self.remembered().map(|r| r.peripheral_id))
    }

    /// The person's cancel of an update is under way.
    pub fn update_cancelling(self) -> bool {
        self.update.run.get() == UpdateRun::Cancelling
    }

    /// This phone's update task runs.
    pub(super) fn update_running(self) -> bool {
        self.update.run.get() != UpdateRun::Idle
    }

    /// The phone restarts the camera so it reads changed Look files.
    pub fn camera_restarting(self) -> bool {
        self.camera_restarting.get()
    }

    /// Read the update journal of the camera for the camera tab.
    pub(super) fn refresh_journal(self) {
        let snapshot = self.api().update_snapshot();
        self.run_in_session(snapshot, move |snapshot| {
            if let Ok(snapshot) = snapshot {
                self.note_journal(snapshot.state);
            }
        });
    }

    pub(super) fn note_journal(self, state: JournalState) {
        self.update
            .journal
            .set((state != JournalState::None).then_some(state));
    }

    /// Read the update state of the camera again, as after a software
    /// request of another phone. This reads only the camera, never the
    /// release site.
    pub(super) fn refresh_software(self) {
        if self.package.get().is_none() || self.update_running() {
            return;
        }
        self.run(async move {
            self.refresh_camera_package().await;
            if let Some(Ok(snapshot)) = self.within_session(self.api().update_snapshot()).await {
                self.note_journal(snapshot.state);
            }
        });
    }

    fn fail_update(self, error: UpdateError) {
        if self.update.shown.get() {
            self.update.phase.set(UpdatePhase::Failed(error.clone()));
            self.sheet.set(Some(Sheet::Error(error)));
        } else {
            // After the send the update shows on Updates, which says
            // why it stopped; the link watch and auto connect wait for an
            // idle phase.
            app_info!("update stopped after its send: {error:?}");
            self.update.phase.set(UpdatePhase::Idle);
            self.update.notice.set(Some(error));
        }
    }

    /// Why the last update stopped after its send, if it did.
    pub fn update_notice(self) -> Option<UpdateError> {
        self.update.notice.get()
    }

    /// The update waits on the camera for a restart: the camera going away
    /// is the restart, not a lost connection.
    pub(super) fn update_restart_pending(self) -> bool {
        self.has_pending_update()
            && (self.update.journal.get() == Some(JournalState::Confirmed)
                || self.flow_phase().restarting())
    }

    /// Open the update that waits on the camera: the sheet continues at
    /// its step. Another phone or the website may have sent it; then its
    /// version is unknown.
    pub fn open_pending_update(self) {
        let confirmed = self.update.journal.get() == Some(JournalState::Confirmed);
        let Some(camera_id) = self.camera_id() else {
            return;
        };
        // The phone keeps one update: another camera's leaves this one
        // without a watch, so its sheet would never move on.
        if self
            .records()
            .intent()
            .is_some_and(|i| i.camera_id != camera_id)
        {
            if !self.update_running() {
                self.update.shown.set(true);
                self.fail_update(UpdateError::Service(crate::strings::tr(
                    "error.previous_update_body",
                    &[],
                )));
            }
            return;
        }
        if self.records().intent().is_none() {
            let Some(package) = self.package.get() else {
                return;
            };
            let intent = UpdateIntent {
                camera_id,
                kind: UpdateKind::Install,
                baseline: package.installed,
                // Another phone or the website chose the version.
                target: String::new(),
                confirmed,
                modules: Vec::new(),
            };
            if self.records().save_intent(&intent).is_err() {
                return;
            }
        }
        // The sheet shows the camera's step until the monitor reads it; a
        // restart under way keeps its own.
        if !self.update_running() {
            let kind = UpdateKind::Install;
            self.update.phase.set(if confirmed {
                UpdatePhase::Restart { kind }
            } else {
                UpdatePhase::WaitingConfirm { kind }
            });
        }
        self.update.shown.set(true);
        self.sheet.set(Some(if confirmed {
            Sheet::Restart
        } else {
            Sheet::Confirm
        }));
        self.resume_update();
    }

    /// The update waits on the camera for the person: its sheet can close,
    /// and the update stays there.
    pub fn update_waits_on_camera(self) -> bool {
        matches!(
            self.flow_phase(),
            UpdatePhase::WaitingConfirm { .. }
                | UpdatePhase::Confirmed { .. }
                | UpdatePhase::Restart { .. }
        )
    }

    /// Close the update sheet and keep the update on the camera: the camera
    /// tab and Updates show where it is, and open the sheet again.
    pub fn hide_update_sheet(self) {
        self.sheet.set(None);
        self.update.shown.set(false);
    }

    /// Download the release and send it to the camera; the camera then
    /// asks the person to confirm it, and installs it at its next start.
    pub fn begin_update(self, kind: UpdateKind) {
        if self.update_running() {
            return;
        }
        self.update.kind.set(kind);
        let Some(package) = self.package.get() else {
            return;
        };
        let Some(camera_id) = self.camera_id() else {
            return;
        };
        if !self.camera_online() {
            return;
        }
        self.update.shown.set(true);
        self.update.notice.set(None);
        if self.records().intent().is_some() {
            self.fail_update(UpdateError::Service(crate::strings::tr(
                "error.previous_update_body",
                &[],
            )));
            return;
        }
        let Some(target) = package.available else {
            self.fail_update(UpdateError::Download(
                self.site_failure_body(SiteFailure::NoAnswer),
            ));
            return;
        };
        let intent = UpdateIntent {
            camera_id,
            kind,
            baseline: package.installed,
            target,
            confirmed: false,
            modules: self.drafted_modules(),
        };
        self.update.run.set(UpdateRun::Running);
        self.update.phase.set(UpdatePhase::Downloading {
            progress: 0.0,
            kind,
        });
        self.sheet.set(Some(Sheet::Sending));
        self.spawn_task(async move {
            let result = self.prepare_and_stage(&intent).await;
            match result {
                Ok(()) => {
                    let intent = self.records().intent().unwrap_or(intent);
                    self.monitor_update(intent).await;
                }
                Err(_) if self.update_cancelling() && !self.has_pending_update() => {
                    self.dismiss_error()
                }
                Err(error) => self.fail_update(error),
            }
            self.end_update_task();
        });
    }

    /// The update task ends: a restart that the person asked for and no
    /// pass read goes with it, so that a later update does not turn the
    /// camera off before its confirmation.
    fn end_update_task(self) {
        self.update.restart_request.set(false);
        self.update.run.set(UpdateRun::Idle);
    }

    /// The package for `intent`: the one assembled for a send that did not
    /// finish, else a new download. `None` after a cancel.
    async fn package_for(
        self,
        intent: &UpdateIntent,
        before: &crate::domain::PackageResponse,
    ) -> Result<Option<Vec<u8>>, UpdateError> {
        // A package holds the modules of this update as well as its version.
        let mut before = before.clone();
        if !intent.modules.is_empty() {
            before.modules = Some(serde_json::json!(intent.modules));
        }
        let before = &before;
        if let Some(body) = self.update.staged.with(|staged| {
            staged
                .as_ref()
                .filter(|staged| {
                    staged.camera_id == intent.camera_id
                        && staged.target == intent.target
                        && staged.before == *before
                })
                .map(|staged| staged.body.clone())
        }) {
            return Ok(Some(body));
        }
        let release = self
            .offered_release()
            .ok_or_else(|| UpdateError::Download(self.site_failure_body(SiteFailure::NoAnswer)))?;
        if release.version != intent.target {
            return Err(UpdateError::Download(crate::strings::tr(
                "error.release_changed_body",
                &[],
            )));
        }
        let kind = intent.kind;
        let cancelled = async {
            while !self.update_cancelling() {
                timer(Duration::from_millis(100)).await;
            }
        };
        let progress = move |progress: f32| {
            self.update
                .phase
                .set(UpdatePhase::Downloading { progress, kind });
        };
        match futures_util::future::select(
            release.package.download(before, Box::new(progress)),
            Box::pin(cancelled),
        )
        .await
        {
            futures_util::future::Either::Left((result, _)) => {
                let body = result.map_err(|error| {
                    app_warn!("Release download failed: {error}");
                    match error {
                        DownloadError::Network(error) => {
                            UpdateError::Download(self.site_failure_body(error.failure()))
                        }
                        DownloadError::ModuleNotKept(id) => UpdateError::ModuleNotKept(id),
                        DownloadError::Package(_) => UpdateError::PackageInvalid,
                    }
                })?;
                self.update.staged.with(|staged| {
                    *staged = Some(StagedPackage {
                        camera_id: intent.camera_id.clone(),
                        target: intent.target.clone(),
                        before: before.clone(),
                        body: body.clone(),
                    })
                });
                Ok(Some(body))
            }
            futures_util::future::Either::Right(_) => Ok(None),
        }
    }

    async fn prepare_and_stage(self, intent: &UpdateIntent) -> Result<(), UpdateError> {
        let api = self.api();
        let state = api.update_snapshot().await?;
        // The start of the camera that these reads saw: the request names
        // it, so the camera refuses the request after a restart.
        let boot_id = api.boot_id().await?;
        if state.state != JournalState::None {
            return Err(UpdateError::Service(crate::strings::tr(
                "service.error.pending_body",
                &[],
            )));
        }
        let before = state.package.clone();
        if before.version.as_deref() != Some(&intent.baseline) {
            return Err(UpdateError::Service(crate::strings::tr(
                "error.camera_changed_body",
                &[],
            )));
        }
        let Some(body) = self.package_for(intent, &before).await? else {
            self.dismiss_error();
            return Ok(());
        };
        if self.update_cancelling() {
            self.dismiss_error();
            return Ok(());
        }
        self.update.phase.set(UpdatePhase::Sending {
            progress: -1.0,
            kind: intent.kind,
        });
        // Room on the card, before the send rather than after it.
        if let Some(bytes_needed) = card_shortfall(body.len() as u64, api.free_bytes().await) {
            return Err(UpdateError::CardFull { bytes_needed });
        }
        // Recheck after downloading. Do not overwrite changes made by another client.
        let fresh = api.update_snapshot().await?;
        if fresh.package != before || fresh.state != JournalState::None {
            return Err(UpdateError::Service(crate::strings::tr(
                "error.camera_changed_body",
                &[],
            )));
        }
        if self.update_cancelling() {
            self.dismiss_error();
            return Ok(());
        }
        self.records().save_intent(intent)?;
        // Do not abort an in-flight PUT: cancellation must run after it settles.
        let staged = api.stage_update(body, &boot_id).await;
        if self.update_cancelling() {
            // A request can wait even when its answer did not arrive; a
            // cancel without one changes nothing. The record stays until the
            // camera says that nothing waits, as a later connect resumes it.
            let cancelled = self.cancel_staged().await.is_ok()
                || api
                    .update_snapshot()
                    .await
                    .is_ok_and(|s| s.state == JournalState::None);
            if !cancelled {
                return Err(UpdateError::ConnectionLost);
            }
            self.records().clear_intent();
            self.dismiss_error();
            return Ok(());
        }
        match staged {
            Ok(()) => Ok(()),
            Err(error) => {
                // Only a fresh camera response can resolve an uncertain mutation.
                if api
                    .update_snapshot()
                    .await
                    .is_ok_and(|s| s.state == JournalState::None)
                {
                    self.records().clear_intent();
                }
                Err(error)
            }
        }
    }

    /// Cancel the update that waits on the camera.
    async fn cancel_staged(self) -> Result<(), UpdateError> {
        let api = self.api();
        let boot_id = api.boot_id().await?;
        api.cancel_update(&boot_id).await
    }

    pub(super) fn resume_update(self) {
        if self.update_running() {
            return;
        }
        let Some(intent) = self.records().intent() else {
            return;
        };
        if self.camera_id().as_deref() != Some(&intent.camera_id) {
            return;
        }
        self.update.kind.set(intent.kind);
        self.update.run.set(UpdateRun::Running);
        self.spawn_task(async move {
            self.monitor_update(intent).await;
            self.end_update_task();
        });
    }

    /// Restart the camera so it reads changed Look files: off and on as an
    /// update's restart does, then the usual connect. Without a camera in
    /// standby, the person restarts it. Not while an update runs: its
    /// connect would not run, and the camera would stay off.
    pub fn restart_camera_now(self) {
        if !self.camera_online() || self.camera_restarting.get() || self.update_running() {
            return;
        }
        let Some(camera) = self.remembered() else {
            return;
        };
        let id = camera.peripheral_id;
        self.camera_restarting.set(true);
        self.notify(Notice::Restarting);
        self.spawn_task(async move {
            if self.turn_off_to_standby(&id, || {}).await {
                self.camera_restarting.set(false);
                self.connect_camera(&id);
                return;
            }
            app_info!("look restart: no standby camera; manual restart");
            self.ask(Alert::ManualRestart).await;
            self.camera_restarting.set(false);
            // The phone turned the camera off, not the person: silent
            // connects may find it again.
            self.connect.auto_suppressed.set(false);
        });
    }

    /// Turn the camera `id` off (`turn_camera_off`), run `off`, and wait for
    /// it to advertise in standby, from where a Bluetooth wake turns it on.
    /// Whether it did within `STANDBY_WAIT`. A frame that says the camera
    /// is on, as after a power-off that did not happen, is not standby.
    async fn turn_off_to_standby(self, id: &PeripheralId, off: impl FnOnce()) -> bool {
        let off_at = now_ms();
        self.turn_camera_off(id).await;
        off();
        let started = now();
        while now().duration_since(started) < STANDBY_WAIT {
            timer(Duration::from_millis(500)).await;
            let heard = self.connect.nearby_watch.with(|w| {
                let window = now_ms().saturating_sub(off_at);
                w.borrow().standby_since(id, window, now_ms())
            });
            if heard {
                return true;
            }
        }
        false
    }

    /// The phone restarts the camera: off over its API (else Bluetooth),
    /// then on over Bluetooth once it advertises in standby. Without a
    /// standby camera the person restarts it.
    async fn restart_camera(self, intent: &UpdateIntent) -> bool {
        let kind = intent.kind;
        self.update.phase.set(UpdatePhase::Restarting {
            kind,
            step: RestartStep::PoweringOff,
        });
        let on = move || {
            self.update.phase.set(UpdatePhase::Restarting {
                kind,
                step: RestartStep::PoweringOn,
            })
        };
        let heard = self.turn_off_to_standby(&intent.camera_id, on).await;
        if !heard {
            app_info!("update restart: no standby camera; manual restart");
            self.update.phase.set(UpdatePhase::ManualRestart { kind });
            return false;
        }
        self.update.phase.set(UpdatePhase::Restarting {
            kind,
            step: RestartStep::Reconnecting,
        });
        self.rejoin_for_update(intent).await
    }

    /// Wake and join the camera of `intent` again. A camera whose confirmed
    /// update left GRKit off answers without the service: that update did
    /// not install. The first start after an install takes longer, so the
    /// service gets `FIRST_START_WAIT` and one more connect first.
    async fn rejoin_for_update(self, intent: &UpdateIntent) -> bool {
        let mut waited = false;
        loop {
            match self.rejoin_once(intent).await {
                Err(LinkError::NeedsGrkit) if intent.confirmed && !waited => {
                    app_info!("update reconnect: no service yet; wait for the first start");
                    waited = true;
                    timer(FIRST_START_WAIT).await;
                    if self.update_cancelling() {
                        return false;
                    }
                }
                Err(LinkError::NeedsGrkit) if intent.confirmed => {
                    self.update.phase.set(UpdatePhase::Idle);
                    self.sheet.set(Some(Sheet::InstallFailed));
                    return false;
                }
                Err(error) => {
                    app_info!("update reconnect failed: {error:?}");
                    self.update
                        .phase
                        .set(UpdatePhase::ManualRestart { kind: intent.kind });
                    return false;
                }
                Ok(()) => return true,
            }
        }
    }

    /// One wake and join of the camera of `intent`; the session starts on
    /// success.
    async fn rejoin_once(self, intent: &UpdateIntent) -> Result<(), LinkError> {
        let model = self
            .remembered()
            .map(|r| r.model)
            .or_else(|| self.status.get().map(|s| s.camera.model))
            .unwrap_or(CameraModel::Gr3);
        let options = self.records().connect_options(&intent.camera_id);
        // The link of a camera the person restarted by hand can still count
        // as up: its session ends before the reconnect starts the next one.
        if self.camera_online() {
            self.health_step(|h| h.down(DownReason::User));
        }
        let connect =
            self.link()
                .connect(&intent.camera_id, model, options, None, Box::new(|_| {}));
        let connected = connect.await?;
        self.adopt_update_reconnect(&intent.camera_id, connected, options);
        Ok(())
    }

    async fn monitor_update(self, mut intent: UpdateIntent) {
        let api = self.api();
        if self.records().intent().is_none() {
            return;
        }
        // The time limit counts from the last answer of the camera that
        // waits for the confirmation, or from the person's last step, so an
        // update that waits for the person never runs out.
        let mut started = now();
        let mut failures = 0;
        loop {
            if self.update_cancelling() {
                match self.cancel_staged().await {
                    Ok(()) => {
                        self.records().clear_intent();
                        self.update.journal.set(None);
                        self.dismiss_error();
                        self.refresh_camera_package().await;
                    }
                    Err(error) => self.fail_update(error),
                }
                return;
            }
            if self.update.restart_request.get() {
                self.update.restart_request.set(false);
                if !self.restart_camera(&intent).await
                    && matches!(self.sheet(), Some(Sheet::InstallFailed))
                {
                    return;
                }
            }
            if self.update.reconnect.get() {
                self.update.reconnect.set(false);
                self.update.phase.set(UpdatePhase::Restarting {
                    kind: intent.kind,
                    step: RestartStep::Reconnecting,
                });
                if !self.rejoin_for_update(&intent).await {
                    if matches!(self.sheet(), Some(Sheet::InstallFailed)) {
                        return;
                    }
                    timer(Duration::from_secs(1)).await;
                    continue;
                }
            }
            // The camera tab's connect owns the sheet until it ends. The
            // journal of another camera, which the person may connect to
            // during a restart by hand, is not this update's.
            let other_camera = self.session_camera().as_ref() != Some(&intent.camera_id);
            if other_camera
                || self.flow_phase().restarting()
                    && (!self.camera_online() || self.connect_in_flight())
            {
                timer(Duration::from_millis(500)).await;
                continue;
            }
            // An answer from a session that ended during the read may be
            // another camera's.
            let Some(read) = self.within_session(api.update_snapshot()).await else {
                continue;
            };
            match read {
                Ok(state) => {
                    failures = 0;
                    self.note_journal(state.state);
                    let version = state.package.version.as_deref().unwrap_or_default();
                    match observe_update(
                        state.state,
                        version,
                        state.package.modules.as_ref(),
                        &intent,
                    ) {
                        UpdateObservation::Waiting => {
                            started = now();
                            // A camera that waits for its confirmation is
                            // not restarted for it.
                            self.update.restart_request.set(false);
                            self.update
                                .phase
                                .set(UpdatePhase::WaitingConfirm { kind: intent.kind });
                        }
                        UpdateObservation::Restart => {
                            if !intent.confirmed {
                                intent.confirmed = true;
                                let _ = self.records().save_intent(&intent);
                            }
                            if !matches!(
                                self.flow_phase(),
                                UpdatePhase::Restarting { .. } | UpdatePhase::ManualRestart { .. }
                            ) {
                                self.update
                                    .phase
                                    .set(UpdatePhase::Restart { kind: intent.kind });
                            }
                        }
                        UpdateObservation::Installed => {
                            self.update_installed(&intent, version).await;
                            return;
                        }
                        UpdateObservation::Stopped => {
                            self.records().clear_intent();
                            self.update.journal.set(None);
                            self.refresh_camera_package().await;
                            if intent.confirmed {
                                // The camera confirmed the update and started
                                // again on the version it had: the install
                                // did not run.
                                self.fail_update(UpdateError::NotInstalled {
                                    version: version.to_owned(),
                                });
                                return;
                            }
                            // The update left the camera without an
                            // install, as when another phone cancelled it:
                            // the pages show the camera as it is.
                            self.update.phase.set(UpdatePhase::Idle);
                            self.sheet.set(None);
                            self.update.shown.set(false);
                            return;
                        }
                    }
                }
                Err(_) => {
                    failures += 1;
                    // The card of the first start after an install can stay
                    // busy, and the update resource with it. A confirmed
                    // update whose camera runs its new version has
                    // installed. An update of the modules alone keeps the
                    // version, so the version does not tell.
                    if failures >= 3
                        && intent.confirmed
                        && !intent.target.is_empty()
                        && intent.target != intent.baseline
                        && self.camera_runs(&intent.target).await
                    {
                        app_info!("update: no update resource; the props name the new version");
                        self.update_installed(&intent, &intent.target).await;
                        return;
                    }
                    if failures >= 3 && !self.flow_phase().restarting() {
                        self.fail_update(UpdateError::ConnectionLost);
                        return;
                    }
                    // The camera went away while the restart waits for the
                    // person, who restarts it by hand: the link is down
                    // until the camera is back, and the camera tab's
                    // connect or the update's reconnect joins it again.
                    if failures >= 3 && self.flow_phase().waits_for_person() && self.camera_online()
                    {
                        failures = 0;
                        self.update
                            .phase
                            .set(UpdatePhase::ManualRestart { kind: intent.kind });
                        self.health_step(|h| h.down(DownReason::RecoveryExhausted));
                    }
                }
            }
            // Leave the intent for a later reconnect; never infer success or
            // delete on timeout. A restart the person runs may take longer.
            if self.flow_phase().waits_for_person() {
                started = now();
            } else if now().duration_since(started) > Duration::from_secs(600) {
                self.fail_update(UpdateError::ConnectionLost);
                return;
            }
            timer(Duration::from_secs(1)).await;
        }
    }

    /// Whether the props of the camera name GRKit `version`. The props need
    /// neither the update resource nor GRKit's answer.
    async fn camera_runs(self, version: &str) -> bool {
        let model = self
            .status
            .get()
            .map(|s| s.camera.model)
            .unwrap_or(CameraModel::Gr3);
        matches!(
            self.within_session(self.api().read_package(model)).await,
            Some(Ok((_, package))) if package.installed == version
        )
    }

    /// The camera runs the update of `intent`, at `version` as it reports
    /// it: the update ends, and the sheet or a notice says so.
    async fn update_installed(self, intent: &UpdateIntent, version: &str) {
        self.refresh_camera_package().await;
        let version = if intent.target.is_empty() {
            version.to_owned()
        } else {
            intent.target.clone()
        };
        self.update.phase.set(UpdatePhase::Installed {
            kind: intent.kind,
            version: version.clone(),
        });
        self.update.journal.set(None);
        self.update.staged.with(|staged| *staged = None);
        self.records().clear_intent();
        if !intent.modules.is_empty() {
            self.clear_module_draft();
        }
        self.records()
            .save_seen_version(&intent.camera_id, &version);
        if self.update.shown.get() {
            haptic(Haptic::Notification(HapticNotification::Success));
            self.sheet.set(Some(Sheet::Installed {
                version,
                previous: intent.baseline.clone(),
            }));
        } else {
            // Updates reads the new version; a toast says it once,
            // and the flow is idle.
            self.notify(Notice::Updated { version });
            self.update.phase.set(UpdatePhase::Idle);
        }
    }

    pub(super) async fn refresh_camera_package(self) {
        let model = self
            .status
            .get()
            .map(|s| s.camera.model)
            .unwrap_or(CameraModel::Gr3);
        let api = self.api();
        // What a session that ended during the reads answered is not the
        // camera of the session after it.
        if let Some(Ok(raw)) = self.within_session(api.update_package()).await
            && let Ok((camera, mut package)) = package_to_models(&raw, model)
        {
            package.available = self.offered_version();
            // Prefer camera metadata from the live props read when package omits it.
            let props = if camera.firmware.is_none() {
                match self.within_session(api.read_package(model)).await {
                    Some(props) => props.ok(),
                    None => return,
                }
            } else {
                None
            };
            if let Some((status, _)) = props {
                self.status.set(Some(status));
            } else {
                let device_id = self.status.get().and_then(|s| s.device_id);
                self.status.set(Some(CameraStatus {
                    camera,
                    powered_on: true,
                    device_id,
                }));
            }
            self.package.set(Some(package));
        }
    }

    /// After a connect: a GRKit that went up since this phone last saw the
    /// camera, with no update of this phone pending, was updated elsewhere
    /// or while the app was away.
    pub(super) fn note_installed_version(self, camera_id: &PeripheralId, installed: &str) {
        let records = self.records();
        // The release check without the camera asks which firmware it runs.
        if let Some(firmware) = self.status.get().and_then(|s| s.camera.firmware) {
            records.save_seen_firmware(camera_id, &firmware);
        }
        if records.intent().is_some() {
            return;
        }
        if let Some(seen) = records.seen_version(camera_id)
            && seen != installed
            && crate::domain::version_at_least(installed, &seen)
        {
            self.notify(Notice::Updated {
                version: installed.to_owned(),
            });
        }
        self.records().save_seen_version(camera_id, installed);
    }

    /// The person cancels the update: the running task, or the one that
    /// waits on the camera, ends it.
    pub fn cancel_update(self) {
        if !self.update_running() {
            self.resume_update();
        }
        // Without an update to resume, nothing would end the cancel.
        if self.update_running() {
            self.update.run.set(UpdateRun::Cancelling);
        }
    }

    /// This phone sent an update to `camera_id` that the camera confirmed:
    /// a camera without GRKit now means the install did not finish.
    pub(super) fn update_confirmed_for(self, camera_id: &PeripheralId) -> bool {
        self.records()
            .intent()
            .is_some_and(|i| i.confirmed && i.camera_id == *camera_id)
    }

    /// The restart step's main action: the phone turns the camera off and on
    /// again, then reads the version.
    pub fn restart_for_update(self) {
        self.set_frozen(false);
        self.update.restart_request.set(true);
        self.resume_update();
        // The step answers the tap at once; the running update turns the
        // camera off on its next pass. Without one, nothing reads the request.
        if !self.update_running() {
            self.update.restart_request.set(false);
        } else {
            self.update.phase.set(UpdatePhase::Restarting {
                kind: self.update.kind.get(),
                step: RestartStep::PoweringOff,
            });
        }
    }

    /// Reconnect after the person restarted the camera: the camera tab runs
    /// its usual connect, and the update goes on from what the camera answers.
    pub fn reconnect_for_update(self) {
        // The update's own reconnect: no connect sheet over Updates.
        self.update.reconnect.set(true);
        self.resume_update();
        if !self.update_running() {
            self.update.reconnect.set(false);
        }
    }

    /// The camera tab's connect after a restart by hand found no GRKit. The
    /// first start after an install can take a while, so the update's own
    /// reconnect, which waits for it, takes over. Whether it did: not when
    /// no update waits on a restart by hand.
    pub(super) fn reconnect_after_manual_restart(self) -> bool {
        if !self.update_running() || !matches!(self.flow_phase(), UpdatePhase::ManualRestart { .. })
        {
            return false;
        }
        app_info!("connect: no service after a restart by hand; the update reconnects");
        self.update.shown.set(true);
        self.sheet.set(Some(Sheet::Restart));
        self.reconnect_for_update();
        true
    }

    /// The restart is under way: it cannot be stopped or swiped away.
    pub fn update_restarting(self) -> bool {
        matches!(self.flow_phase(), UpdatePhase::Restarting { .. })
    }

    /// The user restarts the camera by hand: the sheet closes and the update
    /// waits on the camera, where the camera tab offers it again.
    pub fn restart_manually(self) {
        self.sheet.set(None);
        self.update.shown.set(false);
        // The connect after the restart must be allowed, and the update must
        // wait as long as the person needs.
        if self.update_running() {
            self.update.phase.set(UpdatePhase::ManualRestart {
                kind: self.update.kind.get(),
            });
        }
    }

    pub fn dismiss_install_failed(self) {
        self.sheet.set(None);
        self.update.shown.set(false);
    }

    /// Connect again after a restart that left GRKit off.
    pub fn reconnect_install_failed(self) {
        self.dismiss_install_failed();
        if let Some(camera) = self.remembered() {
            self.connect_camera(&camera.peripheral_id);
        }
    }

    pub fn dismiss_installed(self) {
        self.update.phase.set(UpdatePhase::Idle);
        self.sheet.set(None);
        self.update.shown.set(false);
        self.update.journal.set(None);
        self.stacks
            .update(|stacks| stacks[tab_index(Tab::Camera)].clear());
    }

    pub fn dismiss_error(self) {
        self.update.phase.set(UpdatePhase::Idle);
        self.sheet.set(None);
        self.update.shown.set(false);
    }

    pub fn retry_update(self) {
        self.dismiss_error();
        if self.records().intent().is_some() {
            self.reconnect_for_update();
        } else {
            self.begin_update(self.update.kind.get());
        }
    }

    /// A session with another camera: what the release check and the update
    /// state held was for the camera before.
    fn forget_camera_update(self, camera: Option<PeripheralId>) {
        batch(|| {
            self.forget_release();
            self.update.notice.set(None);
            self.update.journal.set(None);
        });
        self.update.staged.with(|staged| *staged = None);
        self.update.camera.with(|c| *c = camera);
    }

    /// The session's part in the update: a connect checks the release site
    /// and resumes an update that waits for this camera.
    pub(super) fn update_on(self, event: SessionEvent) {
        match event {
            SessionEvent::Started => {
                let camera = self.session_camera();
                if self.update.camera.with(|c| *c != camera) {
                    self.forget_camera_update(camera);
                }
                self.refresh_update_info();
                self.resume_update();
            }
            SessionEvent::Changed(crate::domain::changes::ChangeKind::Software) => {
                self.refresh_software()
            }
            SessionEvent::Pulled(Surface::Camera) => {
                // The camera page reads the camera's version again too.
                if self.camera_online() && !self.update_running() {
                    self.run(async move { self.refresh_camera_package().await });
                }
                self.refresh_update_info();
            }
            SessionEvent::Pulled(Surface::SoftwareUpdate) => self.refresh_update_info(),
            _ => {}
        }
    }
}

/// Demo screens (`dev::screens`).
#[cfg(demo)]
impl AppState {
    pub(crate) fn seed_update(self, phase: UpdatePhase) {
        self.update.shown.set(true);
        self.update.phase.set(phase);
    }

    pub(crate) fn seed_update_shown(self, shown: bool) {
        self.update.shown.set(shown);
    }

    pub(crate) fn seed_journal(self, journal: Option<JournalState>) {
        self.update.journal.set(journal);
    }
}
