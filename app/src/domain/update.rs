//! The phases and errors of an update, as the camera service reports them.

use serde::{Deserialize, Serialize};

/// What a software request does: install a newer package.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum UpdateKind {
    Install,
}

/// Why an update stopped. A transport failure can leave its outcome unknown.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum UpdateError {
    /// The card needs this many free bytes before the send can finish.
    CardFull {
        bytes_needed: u64,
    },
    Service(String),
    /// Another request held the card each time the update asked for it:
    /// nothing was sent.
    CardBusy,
    /// The release could not be fetched: the network or the site.
    Download(String),
    /// The camera has a module that the update does not have.
    ModuleNotKept(String),
    /// The release does not make a valid package for this camera.
    PackageInvalid,
    /// The camera refused the package.
    Refused,
    /// The link dropped; reconnect and inspect the camera before retrying.
    ConnectionLost,
    /// The camera confirmed the update and started again on `version`, the
    /// one it had: the install did not run.
    NotInstalled {
        version: String,
    },
    /// The send stopped and the camera has no update waiting: it still runs
    /// `version`.
    NotSent {
        version: String,
    },
}

impl UpdateError {
    /// The step of the update sheet that this error stops at.
    pub fn failed_step(&self) -> UpdateStep {
        match self {
            UpdateError::Download(_)
            | UpdateError::ModuleNotKept(_)
            | UpdateError::PackageInvalid => UpdateStep::Download,
            UpdateError::CardFull { .. }
            | UpdateError::Service(_)
            | UpdateError::CardBusy
            | UpdateError::Refused
            | UpdateError::ConnectionLost
            | UpdateError::NotSent { .. } => UpdateStep::Send,
            UpdateError::NotInstalled { .. } => UpdateStep::Restart,
        }
    }
}

/// The steps of the update sheet, in order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum UpdateStep {
    Download,
    Send,
    /// Confirm on the camera.
    Confirm,
    Restart,
    /// All done.
    Done,
}

impl UpdateStep {
    /// The position of the step on the sheet, from 0.
    pub fn index(self) -> usize {
        self as usize
    }
}

/// Where a restart that the phone runs is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RestartStep {
    /// The phone asked the camera to turn off.
    PoweringOff,
    /// The camera is off; the phone wakes it over Bluetooth.
    PoweringOn,
    /// The camera is on; the phone joins it and reads the version.
    Reconnecting,
}

/// Phases of an update on the phone.
#[derive(Clone, Debug, PartialEq)]
pub enum UpdatePhase {
    Idle,
    /// The phone downloads and assembles the package.
    Downloading {
        progress: f32,
        kind: UpdateKind,
    },
    /// The camera takes the package and checks it before it answers, so the
    /// phone knows no progress.
    Sending {
        kind: UpdateKind,
    },
    WaitingConfirm {
        kind: UpdateKind,
    },
    Confirmed {
        kind: UpdateKind,
    },
    Restart {
        kind: UpdateKind,
    },
    /// The phone restarts the camera itself.
    Restarting {
        kind: UpdateKind,
        step: RestartStep,
    },
    /// The person restarts the camera, then reconnects.
    ManualRestart {
        kind: UpdateKind,
    },
    Installed {
        kind: UpdateKind,
        version: String,
    },
    Failed(UpdateError),
}

impl UpdatePhase {
    /// The camera restarts for the update: the phone asks for it, runs it,
    /// or waits for the person. The camera going away is the restart, not a
    /// lost connection.
    pub fn restarting(&self) -> bool {
        matches!(
            self,
            Self::Restart { .. } | Self::Restarting { .. } | Self::ManualRestart { .. }
        )
    }

    /// The restart waits for the person, who may take longer than any
    /// limit of the phone.
    pub fn waits_for_person(&self) -> bool {
        matches!(self, Self::Restart { .. } | Self::ManualRestart { .. })
    }
}

/// The step of the update sheet a phase is at.
pub fn update_step(phase: &UpdatePhase) -> UpdateStep {
    match phase {
        UpdatePhase::Idle | UpdatePhase::Downloading { .. } => UpdateStep::Download,
        UpdatePhase::Sending { .. } => UpdateStep::Send,
        UpdatePhase::WaitingConfirm { .. } => UpdateStep::Confirm,
        UpdatePhase::Confirmed { .. }
        | UpdatePhase::Restart { .. }
        | UpdatePhase::Restarting { .. }
        | UpdatePhase::ManualRestart { .. } => UpdateStep::Restart,
        UpdatePhase::Installed { .. } => UpdateStep::Done,
        UpdatePhase::Failed(error) => error.failed_step(),
    }
}

/// Why grkit.app gave the phone nothing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SiteFailure {
    /// No answer: the phone has no Internet, or the request timed out.
    NoAnswer,
    /// The site answered with an error, or with a file that did not check.
    Refused,
}

