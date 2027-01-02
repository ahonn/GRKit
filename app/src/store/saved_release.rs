//! The GRKit of the saved camera while no camera is connected: the release
//! check from the GRKit and firmware that the phone last saw on it, and a
//! download of the release files ahead of the connect. A connect checks
//! again (`release`), and its update assembles the package from the
//! downloaded files.

use std::time::Duration;

use grkit_core::release_index::VersionNotes;
use nsh_core::element::SignalEquals;
use nsh_core::platform::Lifecycle;
use nsh_core::prelude::*;

use super::AppState;
use super::session::now_ms;
use crate::domain::{CameraModel, PeripheralId, refuses_updates, version_at_least};

/// The release site answers a check without the camera at most this often;
/// between two checks the phone reads the index that it kept.
const CHECK_INTERVAL: Duration = Duration::from_secs(6 * 60 * 60);
/// How often the watch looks at the lifecycle and the link.
const WATCH_INTERVAL: Duration = Duration::from_secs(1);
/// A check without an answer runs once more after this time. Just after a
/// session the phone is often still on its way back from the camera's
/// Wi-Fi to a network with Internet access.
const RETRY_AFTER: Duration = Duration::from_secs(15);

/// Where the release files are.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum SavedDownload {
    /// Not on the phone: the phone downloads them on Wi-Fi.
    Waiting,
    /// 0..=1.
    Downloading(f32),
    /// On the phone: a connect sends the update at once.
    Ready,
}

/// What the release check says of the GRKit on the saved camera.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum SavedCheck {
    /// The first check is under way.
    Checking,
    /// The phone does not know the camera's firmware: the next connect
    /// reads it.
    NeedsConnect,
    /// No answer, and no index kept.
    Failed,
    UpToDate,
    /// The GRKit on the camera refuses an update from the app
    /// (`refuses_updates`): a computer installs the latest one.
    NeedsComputer,
    Available(SavedDownload),
}

/// The GRKit on the saved camera, and the release for it.
#[derive(Clone, Debug, PartialEq)]
pub struct SavedRelease {
    pub camera_id: PeripheralId,
    pub model: CameraModel,
    /// The GRKit on the camera at its last connect.
    pub installed: String,
    /// The camera firmware at its last connect.
    pub firmware: Option<String>,
    /// The newest GRKit for the camera, after an answer.
    pub latest: Option<String>,
    pub notes: Vec<VersionNotes>,
    pub check: SavedCheck,
    /// The last check that asked the site had no answer: the rest comes
    /// from an earlier answer.
    pub stale: bool,
}

#[derive(Clone, Copy)]
pub(super) struct SavedReleaseStore {
    offer: Signal<Option<SavedRelease>>,
    /// A check asks the site or reads the index.
    checking: Signal<bool>,
    /// A check or its download runs.
    running: Stored<bool>,
}

impl SavedReleaseStore {
    pub(super) fn new() -> Self {
        Self {
            offer: signal_with(None, SignalEquals::Never),
            checking: signal(false),
            running: stored(false),
        }
    }
}

/// Whether a check asks the site, after the last answer at `last` ms.
fn ask_site(last: Option<u64>, now: u64) -> bool {
    last.is_none_or(|last| now.saturating_sub(last) >= CHECK_INTERVAL.as_millis() as u64)
}

impl AppState {
    /// The GRKit of the camera that the Connect page shows, while no camera
    /// is connected.
    pub fn saved_release(self) -> Option<SavedRelease> {
        if self.camera_online() {
            return None;
        }
        let camera = self.remembered()?;
        self.saved_update
            .offer
            .get()
            .filter(|offer| offer.camera_id == camera.peripheral_id)
    }

    /// A check for the saved camera is under way.
    pub fn saved_checking(self) -> bool {
        self.saved_update.checking.get()
    }

    /// Check for the saved camera now: the person asks for it.
    pub fn check_saved_release(self) {
        self.refresh_saved_release(true);
    }

    /// Check when the app comes to the foreground, when a session ends, and
    /// when another camera becomes the saved one. A check that an earlier
    /// check or its download holds back runs when it ends. A check without
    /// an answer runs once more a little later.
    pub(super) fn watch_saved_release(self) {
        spawn(async move {
            let retry_ticks = (RETRY_AFTER.as_secs() / WATCH_INTERVAL.as_secs()) as u32;
            let mut was_idle = false;
            let mut retry_in: Option<u32> = None;
            let mut due = false;
            // The saved camera of the last check.
            let mut checked: Option<PeripheralId> = None;
            loop {
                let idle = untracked(|| lifecycle() == Lifecycle::Active && !self.camera_online());
                let camera = untracked(|| self.remembered().map(|r| r.peripheral_id));
                if idle && (!was_idle || camera != checked) {
                    due = true;
                }
                if !idle {
                    retry_in = None;
                } else if due && !self.saved_update.running.get() {
                    due = false;
                    checked = camera;
                    self.refresh_saved_release(false);
                    retry_in = Some(retry_ticks);
                } else if let Some(ticks) = retry_in {
                    retry_in = ticks.checked_sub(1);
                    if ticks == 0 && untracked(|| self.saved_unanswered()) {
                        self.refresh_saved_release(false);
                    }
                }
                was_idle = idle;
                timer(WATCH_INTERVAL).await;
            }
        });
    }

