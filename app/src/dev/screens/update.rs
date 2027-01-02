//! Software updates: the release check, the update sheet, and its errors.

use nsh_core::prelude::*;

use super::DemoScreen;
use crate::dev::fake::FakeConfig;
use crate::domain::{
    CameraModel, JournalState, LinkError, ReleaseProblem, RestartStep, SiteFailure, UpdateError,
    UpdateKind, UpdatePhase,
};
use crate::store::{Route, Sheet, Tab};

pub(super) const SCREENS: &[DemoScreen] = &[
    // B1 — Updates (update available).
    DemoScreen {
        id: "B1",
        key_text: "What’s New",
        alert: false,
        seed: |seed| {
            let app = seed.app;
            seed.connected_available();
            app.set_tab(Tab::Camera);
            app.set_sheet(None);
            app.push(Route::SoftwareUpdate);
        },
    },
    // B2 — sending.
    DemoScreen {
        id: "B2",
        key_text: "Sending and checking can take a few minutes.",
        alert: false,
        seed: |seed| {
            let app = seed.app;
            seed.connected_available();
            seed.sending();
            app.set_tab(Tab::Camera);
            // The update sheet opens from Updates.
            app.push(Route::SoftwareUpdate);
            app.set_sheet(Some(Sheet::Sending));
        },
    },
    // B3 — confirm on the camera (countdown).
    DemoScreen {
        id: "B3",
        key_text: "Confirm on the Camera",
        alert: false,
        seed: |seed| {
            let app = seed.app;
            seed.connected_available();
            seed.waiting();
            app.set_tab(Tab::Camera);
            // The update sheet opens from Updates.
            app.push(Route::SoftwareUpdate);
            app.set_sheet(Some(Sheet::Confirm));
        },
    },
    // B4 — restart the camera.
    DemoScreen {
        id: "B4",
        key_text: "Restart the Camera",
        alert: false,
        seed: |seed| {
            let app = seed.app;
            seed.connected_available();
            seed.restart();
            app.set_tab(Tab::Camera);
            // The update sheet opens from Updates.
            app.push(Route::SoftwareUpdate);
            app.set_sheet(Some(Sheet::Restart));
        },
    },
    // B5 — update installed.
    DemoScreen {
        id: "B5",
        key_text: "GRKit 1.7.0 Is Installed on the Camera",
        alert: false,
        seed: |seed| {
            let app = seed.app;
            seed.connected_up_to_date();
            app.seed_update(UpdatePhase::Installed {
                kind: UpdateKind::Install,
                version: "1.7.0".into(),
            });
            app.set_tab(Tab::Camera);
            // The update sheet opens from Updates.
            app.push(Route::SoftwareUpdate);
            app.set_sheet(Some(Sheet::Installed {
                version: "1.7.0".into(),
                previous: "1.6.1".into(),
            }));
        },
    },
    // C4 — card full error.
    DemoScreen {
        id: "C4",
        key_text: "Card Is Full",
        alert: false,
        seed: |seed| {
            let app = seed.app;
            seed.connected_available();
            let error = UpdateError::CardFull {
                bytes_needed: 12 * 1024 * 1024,
            };
            app.seed_update(UpdatePhase::Failed(error.clone()));
            app.set_tab(Tab::Camera);
            // The update sheet opens from Updates.
            app.push(Route::SoftwareUpdate);
            app.set_sheet(Some(Sheet::Error(error)));
        },
    },
    // U1 — Updates, up to date.
    DemoScreen {
        id: "U1",
        key_text: "What’s New in This Version",
        alert: false,
        seed: |seed| {
            let app = seed.app;
            // A version with notes, so the page shows them.
            seed.connected_up_to_date_at("1.6.4");
            app.set_tab(Tab::Camera);
            app.push(Route::SoftwareUpdate);
        },
    },
    // U2 — Updates, checking: a bar holds the line's place.
    DemoScreen {
        id: "U2",
        key_text: "label:Reading…",
        alert: false,
        seed: |seed| seed.software_with(None, true),
    },
    // U3 — Updates, the check failed.
    DemoScreen {
        id: "U3",
        key_text: "Couldn’t check for updates",
        alert: false,
        seed: |seed| {
            seed.software_with(Some(ReleaseProblem::Network(SiteFailure::NoAnswer)), false)
        },
    },
    // U4 — Updates, the camera firmware is too old.
    DemoScreen {
        id: "U4",
        key_text: "Camera firmware needs an update",
        alert: false,
        seed: |seed| {
            let demo = seed.demo;
            // A GR III on 2.20, the release needs 2.21.
            demo.configure(FakeConfig {
                firmware: "2.20".into(),
                ..FakeConfig::default()
            });
            seed.software_with(
                Some(ReleaseProblem::FirmwareTooOld {
                    required: "2.21".into(),
                }),
                false,
            )
        },
    },
    // U5 — Updates, the firmware is newer than GRKit.
    DemoScreen {
        id: "U5",
        key_text: "This firmware isn’t supported yet",
        alert: false,
        seed: |seed| seed.software_with(Some(ReleaseProblem::FirmwareTooNew), false),
    },
    // U6 — Updates, the app is too old.
    DemoScreen {
        id: "U6",
        key_text: "GRKit app needs an update",
        alert: false,
        seed: |seed| seed.software_with(Some(ReleaseProblem::AppTooOld), false),
    },
    // U7 — The update sheet, downloading.
    DemoScreen {
        id: "U7",
        key_text: "35%",
        alert: false,
        seed: |seed| {
            let app = seed.app;
            seed.connected_available();
            app.seed_update(UpdatePhase::Downloading {
                progress: 0.35,
                kind: UpdateKind::Install,
            });
            app.set_tab(Tab::Camera);
            // The update sheet opens from Updates.
            app.push(Route::SoftwareUpdate);
            app.set_sheet(Some(Sheet::Sending));
        },
    },
    // U8 — The restart the phone runs.
    DemoScreen {
        id: "U8",
        key_text: "Restarting the Camera",
        alert: false,
        seed: |seed| {
            let app = seed.app;
            seed.connected_available();
            seed.restart();
            app.seed_update(UpdatePhase::Restarting {
                kind: UpdateKind::Install,
                step: RestartStep::PoweringOn,
            });
            app.set_tab(Tab::Camera);
            // The update sheet opens from Updates.
            app.push(Route::SoftwareUpdate);
            app.set_sheet(Some(Sheet::Restart));
        },
    },
    // U9 — The person restarts the camera.
    DemoScreen {
        id: "U9",
        key_text: "Turn the camera off and on, then tap Reconnect.",
        alert: false,
        seed: |seed| {
            let app = seed.app;
            seed.connected_available();
            seed.restart();
            app.set_tab(Tab::Camera);
            // The update sheet opens from Updates.
            app.push(Route::SoftwareUpdate);
            app.set_sheet(Some(Sheet::Restart));
            // From the taller step before, as in an update: the sheet must
            // shrink with it.
            spawn(async move {
                timer(std::time::Duration::from_millis(800)).await;
                app.seed_update(UpdatePhase::ManualRestart {
                    kind: UpdateKind::Install,
                });
            });
        },
    },
    // U10 — Cancel the update (alert).
    DemoScreen {
        id: "U10",
        key_text: "Cancel the Update?",
        alert: true,
        seed: |seed| {
            let app = seed.app;
            seed.connected_available();
            seed.sending();
            app.set_tab(Tab::Camera);
            // The update sheet opens from Updates.
            app.push(Route::SoftwareUpdate);
            app.set_sheet(Some(Sheet::Sending));
            spawn(async move {
                next_frame().await;
                next_frame().await;
                crate::pages::ask_cancel_update(app);
            });
        },
    },
    // U11 — The connection was lost during the update.
    DemoScreen {
        id: "U11",
        key_text: "Camera Disconnected",
        alert: false,
        seed: |seed| seed.update_error(UpdateError::ConnectionLost),
    },
    // U12 — The download failed.
    DemoScreen {
        id: "U12",
        key_text: "Couldn’t Download the Update",
        alert: false,
        seed: |seed| {
            seed.update_error(UpdateError::Download(crate::strings::tr(
                "error.cellular_body",
                &[],
            )))
        },
    },
    // U13 — The camera refused the package.
    DemoScreen {
        id: "U13",
        key_text: "The Camera Refused the Update",
        alert: false,
        seed: |seed| seed.update_error(UpdateError::Refused),
    },
    // U14 — Camera tab, an update waits for its confirmation.
    DemoScreen {
        id: "U14",
        key_text: "GRKit 1.7.0 Waiting to Confirm",
        alert: false,
        seed: |seed| {
            let app = seed.app;
            seed.connected_available();
            seed.camera_journal(JournalState::Waiting);
            app.set_tab(Tab::Camera);
            app.set_sheet(None);
            app.refresh_looks();
        },
    },
    // U15 — Camera tab, an update waits for a restart.
    DemoScreen {
        id: "U15",
        key_text: "GRKit 1.7.0 Ready to Install",
        alert: false,
        seed: |seed| {
            let app = seed.app;
            seed.connected_available();
            seed.camera_journal(JournalState::Confirmed);
            app.set_tab(Tab::Camera);
            app.set_sheet(None);
            app.refresh_looks();
        },
    },
    // U16 — A confirmed update did not install.
    DemoScreen {
        id: "U16",
        key_text: "Update Didn’t Finish",
        alert: false,
        seed: |seed| {
            let app = seed.app;
            seed.saved();
            app.set_tab(Tab::Camera);
            app.set_sheet(Some(Sheet::InstallFailed));
        },
    },
    // U17 — GRKit was updated while the app was away (toast).
    DemoScreen {
        id: "U17",
        key_text: "GRKit on the camera updated to 1.7.0",
        alert: false,
        seed: |seed| {
            let app = seed.app;
            seed.connected_up_to_date();
            app.set_tab(Tab::Camera);
            app.set_sheet(None);
            app.refresh_looks();
            app.notify(crate::store::Notice::Updated {
                version: "1.7.0".into(),
            });
        },
    },
    // U18 — The camera's GRKit is newer than the app.
    DemoScreen {
        id: "U18",
        key_text: "GRKit App Needs an Update",
        alert: false,
        seed: |seed| {
            let app = seed.app;
            seed.saved();
            app.set_tab(Tab::Camera);
            app.set_sheet(Some(Sheet::ConnectError(LinkError::AppTooOld)));
        },
    },
    // U19 — Update History.
    DemoScreen {
        id: "U19",
        key_text: "View on GitHub",
        alert: false,
        seed: |seed| {
            let app = seed.app;
            seed.connected_available();
            app.set_tab(Tab::Camera);
            app.set_sheet(None);
            app.push(Route::SoftwareUpdate);
            app.push(Route::ReleaseHistory);
        },
    },
    // U20 — Updates without a connect: the downloaded GRKit for the saved
    // camera, and Connect.
    DemoScreen {
        id: "U20",
        key_text: "RICOH GR III · Downloaded",
        alert: false,
        seed: |seed| {
            let app = seed.app;
            seed.saved();
            app.seed_saved_release(crate::store::SavedCheck::Available(
                crate::store::SavedDownload::Ready,
            ));
            app.set_tab(Tab::Camera);
            app.set_sheet(None);
            app.push(Route::SoftwareUpdate);
        },
    },
    // U21 — Updates without a connect: the saved camera's GRKit is the
    // newest; Check for Updates and its notes.
    DemoScreen {
        id: "U21",
        key_text: "What’s New in This Version",
        alert: false,
        seed: |seed| {
            let app = seed.app;
            seed.saved();
            app.seed_saved_release(crate::store::SavedCheck::UpToDate);
            app.set_tab(Tab::Camera);
            app.set_sheet(None);
            app.push(Route::SoftwareUpdate);
        },
    },
    // U22 — Updates without a connect: the camera confirmed the update and
    // waits for a restart by hand.
    DemoScreen {
        id: "U22",
        key_text: "GRKit 1.7.0 Ready to Install",
        alert: false,
        seed: |seed| {
            let app = seed.app;
            seed.saved();
            app.seed_saved_release(crate::store::SavedCheck::Available(
                crate::store::SavedDownload::Ready,
            ));
            app.seed_manual_restart("1.7.0");
            app.set_tab(Tab::Camera);
            app.set_sheet(None);
            app.push(Route::SoftwareUpdate);
        },
    },
    // U23 — Updates, with a module that is new in the version on offer.
    DemoScreen {
        id: "U23",
        key_text: "New Modules",
        alert: false,
        seed: |seed| seed.new_module(),
    },
    // U24 — the new module is added: it installs with the update.
    DemoScreen {
        id: "U24",
        key_text: "Installs with this update.",
        alert: false,
        seed: |seed| {
            seed.new_module();
            seed.app.toggle_module_add("WIRELESS");
        },
    },
    // U25 — Updates, GR IV Monochrome with a GRKit that refuses an update
    // from the app.
    DemoScreen {
        id: "U25",
        key_text: "Install the update with a computer",
        alert: false,
        seed: |seed| {
            seed.demo.configure(FakeConfig {
                model: CameraModel::Gr4,
                monochrome: true,
                firmware: "1.10".into(),
                installed: "1.9.0".into(),
                available: "1.9.1".into(),
                ..FakeConfig::default()
            });
            seed.connected_available();
            seed.app.set_tab(Tab::Camera);
            seed.app.push(Route::SoftwareUpdate);
        },
    },
];
