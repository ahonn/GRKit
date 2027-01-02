//! The release check: the GRKit release that the site offers for the
//! connected camera, its notes, and the recipe presets of the release
//! index. The update itself (`update`) installs the release on offer.

use grkit_core::release_index::{IndexPreset, ModuleInfo};
use nsh_core::element::SignalEquals;
use nsh_core::prelude::*;

use super::AppState;
use crate::camera_api::ReleaseOffer;
use crate::domain::release_notes::VersionNotes;
use crate::domain::{ReleaseProblem, SiteFailure, refuses_updates, version_at_least};

/// The release check, kept in the app state (`Copy` handles). Only this
/// module reads and writes it; the rest of the store asks `AppState`.
#[derive(Clone, Copy)]
pub(super) struct ReleaseStore {
    checking: Signal<bool>,
    problem: Signal<Option<ReleaseProblem>>,
    notes: Signal<Vec<VersionNotes>>,
    /// The release on offer; every check notifies.
    release: Signal<Option<ReleaseOffer>>,
    /// The recipe presets of the release index.
    presets: Signal<Vec<IndexPreset>>,
}

impl ReleaseStore {
    pub(super) fn new() -> Self {
        Self {
            checking: signal(false),
            problem: signal(None),
            notes: signal(Vec::new()),
            release: signal_with(None, SignalEquals::Never),
            presets: signal(Vec::new()),
        }
    }
}

/// What the release check says of the installed GRKit.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ReleaseState {
    /// A newer version: the phone can install it.
    Available(String),
    UpToDate,
    /// The first check is under way.
    Checking,
    /// No answer: why.
    Problem(ReleaseProblem),
}

impl AppState {
    pub fn release_checking(self) -> bool {
        self.release.checking.get()
    }

    /// The notes of recent releases, from the last release check.
    pub fn release_notes(self) -> Vec<VersionNotes> {
        self.release.notes.get()
    }

    /// Why the phone cannot offer an update, after a failed check.
    /// What the person can do when grkit.app gave nothing: on the camera's
    /// Wi-Fi, the phone reaches the site over cellular data only.
    pub fn site_failure_body(self, failure: SiteFailure) -> String {
        crate::strings::tr(
            match failure {
                SiteFailure::Refused => "error.site_body",
                SiteFailure::NoAnswer if self.camera_online() => "error.cellular_body",
                SiteFailure::NoAnswer => "error.offline_body",
            },
            &[],
        )
    }

    pub fn release_problem(self) -> Option<ReleaseProblem> {
        self.release.problem.get()
    }

    /// The recipe presets of the release index.
    pub(super) fn index_presets(self) -> Vec<IndexPreset> {
        self.release.presets.get()
    }

    /// The official modules that the release on offer signs.
    pub(super) fn release_modules(self) -> Vec<(String, ModuleInfo)> {
        self.release.release.with(|release| {
            release
                .as_ref()
                .map_or_else(Vec::new, |release| release.modules.clone())
        })
    }

    /// What the release on offer says of its official module `id`.
    pub(super) fn release_module(self, id: &str) -> Option<ModuleInfo> {
        self.release.release.with(|release| {
            let modules = &release.as_ref()?.modules;
            let (_, info) = modules.iter().find(|(module, _)| module == id)?;
            Some(info.clone())
        })
    }

    /// The release on offer, which an update downloads.
    pub(super) fn offered_release(self) -> Option<ReleaseOffer> {
        self.release.release.get()
    }

    /// The version of the release on offer.
    pub(super) fn offered_version(self) -> Option<String> {
        self.release
            .release
            .with(|release| release.as_ref().map(|r| r.version.clone()))
    }