    fn saved_unanswered(self) -> bool {
        self.saved_update.offer.with(|offer| {
            offer
                .as_ref()
                .is_some_and(|o| o.stale || o.check == SavedCheck::Failed)
        })
    }

    fn set_saved_download(self, download: SavedDownload) {
        self.saved_update.offer.update(|offer| {
            if let Some(offer) = offer {
                offer.check = SavedCheck::Available(download);
            }
        });
    }

    /// Check the release for the saved camera, and download its files on
    /// Wi-Fi. `force` asks the site within the check interval.
    fn refresh_saved_release(self, force: bool) {
        if self.saved_update.running.get() || self.camera_online() {
            return;
        }
        let offer = self.saved_update.offer;
        let Some(camera) = self.remembered() else {
            offer.set(None);
            return;
        };
        let records = self.records();
        let id = camera.peripheral_id.clone();
        let Some(installed) = records.seen_version(&id) else {
            offer.set(None);
            return;
        };
        let base = SavedRelease {
            camera_id: id.clone(),
            model: camera.model,
            installed: installed.clone(),
            firmware: records.seen_firmware(&id),
            latest: None,
            notes: Vec::new(),
            check: SavedCheck::Checking,
            stale: false,
        };
        let Some(firmware) = base.firmware.clone() else {
            offer.set(Some(SavedRelease {
                check: SavedCheck::NeedsConnect,
                ..base
            }));
            return;
        };
        // An earlier answer for this camera shows while the check runs.
        let previous = offer
            .get()
            .filter(|p| p.camera_id == id && p.installed == installed && p.latest.is_some());
        if previous.is_none() {
            offer.set(Some(base.clone()));
        }
        let online = force || ask_site(records.release_checked_ms(&id), now_ms());
        let check =
            self.api()
                .latest_release(camera.model, camera.monochrome, Some(&firmware), online);
        self.saved_update.running.replace(true);
        self.saved_update.checking.set(true);
        self.run(async move {
            let result = check.await;
            let answered = result
                .as_ref()
                .is_ok_and(|release| release.offline.is_none());
            if online && answered {
                self.records().save_release_checked(&id);
            }
            let stale = online && !answered;
            let done = move || {
                self.saved_update.checking.set(false);
                self.saved_update.running.replace(false);
            };
            // No answer and no index kept, or no release for this firmware.
            let Ok(release) = result else {
                offer.set(Some(match previous {
                    Some(previous) => SavedRelease {
                        stale: true,
                        ..previous
                    },
                    None => SavedRelease {
                        check: SavedCheck::Failed,
                        stale,
                        ..base
                    },
                }));
                done();
                return;
            };
            self.keep_release_notes(release.notes.clone());
            let up_to_date = version_at_least(&installed, &release.version);
            let refused = !up_to_date && refuses_updates(camera.monochrome, &installed);
            let ready = !up_to_date && release.package.cached();
            offer.set(Some(SavedRelease {
                latest: Some(release.version.clone()),
                notes: release.notes.clone(),
                check: if up_to_date {
                    SavedCheck::UpToDate
                } else if refused {
                    SavedCheck::NeedsComputer
                } else if ready {
                    SavedCheck::Available(SavedDownload::Ready)
                } else {
                    SavedCheck::Available(SavedDownload::Waiting)
                },
                stale,
                ..base
            }));
            self.saved_update.checking.set(false);
            if !up_to_date
                && !refused
                && !ready
                && crate::platform::internet_on_wifi().await
                && !self.camera_online()
            {
                self.set_saved_download(SavedDownload::Downloading(0.0));
                let progress = move |progress: f32| {
                    self.set_saved_download(SavedDownload::Downloading(progress));
                };
                let downloaded = release.package.prefetch(Box::new(progress)).await;
                if let Err(error) = &downloaded {
                    app_warn!("Release download ahead of a connect failed: {error}");
                }
                self.set_saved_download(if downloaded.is_ok() {
                    SavedDownload::Ready
                } else {
                    SavedDownload::Waiting
                });
            }
            done();
        });
    }
}

/// Demo screens (`dev::screens`).
#[cfg(demo)]
impl AppState {
    /// The GRKit of the saved camera, held still: no check replaces it.
    pub(crate) fn seed_saved_release(self, check: SavedCheck) {
        let Some(camera) = self.remembered() else {
            return;
        };
        self.saved_update.running.replace(true);
        let installed = match check {
            SavedCheck::Available(_) => "1.6.1",
            _ => "1.7.0",
        };
        self.saved_update.offer.set(Some(SavedRelease {
            camera_id: camera.peripheral_id,
            model: camera.model,
            installed: installed.into(),
            firmware: Some("2.21".into()),
            latest: Some("1.7.0".into()),
            notes: self.release_notes(),
            check,
            stale: false,
        }));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_site_answers_a_check_at_most_every_six_hours() {
        let hour = 60 * 60 * 1000;
        assert!(ask_site(None, 10 * hour));
        assert!(!ask_site(Some(10 * hour), 15 * hour));
        assert!(ask_site(Some(10 * hour), 16 * hour));
    }
}