/// Why the phone cannot offer an update: what the Updates page
/// says.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ReleaseProblem {
    /// The release site gave nothing.
    Network(SiteFailure),
    /// The camera needs newer firmware; `required` is the newest the app
    /// supports.
    FirmwareTooOld { required: String },
    /// The camera firmware is newer than GRKit supports.
    FirmwareTooNew,
    /// The release index names a newer app contract.
    AppTooOld,
    /// The GRKit on the camera refuses `version` from the app
    /// (`refuses_updates`): a computer installs it.
    NeedsComputer { version: String },
}

/// The first GRKit that takes an update from the app on GR IV Monochrome.
const MONOCHROME_UPDATES_SINCE: &str = "1.9.1";

/// Whether the GRKit `installed` on the camera refuses every update from the
/// app. An older GRKit does not know the name of GR IV Monochrome. It says so
/// only after the whole package, so the version has to tell before the send.
pub fn refuses_updates(monochrome: bool, installed: &str) -> bool {
    monochrome && !super::version_at_least(installed, MONOCHROME_UPDATES_SINCE)
}

/// Whether the app can update a camera on `firmware`, given the firmware
/// versions it supports (in release order). `None` when supported.
pub fn firmware_problem(supported: &[&str], firmware: &str) -> Option<ReleaseProblem> {
    use super::version_at_least;
    if supported.contains(&firmware) {
        return None;
    }
    let newest = supported
        .iter()
        .copied()
        .reduce(|a, b| if version_at_least(b, a) { b } else { a })?;
    if version_at_least(firmware, newest) {
        Some(ReleaseProblem::FirmwareTooNew)
    } else {
        Some(ReleaseProblem::FirmwareTooOld {
            required: newest.to_owned(),
        })
    }
}

/// The room the card is short of for a package of `package_bytes`, when the
/// camera reports `free_bytes`. The camera keeps `CARD_SPARE_BYTES` free.
pub fn card_shortfall(package_bytes: u64, free_bytes: Option<u64>) -> Option<u64> {
    let need = package_bytes.saturating_add(CARD_SPARE_BYTES);
    free_bytes
        .filter(|free| *free < need)
        .map(|free| need - free)
}

/// What the camera keeps free on the card beside an update.
pub const CARD_SPARE_BYTES: u64 = 4 * 1024 * 1024;

/// The newest service protocol this app speaks (`GET /v1/ping`).
pub const SERVICE_PROTOCOL: u64 = 1;

/// A camera service that speaks a newer protocol needs a newer app.
pub fn needs_newer_app(ping_body: &str) -> bool {
    serde_json::from_str::<serde_json::Value>(ping_body)
        .ok()
        .and_then(|v| v.get("protocol")?.as_u64())
        .is_some_and(|protocol| protocol > SERVICE_PROTOCOL)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_an_old_grkit_on_monochrome_refuses_updates() {
        assert!(refuses_updates(true, "1.9.0"));
        assert!(!refuses_updates(true, "1.9.1"));
        assert!(!refuses_updates(false, "1.9.0"));
    }

    #[test]
    fn each_phase_maps_to_its_sheet_step() {
        let kind = UpdateKind::Install;
        assert_eq!(
            update_step(&UpdatePhase::Downloading {
                progress: 0.0,
                kind
            }),
            UpdateStep::Download
        );
        assert_eq!(
            update_step(&UpdatePhase::Sending { kind }),
            UpdateStep::Send
        );
        assert_eq!(
            update_step(&UpdatePhase::Restarting {
                kind,
                step: RestartStep::PoweringOn
            }),
            UpdateStep::Restart
        );
        assert_eq!(
            update_step(&UpdatePhase::ManualRestart { kind }),
            UpdateStep::Restart
        );
        assert_eq!(
            update_step(&UpdatePhase::Failed(UpdateError::Refused)),
            UpdateStep::Send
        );
        assert_eq!(
            update_step(&UpdatePhase::Failed(UpdateError::Download(String::new()))),
            UpdateStep::Download
        );
    }

    #[test]
    fn firmware_outside_the_list_is_too_old_or_too_new() {
        let supported = ["2.10", "2.21"];
        assert_eq!(firmware_problem(&supported, "2.21"), None);
        assert_eq!(
            firmware_problem(&supported, "2.00"),
            Some(ReleaseProblem::FirmwareTooOld {
                required: "2.21".into()
            })
        );
        assert_eq!(
            firmware_problem(&supported, "2.20"),
            Some(ReleaseProblem::FirmwareTooOld {
                required: "2.21".into()
            })
        );
        assert_eq!(
            firmware_problem(&supported, "2.30"),
            Some(ReleaseProblem::FirmwareTooNew)
        );
    }

    #[test]
    fn the_card_check_keeps_the_camera_spare() {
        assert_eq!(card_shortfall(10, None), None);
        assert_eq!(card_shortfall(10, Some(CARD_SPARE_BYTES + 10)), None);
        assert_eq!(card_shortfall(10, Some(CARD_SPARE_BYTES)), Some(10));
    }

    #[test]
    fn only_a_newer_protocol_needs_a_newer_app() {
        assert!(!needs_newer_app(r#"{"protocol":1,"bootId":"b"}"#));
        assert!(needs_newer_app(r#"{"protocol":2}"#));
        assert!(!needs_newer_app("not json"));
    }
}