    /// What the release check says of the installed GRKit.
    pub fn release_state(self) -> ReleaseState {
        let package = self.package.get();
        let installed = package
            .as_ref()
            .map(|p| p.installed.clone())
            .unwrap_or_default();
        let monochrome = self.status.get().is_some_and(|s| s.camera.monochrome);
        match package.and_then(|p| p.available) {
            Some(latest) if !version_at_least(&installed, &latest) => {
                if refuses_updates(monochrome, &installed) {
                    ReleaseState::Problem(ReleaseProblem::NeedsComputer { version: latest })
                } else {
                    ReleaseState::Available(latest)
                }
            }
            Some(_) => ReleaseState::UpToDate,
            None if self.release_checking() => ReleaseState::Checking,
            // No answer and no check under way: another try is offered.
            None => ReleaseState::Problem(
                self.release_problem()
                    .unwrap_or(ReleaseProblem::Network(SiteFailure::NoAnswer)),
            ),
        }
    }

    /// Check the release site. A check that a reconnect overtakes runs again
    /// for the new connection, so no page waits on a dropped answer.
    pub fn refresh_update_info(self) {
        if self.release.checking.get() {
            return;
        }
        if self.update_running() {
            // A reconnect during an update reads a package without an offer.
            let known = self.offered_version();
            if known.is_some() {
                self.package.update(|p| {
                    if let Some(p) = p {
                        p.available = known;
                    }
                });
            }
            return;
        }
        if !self.camera_online() {
            return;
        }
        let Some(status) = self.status.get() else {
            return;
        };
        self.release.checking.set(true);
        self.release.problem.set(None);
        let release = self.api().latest_release(
            status.camera.model,
            status.camera.monochrome,
            status.camera.firmware.as_deref(),
            true,
        );
        self.run(async move {
            let release = self.within_session(release).await;
            let current = release.is_some();
            if let Some(release) = release {
                match release {
                    Ok(release) => {
                        log::info!(
                            "Release {} transfer estimate {} bytes",
                            release.version,
                            release.bytes
                        );
                        self.package.update(|p| {
                            if let Some(p) = p {
                                p.available = Some(release.version.clone());
                                // Transfer estimates are not the final archive's size.
                                p.package_bytes = 0;
                            }
                        });
                        self.release.notes.set(release.notes.clone());
                        self.release.presets.set(release.presets.clone());
                        // The cached release still offers its update, but
                        // the check itself failed.
                        if let Some(failure) = release.offline {
                            self.release
                                .problem
                                .set(Some(ReleaseProblem::Network(failure)));
                        }
                        self.release.release.set(Some(release));
                    }
                    Err(problem) => {
                        // No release for this camera: one from an earlier
                        // check offers nothing.
                        self.release.release.set(None);
                        self.package.update(|p| {
                            if let Some(p) = p {
                                p.available = None;
                            }
                        });
                        self.release.problem.set(Some(problem));
                    }
                }
            }
            self.release.checking.set(false);
            if !current {
                self.refresh_update_info();
            }
        });
        self.refresh_journal();
    }

    /// The notes from a check without the camera: the index is the same,
    /// so Update History reads them too.
    pub(super) fn keep_release_notes(self, notes: Vec<VersionNotes>) {
        self.release.notes.set(notes);
    }

    /// A session with another camera: the release check of the camera
    /// before offers nothing to this one (`update::forget_camera_update`).
    pub(super) fn forget_release(self) {
        batch(|| {
            self.release.release.set(None);
            self.release.notes.set(Vec::new());
            self.release.presets.set(Vec::new());
            self.release.problem.set(None);
        });
    }
}

/// Demo screens (`dev::screens`).
#[cfg(demo)]
impl AppState {
    pub(crate) fn seed_release_notes(self, notes: Vec<VersionNotes>) {
        self.release.notes.set(notes);
    }

    pub(crate) fn seed_presets(self, presets: Vec<IndexPreset>) {
        self.release.presets.set(presets);
    }

    pub(crate) fn seed_release_check(self, checking: bool, problem: Option<ReleaseProblem>) {
        self.release.checking.set(checking);
        self.release.problem.set(problem);
    }
}
