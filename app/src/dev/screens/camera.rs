//! The Camera tab: adding and connecting a camera, and the home page.

use super::DemoScreen;
use crate::domain::{LinkError, ReleaseProblem, SiteFailure};
use crate::store::{Route, Sheet, Tab};

pub(super) const SCREENS: &[DemoScreen] = &[
    // A1 — first launch (empty Camera tab).
    DemoScreen {
        id: "A1",
        key_text: "Add Your Camera",
        alert: false,
        seed: |seed| {
            let app = seed.app;
            // Empty first launch: the demo camera stays nearby for Add Camera.
            seed.disconnected();
            app.set_sheet(None);
            app.set_tab(Tab::Camera);
        },
    },
    // A2 — camera nearby sheet.
    DemoScreen {
        id: "A2",
        key_text: "Connect",
        alert: false,
        seed: |seed| {
            let app = seed.app;
            seed.disconnected();
            app.set_tab(Tab::Camera);
            app.set_sheet(Some(Sheet::Nearby));
        },
    },
    // A3 — add a camera sheet.
    DemoScreen {
        id: "A3",
        key_text: "Add Camera",
        alert: false,
        seed: |seed| {
            let app = seed.app;
            seed.disconnected();
            app.set_tab(Tab::Camera);
            app.set_sheet(Some(Sheet::Scan));
            app.pin_scan_list();
        },
    },
    // A4 — connecting checklist.
    DemoScreen {
        id: "A4",
        key_text: "Connecting to RICOH GR III",
        alert: false,
        seed: |seed| {
            let app = seed.app;
            seed.disconnected();
            app.set_tab(Tab::Camera);
            app.set_sheet(Some(Sheet::Connecting {
                step: crate::domain::ConnectStep::Wifi,
            }));
        },
    },
    // A5 — connected, update available.
    DemoScreen {
        id: "A5",
        key_text: "GRKit 1.7.0 Available",
        alert: false,
        seed: |seed| {
            let app = seed.app;
            seed.saved();
            seed.connected_available();
            app.set_tab(Tab::Camera);
            app.set_sheet(None);
            app.refresh_looks();
            app.refresh_recipes();
            app.refresh_modules();
        },
    },
    // A6 — connected, up to date.
    DemoScreen {
        id: "A6",
        key_text: "GRKit on the camera is up to date",
        alert: false,
        seed: |seed| {
            let app = seed.app;
            seed.connected_up_to_date();
            app.set_tab(Tab::Camera);
            app.set_sheet(None);
            app.refresh_modules();
        },
    },
    // A7 — Settings tab.
    DemoScreen {
        id: "A7",
        key_text: "More from the Maker",
        alert: false,
        seed: |seed| {
            let app = seed.app;
            seed.saved();
            seed.connected_available();
            app.set_tab(Tab::Settings);
            app.set_sheet(None);
            app.refresh_modules();
        },
    },
    // A8 — saved cameras, none connected.
    DemoScreen {
        id: "A8",
        key_text: "Not Connected",
        alert: false,
        seed: |seed| {
            let app = seed.app;
            seed.saved();
            app.set_tab(Tab::Camera);
            app.set_sheet(None);
        },
    },
    // A10 — Add Camera found one camera.
    DemoScreen {
        id: "A10",
        key_text: "First time with this camera? On the camera, choose:",
        alert: false,
        seed: |seed| {
            let app = seed.app;
            seed.disconnected();
            app.set_tab(Tab::Camera);
            app.open_scan();
        },
    },
    // A11 — a connect error, in the connect sheet.
    DemoScreen {
        id: "A11",
        key_text: "Camera Wi‑Fi Unreachable",
        alert: false,
        seed: |seed| {
            let app = seed.app;
            seed.saved();
            app.set_tab(Tab::Camera);
            app.set_sheet(Some(Sheet::ConnectError(LinkError::WifiJoinTimeout)));
        },
    },
    // A12 — the camera has no GRKit.
    DemoScreen {
        id: "A12",
        key_text: "Camera Needs GRKit 1.7.0 or Later",
        alert: false,
        seed: |seed| {
            let app = seed.app;
            seed.disconnected();
            app.set_tab(Tab::Camera);
            app.set_sheet(Some(Sheet::ConnectError(LinkError::NeedsGrkit)));
        },
    },
    // A13 — Settings › Saved Cameras.
    DemoScreen {
        id: "A13",
        key_text: "Only one camera can connect at a time.",
        alert: false,
        seed: |seed| {
            let app = seed.app;
            seed.saved();
            seed.connected_available();
            app.set_tab(Tab::Settings);
            app.set_sheet(None);
            app.push(Route::SavedCameras);
        },
    },
    // A14 — Camera tab, no recipe or Look in use: the camera's own Image
    // Control.
    DemoScreen {
        id: "A14",
        key_text: "Image Control",
        alert: false,
        seed: |seed| {
            let (app, demo) = (seed.app, seed.demo);
            demo.edit_looks(|f| f.set_selected(None));
            demo.edit_recipes(|f| f.recipes.iter_mut().for_each(|r| r.current = false));
            seed.connected_up_to_date();
            app.set_tab(Tab::Camera);
            app.set_sheet(None);
            app.refresh_modules();
        },
    },
    // A15 — the settings of the recipe in use changed on the camera.
    DemoScreen {
        id: "A15",
        key_text: "Current Recipe · Changed",
        alert: false,
        seed: |seed| {
            let (app, demo) = (seed.app, seed.demo);
            demo.edit_recipes(|f| f.recipes.iter_mut().for_each(|r| r.current = false));
            seed.connected_up_to_date();
            app.seed_changed_recipe(1);
            app.set_tab(Tab::Camera);
            app.set_sheet(None);
            app.refresh_looks();
            app.refresh_recipes();
            app.refresh_modules();
        },
    },
    // A16 — the saved camera is on and nearby.
    DemoScreen {
        id: "A16",
        key_text: "On · Nearby",
        alert: false,
        seed: |seed| {
            let app = seed.app;
            seed.disconnected();
            // The simulated link lists its camera on and nearby.
            app.remember_camera(crate::domain::RememberedCamera::new(
                crate::dev::simulated_link::SIMULATED_ID,
                crate::domain::CameraModel::Gr3,
                "GR_A1B2C3",
            ));
            app.set_tab(Tab::Camera);
            app.set_sheet(None);
        },
    },
    // A17 — a silent connect looks for the saved camera.
    DemoScreen {
        id: "A17",
        key_text: "Looking for your camera…",
        alert: false,
        seed: |seed| {
            let app = seed.app;
            seed.saved();
            app.seed_auto_connecting();
            app.set_tab(Tab::Camera);
            app.set_sheet(None);
        },
    },
    // A18 — the phone restarts the saved camera: Connect waits.
    DemoScreen {
        id: "A18",
        key_text: "Restarting the Camera",
        alert: false,
        seed: |seed| {
            let app = seed.app;
            seed.saved();
            app.seed_look_restart(true, false);
            app.set_tab(Tab::Camera);
            app.set_sheet(None);
        },
    },
    // A19 — the saved camera has a newer GRKit, downloaded before the connect.
    DemoScreen {
        id: "A19",
        key_text: "GRKit 1.7.0 Downloaded · Connect to Install",
        alert: false,
        seed: |seed| {
            let app = seed.app;
            seed.saved();
            app.seed_saved_release(crate::store::SavedCheck::Available(
                crate::store::SavedDownload::Ready,
            ));
            app.set_tab(Tab::Camera);
            app.set_sheet(None);
        },
    },
    // A20 — the phone downloads the newer GRKit for the saved camera.
    DemoScreen {
        id: "A20",
        key_text: "Downloading GRKit 1.7.0…",
        alert: false,
        seed: |seed| {
            let app = seed.app;
            seed.saved();
            app.seed_saved_release(crate::store::SavedCheck::Available(
                crate::store::SavedDownload::Downloading(0.4),
            ));
            app.set_tab(Tab::Camera);
            app.set_sheet(None);
        },
    },
    // A21 — the saved camera's GRKit is the newest.
    DemoScreen {
        id: "A21",
        key_text: "GRKit 1.7.0 · Up to Date",
        alert: false,
        seed: |seed| {
            let app = seed.app;
            seed.saved();
            app.seed_saved_release(crate::store::SavedCheck::UpToDate);
            app.set_tab(Tab::Camera);
            app.set_sheet(None);
        },
    },
    // A22 — a camera that ran GRKit answers without its service.
    DemoScreen {
        id: "A22",
        key_text: "GRKit on the Camera Not Responding",
        alert: false,
        seed: |seed| {
            let app = seed.app;
            seed.saved();
            app.set_tab(Tab::Camera);
            app.set_sheet(Some(Sheet::ConnectError(LinkError::GrkitNotResponding)));
        },
    },
    // A23 — Add Camera finds nothing for a while: what keeps a camera away.
    DemoScreen {
        id: "A23",
        key_text: "Camera not showing up?",
        alert: false,
        seed: |seed| {
            let app = seed.app;
            seed.disconnected();
            seed.demo.configure(crate::dev::FakeConfig {
                away: true,
                ..crate::dev::FakeConfig::default()
            });
            app.set_tab(Tab::Camera);
            app.set_sheet(Some(Sheet::Scan));
            app.seed_scan_slow();
        },
    },
    // A24 — connected, a Film Look waits for a restart: the camera tab says so.
    DemoScreen {
        id: "A24",
        key_text: "1 Change Applies After Restart",
        alert: false,
        seed: |seed| {
            let app = seed.app;
            seed.demo
                .edit_looks(|f| f.set_pending(crate::dev::fake_looks::DEMO_CUSTOM_ID));
            seed.connected_up_to_date();
            app.set_sheet(None);
            app.set_tab(Tab::Camera);
        },
    },
    // H1 — Camera tab, connected, nothing read yet.
    DemoScreen {
        id: "H1",
        key_text: "label:Updates, Reading…",
        alert: false,
        seed: |seed| {
            let app = seed.app;
            seed.connected_status();
            app.seed_modules_loading();
            app.set_tab(Tab::Camera);
            app.set_sheet(None);
        },
    },
    // H2 — Camera tab, the Looks and modules read, the rest not yet.
    DemoScreen {
        id: "H2",
        key_text: "Film Looks",
        alert: false,
        seed: |seed| {
            let app = seed.app;
            seed.connected_status();
            // The release check has not answered yet.
            seed.package_without_release();
            app.seed_release_check(true, None);
            app.refresh_modules();
            app.refresh_looks();
            app.set_tab(Tab::Camera);
            app.set_sheet(None);
        },
    },
    // H3 — Camera tab, every read failed.
    DemoScreen {
        id: "H3",
        key_text: "Couldn’t check for updates",
        alert: false,
        seed: |seed| {
            let app = seed.app;
            seed.connected_status();
            seed.package_without_release();
            app.seed_release_check(false, Some(ReleaseProblem::Network(SiteFailure::NoAnswer)));
            app.seed_modules_failed();
            app.seed_looks_failed();
            app.seed_recipes_failed();
            app.set_tab(Tab::Camera);
            app.set_sheet(None);
        },
    },
];
