//! The Looks tab.

use nsh_core::prelude::*;

use super::DemoScreen;
use super::{EKTAR, PORTRA};
use crate::dev::fake_looks::DEMO_CUSTOM_ID;
use crate::domain::looks::LookUse;
use crate::domain::{JournalState, LinkError, LookError};

const TRIX: &str = "trix-400-mono-v1";
use crate::store::{Alert, Route, Sheet, Tab};

pub(super) const SCREENS: &[DemoScreen] = &[
    // L1 — Looks on the camera, in menu order.
    DemoScreen {
        id: "L1",
        key_text: "In Camera Menu",
        alert: false,
        seed: |seed| seed.looks(),
    },
    // L2 — an official Look.
    DemoScreen {
        id: "L2",
        key_text: "Show in Camera Menu",
        alert: false,
        seed: |seed| {
            let app = seed.app;
            seed.looks();
            app.push(Route::LookDetail(PORTRA.into()));
        },
    },
    // L3 — an imported Look.
    DemoScreen {
        id: "L3",
        key_text: "My LUT",
        alert: false,
        seed: |seed| {
            let app = seed.app;
            seed.looks();
            app.push(Route::LookDetail(DEMO_CUSTOM_ID.into()));
        },
    },
    // L4 — a new Look converted, ready to send.
    DemoScreen {
        id: "L4",
        key_text: "Put on Camera",
        alert: false,
        seed: |seed| {
            let app = seed.app;
            seed.looks();
            seed.import_draft(true);
            app.push(Route::LookImport);
        },
    },
    // L33 — a new Look the camera cannot make: another LUT input comes first.
    DemoScreen {
        id: "L33",
        key_text: "Try Another LUT Input",
        alert: false,
        seed: |seed| {
            let app = seed.app;
            seed.looks();
            seed.import_draft(true);
            app.seed_import_fit(grkit_core::color::Encoding::Vlog, grkit_core::fit::Grade::D);
            app.push(Route::LookImport);
        },
    },
    // L5 — delete the Look in use (alert).
    DemoScreen {
        id: "L5",
        key_text: "Delete Portra 400?",
        alert: true,
        seed: |seed| {
            let app = seed.app;
            let demo = seed.demo;
            demo.edit_looks(|f| f.set_uses(PORTRA, Vec::new()));
            seed.looks();
            app.push(Route::LookDetail(PORTRA.into()));
            seed.ask_delete();
        },
    },
    // L6 — a Look that recipes use cannot be deleted (alert).
    DemoScreen {
        id: "L6",
        key_text: "Can’t Delete Portra 400",
        alert: true,
        seed: |seed| {
            let app = seed.app;
            seed.looks();
            app.push(Route::LookDetail(PORTRA.into()));
            seed.ask_delete();
        },
    },
    // L7 — the Add page, one Look being added.
    DemoScreen {
        id: "L7",
        key_text: "Import File",
        alert: false,
        seed: |seed| {
            let app = seed.app;
            seed.looks();
            app.open_add();
            app.seed_adding("provia-100f-v1");
        },
    },
    // L9 — a new Look: file, LUT input, name and cover, before Import.
    DemoScreen {
        id: "L9",
        key_text: "LUT Input",
        alert: false,
        seed: |seed| {
            let app = seed.app;
            seed.looks();
            seed.import_draft(false);
            app.push(Route::LookImport);
        },
    },
    // L29 — Import under way: its progress over the waiting form.
    DemoScreen {
        id: "L29",
        key_text: "Importing Kodak Gold 200…",
        alert: false,
        seed: |seed| {
            let app = seed.app;
            seed.looks();
            app.seed_import_running(0.42);
            app.push(Route::LookImport);
        },
    },
    // L30 — Import failed: why, over the form, which can try again.
    DemoScreen {
        id: "L30",
        key_text: "Try Again",
        alert: false,
        seed: |seed| {
            let app = seed.app;
            seed.looks();
            app.seed_import_failed();
            app.push(Route::LookImport);
        },
    },
    // L10 — The Looks tab without a camera and with nothing kept.
    DemoScreen {
        id: "L10",
        key_text: "No Local Film Looks",
        alert: false,
        seed: |seed| {
            let app = seed.app;
            seed.disconnected();
            app.set_sheet(None);
            app.set_tab(Tab::Looks);
        },
    },
    // L11 — an update waits on the camera (read only).
    DemoScreen {
        id: "L11",
        key_text: "In Camera Menu",
        alert: false,
        seed: |seed| {
            let app = seed.app;
            let demo = seed.demo;
            seed.looks();
            // An update waits on the camera, which refuses Look changes.
            demo.set_journal(JournalState::Waiting);
            app.refresh_looks();
        },
    },
    // L12 — no room on the camera (alert).
    DemoScreen {
        id: "L12",
        key_text: "Camera Menu Is Full",
        alert: true,
        seed: |seed| {
            let app = seed.app;
            seed.looks();
            app.open_add();
            seed.alert_after_frames(Alert::Look(LookError::NoRoom));
        },
    },
    // L13 — the cover editor of an official Look.
    DemoScreen {
        id: "L13",
        key_text: "Film Name",
        alert: false,
        seed: |seed| {
            let app = seed.app;
            seed.looks();
            app.push(Route::LookDetail(PORTRA.into()));
            app.push(Route::LookCover(PORTRA.into()));
        },
    },
    // L14 — changes wait for a restart of the camera.
    DemoScreen {
        id: "L14",
        key_text: "1 Change Applies After Restart",
        alert: false,
        seed: |seed| {
            let demo = seed.demo;
            demo.edit_looks(|f| f.set_pending(DEMO_CUSTOM_ID));
            seed.looks();
        },
    },
    // L15 — a Look detail.
    DemoScreen {
        id: "L15",
        key_text: "Portra 400",
        alert: false,
        seed: |seed| {
            let app = seed.app;
            seed.looks();
            app.push(Route::LookDetail(PORTRA.into()));
        },
    },
    // L34 — a photo taken with the Look, opened from its page's grid once
    // the grid has read it.
    DemoScreen {
        id: "L34",
        key_text: "R0000129.JPG",
        alert: false,
        seed: |seed| {
            let app = seed.app;
            seed.looks();
            app.push(Route::LookDetail(PORTRA.into()));
            spawn(async move {
                timer(std::time::Duration::from_millis(600)).await;
                app.push(Route::LookPhoto {
                    look: PORTRA.into(),
                    path: "100RICOH/R0000129.JPG".into(),
                });
            });
        },
    },
    // L35 — Looks with My Photos: a Look with photos shows its newest, the
    // others their blurred cover.
    DemoScreen {
        id: "L35",
        key_text: "In Camera Menu",
        alert: false,
        seed: |seed| {
            seed.looks();
            seed.app
                .set_picture_style(crate::records::PictureStyle::Mine);
        },
    },
    // L17 — rename a Look: the system's name prompt over its page, which
    // a headless run does not show.
    DemoScreen {
        id: "L17",
        key_text: "Portra 400",
        alert: false,
        seed: |seed| {
            let app = seed.app;
            seed.looks();
            app.push(Route::LookDetail(PORTRA.into()));
            spawn(async move {
                timer(std::time::Duration::from_millis(600)).await;
                app.ask_rename_look(PORTRA.into());
            });
        },
    },
    // L18 — the card holds as many Looks as it can (alert).
    DemoScreen {
        id: "L18",
        key_text: "No Room on the Card",
        alert: true,
        seed: |seed| {
            let app = seed.app;
            seed.looks();
            app.open_add();
            seed.alert_after_frames(Alert::Look(LookError::CardFull));
        },
    },
    // L19 — the connection was lost during a change.
    DemoScreen {
        id: "L19",
        key_text: "Disconnected, so the change wasn’t saved",
        alert: false,
        seed: |seed| {
            let app = seed.app;
            seed.looks();
            app.seed_status(None);
            app.change_failed(crate::store::Alert::Look(LookError::ConnectionLost));
        },
    },
    // L20 — a restart for changed Looks, on the Looks tab: without the
    // camera, the phone's Looks show, else that the camera restarts.
    DemoScreen {
        id: "L20",
        key_text: "Restarting the Camera",
        alert: false,
        seed: |seed| seed.look_restart(),
    },
    // L21 — the connect that ends the restart.
    DemoScreen {
        id: "L21",
        key_text: "Connecting to RICOH GR III",
        alert: false,
        seed: |seed| {
            let app = seed.app;
            seed.look_restart();
            app.seed_look_restart(false, true);
            app.set_sheet(Some(Sheet::Connecting {
                step: crate::domain::ConnectStep::Wifi,
            }));
        },
    },
    // L22 — that connect failed.
    DemoScreen {
        id: "L22",
        key_text: "Camera Not Found",
        alert: false,
        seed: |seed| {
            let app = seed.app;
            seed.look_restart();
            app.seed_look_restart(false, true);
            app.set_sheet(Some(Sheet::ConnectError(LinkError::NotNearby)));
        },
    },
    // L23 — the camera has no standby: restart it by hand (alert).
    DemoScreen {
        id: "L23",
        key_text: "Restart the Camera",
        alert: true,
        seed: |seed| {
            seed.look_restart();
            seed.alert_after_frames(Alert::ManualRestart);
        },
    },
    // L24 — the camera is full, with changes waiting for a restart.
    DemoScreen {
        id: "L24",
        key_text: "50/50 · Full",
        alert: false,
        seed: |seed| {
            seed.demo.edit_looks(|f| {
                f.fill_camera();
                f.set_pending(DEMO_CUSTOM_ID);
            });
            seed.looks();
        },
    },
    // L25 — a Look on the card only, used by a recipe.
    DemoScreen {
        id: "L25",
        key_text: "Used by Recipes",
        alert: false,
        seed: |seed| {
            let app = seed.app;
            seed.recipe_on(2, EKTAR);
            seed.looks();
            app.refresh_recipes();
            app.push(Route::LookDetail(EKTAR.0.into()));
        },
    },
    // L26 — a Look on the card only, and the camera is full.
    DemoScreen {
        id: "L26",
        key_text: "The camera is full (50/50). Move a Film Look off the camera first.",
        alert: false,
        seed: |seed| {
            let app = seed.app;
            seed.demo.edit_looks(|f| f.fill_camera());
            seed.recipe_on(2, EKTAR);
            seed.looks();
            app.refresh_recipes();
            app.push(Route::LookDetail(EKTAR.0.into()));
        },
    },
    // L27 — move a Look that a recipe uses off the camera (alert).
    DemoScreen {
        id: "L27",
        key_text: "Move Tri-X 400 Off the Camera?",
        alert: true,
        seed: |seed| {
            let app = seed.app;
            seed.demo.edit_looks(|f| {
                f.set_uses(
                    TRIX,
                    vec![LookUse::Recipe {
                        slot: 1,
                        name: Some("Street".into()),
                        number: 0,
                    }],
                )
            });
            seed.looks();
            app.push(Route::LookDetail(TRIX.into()));
            spawn(async move {
                next_frame().await;
                next_frame().await;
                if let Some(look) = app.look(TRIX) {
                    crate::pages::look_pages::confirm_move_to_card(app, look);
                }
            });
        },
    },
    // L28 — the Add page when the camera is full.
    DemoScreen {
        id: "L28",
        key_text: "New Film Looks stay on the card only.",
        alert: false,
        seed: |seed| {
            let app = seed.app;
            seed.demo.edit_looks(|f| f.fill_camera());
            seed.looks();
            app.open_add();
        },
    },
    // L31 — the camera has no Film Looks.
    DemoScreen {
        id: "L31",
        key_text: "No Film Looks on the Camera",
        alert: false,
        seed: |seed| {
            seed.demo.edit_looks(|f| f.clear());
            seed.looks();
        },
    },
    // L32 — the first read of the camera's Film Looks failed: the list's
    // place, and Try Again.
    DemoScreen {
        id: "L32",
        key_text: "Couldn’t read the Film Looks on the camera.",
        alert: false,
        seed: |seed| {
            let app = seed.app;
            seed.looks();
            app.seed_looks_failed();
        },
    },
];
