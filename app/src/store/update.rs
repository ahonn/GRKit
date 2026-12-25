//! The update of GRKit on the camera: the download and send of the release
//! on offer (`release`), the camera's confirmation, and the restart that
//! installs it. The camera journal is authoritative across reconnects.

mod monitor;
mod restart;
mod stage;

use nsh_core::prelude::*;

use super::release::ReleaseState;
use super::session::{SessionEvent, Surface, now_ms};
use super::{Alert, AppState, Notice, Sheet, Tab, tab_index};
use crate::domain::{
    CameraModel, CameraStatus, JournalState, PeripheralId, ReleaseProblem, RestartStep,
    SiteFailure, UpdateError, UpdateIntent, UpdateKind, UpdatePhase, package_to_models,
};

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
    /// The person reconnects an update whose send stopped: a camera that
    /// then has nothing to install is said in the sheet.
    retry: Signal<bool>,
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
            retry: signal(false),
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

    /// The phase the update sheet shows. A reconnect that the person started
    /// after a send stopped shows as the send, not as a restart.
    pub fn sheet_phase(self) -> UpdatePhase {
        match self.flow_phase() {
            UpdatePhase::Restarting {
                kind,
                step: RestartStep::Reconnecting,
            } if self.update.retry.get() => UpdatePhase::Sending { kind },
            phase => phase,
        }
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
            // The diagnostic log tells why each update stopped.
            app_warn!("update stopped: {error:?}");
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
    pub fn update_restart_pending(self) -> bool {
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
    /// and the update stays there. The camera refuses to cancel an update
    /// that it confirmed, so a restart by hand has no cancel either.
    pub fn update_waits_on_camera(self) -> bool {
        matches!(
            self.flow_phase(),
            UpdatePhase::WaitingConfirm { .. }
                | UpdatePhase::Confirmed { .. }
                | UpdatePhase::Restart { .. }
                | UpdatePhase::ManualRestart { .. }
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
        self.update.retry.set(false);
        self.update.run.set(UpdateRun::Idle);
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
        if let Some(Sheet::Installed { version, previous }) = self.sheet.get() {
            self.review_after_update(&previous, &version);
        }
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
        if self.records().intent().is_none() {
            self.dismiss_error();
            self.begin_update(self.update.kind.get());
            return;
        }
        // The send stopped: the sheet stays on its step while the update
        // reconnects, and then shows what the camera has.
        self.update.retry.set(true);
        self.update.shown.set(true);
        self.update.phase.set(UpdatePhase::Sending {
            kind: self.update.kind.get(),
        });
        self.sheet.set(Some(Sheet::Sending));
        self.reconnect_for_update();
        if !self.update_running() {
            self.update.retry.set(false);
            self.fail_update(UpdateError::ConnectionLost);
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

    /// The saved camera confirmed the update to `target` and left for a
    /// restart by hand.
    pub(crate) fn seed_manual_restart(self, target: &str) {
        let Some(camera_id) = self.camera_id() else {
            return;
        };
        let kind = UpdateKind::Install;
        let _ = self.records().save_intent(&UpdateIntent {
            camera_id,
            kind,
            baseline: "1.6.1".into(),
            target: target.into(),
            confirmed: true,
            modules: Vec::new(),
        });
        self.update.phase.set(UpdatePhase::ManualRestart { kind });
    }

    pub(crate) fn seed_update_shown(self, shown: bool) {
        self.update.shown.set(shown);
    }

    pub(crate) fn seed_journal(self, journal: Option<JournalState>) {
        self.update.journal.set(journal);
    }
}
