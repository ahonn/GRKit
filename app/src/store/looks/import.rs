//! A new Look made from a LUT or preset file on the phone.

use std::{cell::RefCell, collections::BTreeSet};

use grkit_core::{color::Encoding, cover::Cover, fit::Grade};
use nsh_core::picker::FilePickRequest;
use nsh_core::prelude::*;

use super::{LookAction, LookKey};
use crate::domain::{
    LookError, look_media,
    looks::{LookChange, import_id, name_from_file},
    valid_name,
};
use crate::store::alerts::{HudGuard, HudTask};
use crate::store::session::off_thread;
use crate::store::{Alert, AppState, Route, Tab};

/// A Look being made from a file on the phone. The page is a form, as the
/// site's: nothing converts until Import, which shows its progress and then
/// the result.
#[derive(Clone, Debug, PartialEq)]
pub struct ImportDraft {
    pub file_name: String,
    pub id: String,
    pub name: String,
    /// The LUT input, or `None` for the one the data suggests.
    pub input: Option<Encoding>,
    /// The cover chosen in the form, or `None` for the default one.
    pub cover: Option<Cover>,
    /// Import runs: the share of its work done, from 0 to 1.
    pub progress: Option<f32>,
    /// The number of the last Import, so that a result for an earlier one,
    /// or for a draft that closed, is dropped. Each Import and each Stop
    /// takes a number no draft had before (`ImportState::runs`).
    pub run: u64,
    /// The result of Import: the LUT input it used (`None` for a preset)
    /// and its grade. The page shows the result.
    pub converted: Option<(Option<Encoding>, Grade)>,
    pub sending: bool,
    pub error: Option<LookError>,
}

impl ImportDraft {
    /// The file is a Lightroom preset, which has no LUT input.
    pub fn preset(&self) -> bool {
        self.file_name.to_ascii_lowercase().ends_with(".xmp")
    }
}

/// The Import under way, kept in the Looks state.
#[derive(Clone, Copy)]
pub(super) struct ImportState {
    draft: Signal<Option<ImportDraft>>,
    /// The modal of the Import under way.
    hud: Stored<Option<HudGuard>>,
    /// The Look file that Import made.
    grf: Stored<RefCell<Option<Vec<u8>>>>,
    /// The file of the draft, kept to convert again with another input.
    source: Stored<RefCell<Option<Vec<u8>>>>,
    /// The last run number given (`ImportDraft::run`), across drafts: a
    /// conversion of a closed draft does not land in a newer one.
    runs: Stored<u64>,
}

impl ImportState {
    pub(super) fn new() -> Self {
        Self {
            draft: signal(None),
            hud: stored(None),
            grf: stored(RefCell::new(None)),
            source: stored(RefCell::new(None)),
            runs: stored(0),
        }
    }

    /// A run number that no draft had before.
    fn next_run(self) -> u64 {
        self.runs.with(|runs| {
            *runs += 1;
            *runs
        })
    }
}

impl AppState {
    pub fn import_draft(self) -> Option<ImportDraft> {
        self.looks.import.draft.get()
    }

    /// The Look file that Import made, once Import is done.
    pub(super) fn import_grf(self) -> Option<Vec<u8>> {
        self.looks.import.grf.with(|g| g.borrow().clone())
    }

    /// The cover the Look being imported gets: the one chosen in the cover
    /// editor, else the default cover of its name as it is now.
    pub fn import_cover(self) -> Option<Cover> {
        let draft = self.looks.import.draft.get()?;
        draft.cover.clone().or_else(|| self.import_default_cover())
    }

    /// The cover of an import without a chosen one: the cover of its file
    /// name, as the site gives it (`Cover::for_file`).
    pub fn import_default_cover(self) -> Option<Cover> {
        let draft = self.looks.import.draft.get()?;
        Some(Cover::for_file(&draft.file_name))
    }

    fn taken_ids(self) -> BTreeSet<String> {
        let mut taken: BTreeSet<String> = self
            .looks
            .snapshot
            .live()
            .map(|s| s.ids().into_iter().collect())
            .unwrap_or_default();
        if let Some(items) = self.catalog_items() {
            taken.extend(items.into_iter().map(|item| item.look.id));
        }
        taken
    }

    /// Pick a LUT or preset file and make a new Look from it.
    pub fn begin_import(self) {
        self.set_sheet(None);
        self.spawn_task(async move {
            let files = pick_files(FilePickRequest::new(false, 1)).await;
            let Some(file) = files.into_iter().next() else {
                return;
            };
            let bytes = file.data.bytes().to_vec();
            self.start_import(file.name, bytes);
        });
    }

    /// Open the import form for `bytes` (a LUT or preset named
    /// `file_name`): its name and cover come from the file name. Nothing
    /// converts until Import (`run_import`).
    pub fn start_import(self, file_name: String, bytes: Vec<u8>) {
        let name = name_from_file(&file_name);
        let id = import_id(&name, &self.taken_ids());
        self.looks.import.draft.set(Some(ImportDraft {
            file_name,
            id,
            name,
            input: None,
            cover: None,
            progress: None,
            run: 0,
            converted: None,
            sending: false,
            error: None,
        }));
        self.looks.import.grf.with(|g| *g.borrow_mut() = None);
        self.looks
            .import
            .source
            .with(|s| *s.borrow_mut() = Some(bytes));
        if self.tab() != Tab::Looks {
            self.set_tab(Tab::Looks);
        }
        if self.import_depth().is_none() {
            self.push(Route::LookImport);
        }
    }

    /// The depth of the import page on the Looks tab.
    fn import_depth(self) -> Option<usize> {
        (0..crate::store::MAX_DEPTH)
            .find(|depth| self.route_at(Tab::Looks, *depth) == Some(Route::LookImport))
    }

    /// Convert the draft's file with its input on a worker thread, and
    /// show its progress. A result for an earlier run, or for a draft that
    /// closed, is dropped.
    fn convert_import(self, run: u64) {
        let Some(draft) = self.looks.import.draft.get() else {
            return;
        };
        let Some(bytes) = self.looks.import.source.with(|s| s.borrow().clone()) else {
            return;
        };
        let current =
            move |app: AppState| app.looks.import.draft.get().is_some_and(|d| d.run == run);
        self.spawn_task(async move {
            let Some(base_gamma) = self.base_gamma().await else {
                if current(self) {
                    self.fail_draft(LookError::ImportOffline);
                }
                return;
            };
            // The worker sends each whole percent; the channel closes
            // with the work.
            let (tx, rx) = async_channel::unbounded::<f32>();
            spawn(async move {
                while let Ok(fraction) = rx.recv().await {
                    if !current(self) {
                        return;
                    }
                    self.looks.import.draft.update(|draft| {
                        if let Some(draft) = draft.as_mut().filter(|d| d.progress.is_some()) {
                            draft.progress = Some(fraction);
                        }
                    });
                    self.looks.import.hud.with(|hud| {
                        if let Some(hud) = hud {
                            hud.progress(fraction);
                        }
                    });
                }
            });
            let input = draft.input;
            let (file_name, id, name) = (draft.file_name, draft.id, draft.name);
            let result = off_thread(move || {
                let sent = std::cell::Cell::new(-1);
                let progress = |fraction: f64| {
                    let percent = (fraction * 100.0) as i32;
                    if percent > sent.get() {
                        sent.set(percent);
                        let _ = tx.try_send(fraction as f32);
                    }
                };
                look_media::import(
                    &bytes,
                    &file_name,
                    &id,
                    &name,
                    &base_gamma,
                    input,
                    &progress,
                )
            })
            .await;
            if !current(self) {
                return;
            }
            match result {
                Some(Ok(imported)) => {
                    self.looks
                        .import
                        .grf
                        .with(|g| *g.borrow_mut() = Some(imported.grf));
                    self.looks.import.draft.update(|draft| {
                        if let Some(draft) = draft {
                            draft.progress = None;
                            draft.converted = Some((imported.input, imported.grade));
                        }
                    });
                    self.hide_import_hud();
                }
                Some(Err(error)) => {
                    log::warn!("Import failed: {error:#}");
                    self.fail_draft(LookError::ImportFailed(error.to_string()));
                }
                None => self.fail_draft(LookError::ImportFailed(String::new())),
            }
        });
    }

    /// The modal of the Import closes.
    fn hide_import_hud(self) {
        self.looks.import.hud.with(Option::take);
    }

    fn fail_draft(self, error: LookError) {
        self.hide_import_hud();
        self.looks.import.draft.update(|draft| {
            if let Some(draft) = draft {
                draft.progress = None;
                draft.error = Some(error);
            }
        });
    }

    pub fn set_import_name(self, name: String) {
        self.looks.import.draft.update(|draft| {
            if let Some(draft) = draft {
                draft.name = name;
            }
        });
    }

    /// The LUT input that Import uses, or `None` for the suggested one.
    pub fn set_import_input(self, input: Option<Encoding>) {
        self.looks.import.draft.update(|draft| {
            if let Some(draft) = draft {
                draft.input = input;
            }
        });
    }

    /// The cover from the cover editor, or `None` for the default cover.
    pub fn set_import_cover(self, cover: Option<Cover>) {
        self.looks.import.draft.update(|draft| {
            if let Some(draft) = draft {
                draft.cover = cover;
            }
        });
    }

    /// The form can import: a valid name and a cover the camera can draw,
    /// and no Import running.
    pub fn import_ready(self) -> bool {
        self.looks.import.draft.get().is_some_and(|draft| {
            draft.progress.is_none()
                && valid_name(draft.name.trim())
                && self.import_cover().is_some_and(|cover| cover.fits())
        })
    }

    /// Import: convert the file with the form's input, then show the result.
    /// A modal holds the app meanwhile, with the progress and a way to stop.
    pub fn run_import(self) {
        let Some(draft) = self.looks.import.draft.get() else {
            return;
        };
        if draft.progress.is_some() {
            return;
        }
        if !valid_name(draft.name.trim()) {
            self.alert(Alert::Look(LookError::InvalidName));
            return;
        }
        let run = self.looks.import.next_run();
        self.looks.import.grf.with(|g| *g.borrow_mut() = None);
        self.looks.import.draft.update(|draft| {
            if let Some(draft) = draft {
                draft.run = run;
                draft.progress = Some(0.0);
                draft.converted = None;
                draft.error = None;
            }
        });
        self.show_import_hud(draft.name.trim().to_owned(), 0.0);
        self.convert_import(run);
    }

    /// Hold the app with the modal of the Import of `name`, at `progress`,
    /// with a way to stop it.
    fn show_import_hud(self, name: String, progress: f32) {
        let hud =
            self.show_hud_cancellable(HudTask::Importing { name }, move || self.stop_import());
        hud.progress(progress);
        self.looks.import.hud.with(|slot| *slot = Some(hud));
    }

    /// Stop the Import under way: its result is dropped, and the form
    /// stays as it was.
    pub fn stop_import(self) {
        self.hide_import_hud();
        let run = self.looks.import.next_run();
        self.looks.import.draft.update(|draft| {
            if let Some(draft) = draft {
                // A later run number drops the result of this one.
                draft.run = run;
                draft.progress = None;
            }
        });
    }

    /// Close the pages above the import page.
    pub fn back_to_import(self) {
        if let Some(depth) = self.import_depth() {
            self.pop_to(Tab::Looks, depth + 1);
        }
    }

    /// Send the converted Look to the camera.
    pub fn send_import(self) {
        let Some(draft) = self.looks.import.draft.get() else {
            return;
        };
        let Some(grf) = self.looks.import.grf.with(|g| g.borrow().clone()) else {
            return;
        };
        let name = draft.name.trim().to_owned();
        if !valid_name(&name) {
            self.alert(Alert::Look(LookError::InvalidName));
            return;
        }
        if let Some(problem) = self
            .looks
            .snapshot
            .live()
            .and_then(|snapshot| snapshot.room_problem())
        {
            self.alert(Alert::Look(problem));
            return;
        }
        let Some(cover) = self.import_cover() else {
            return;
        };
        // The file has the name and cover it was converted with.
        let Ok(grf) = look_media::relabel(&grf, &draft.id, &name, &cover) else {
            self.alert(Alert::Look(LookError::InvalidName));
            return;
        };
        self.looks.import.draft.update(|d| {
            if let Some(d) = d {
                d.sending = true;
            }
        });
        // The phone keeps a copy, so the Look stays without the camera.
        let kept = grkit_core::share::SharedLook {
            grf: grf.clone(),
            cover: cover.clone(),
        };
        // The answer settles this draft only: the person may have opened
        // another file meanwhile.
        let sent_run = draft.run;
        let this_draft = move |app: AppState| {
            app.looks
                .import
                .draft
                .with(|d| d.as_ref().is_some_and(|d| d.run == sent_run))
        };
        self.change(
            LookKey::Look(draft.id.clone()),
            LookAction::Send,
            LookChange::Content {
                id: draft.id.clone(),
                grf,
                cover: Some(cover),
            },
            move |app, ok| {
                if ok {
                    app.keep_sent_import(kept, name);
                    if this_draft(app) {
                        app.discard_import();
                        app.pop_to(Tab::Looks, 0);
                    }
                } else if this_draft(app) {
                    // A refused send lets the user try again.
                    app.looks.import.draft.update(|d| {
                        if let Some(d) = d {
                            d.sending = false;
                        }
                    });
                }
            },
        );
    }

    /// Keep the converted Look on the phone (Import LUT without a camera,
    /// or Save to Phone on the import page).
    pub fn save_import(self) {
        let Some(draft) = self.looks.import.draft.get() else {
            return;
        };
        let Some(grf) = self.looks.import.grf.with(|g| g.borrow().clone()) else {
            return;
        };
        let name = draft.name.trim().to_owned();
        if !valid_name(&name) {
            self.alert(Alert::Look(LookError::InvalidName));
            return;
        }
        let Some(cover) = self.import_cover() else {
            return;
        };
        let Ok(grf) = look_media::relabel(&grf, &draft.id, &name, &cover) else {
            self.alert(Alert::Look(LookError::InvalidName));
            return;
        };
        self.save_import_to_phone(grkit_core::share::SharedLook { grf, cover }, name);
    }

    pub fn discard_import(self) {
        self.hide_import_hud();
        self.looks.import.draft.set(None);
        self.looks.import.grf.with(|g| *g.borrow_mut() = None);
        self.looks.import.source.with(|s| *s.borrow_mut() = None);
    }
}

/// Demo screens (`dev::screens`).
#[cfg(demo)]
impl AppState {
    /// The import form while Import runs at `progress`, in its modal.
    pub(crate) fn seed_import_running(self, progress: f32) {
        self.seed_import_draft(None, Some(progress));
        self.show_import_hud("Kodak Gold 200".to_owned(), progress);
    }

    /// The import form after Import failed: the file is no LUT.
    pub(crate) fn seed_import_failed(self) {
        self.seed_import_draft(None, None);
        self.fail_draft(LookError::ImportFailed(String::new()));
    }

    /// The converted import with the grade `grade` from the LUT input
    /// `input`.
    pub(crate) fn seed_import_fit(self, input: Encoding, grade: Grade) {
        self.looks.import.draft.update(|draft| {
            if let Some(draft) = draft {
                draft.converted = Some((Some(input), grade));
            }
        });
    }

    /// The import form of "Kodak Gold 200.cube": converted into `grf`
    /// when it is given, else importing at `progress`, else not imported.
    pub(crate) fn seed_import_draft(self, grf: Option<Vec<u8>>, progress: Option<f32>) {
        let converted = grf
            .is_some()
            .then_some((Some(Encoding::Standard), Grade::B));
        self.looks.import.grf.with(|g| *g.borrow_mut() = grf);
        // An identity cube, so that Import runs on the demo camera too.
        let cube = "LUT_3D_SIZE 2\n0 0 0\n1 0 0\n0 1 0\n1 1 0\n0 0 1\n1 0 1\n0 1 1\n1 1 1\n";
        self.looks
            .import
            .source
            .with(|s| *s.borrow_mut() = Some(cube.as_bytes().to_vec()));
        self.looks.import.draft.set(Some(ImportDraft {
            file_name: "Kodak Gold 200.cube".into(),
            id: "lut-kodak-gold-200".into(),
            name: "Kodak Gold 200".into(),
            input: None,
            cover: None,
            progress,
            run: 1,
            converted,
            sending: false,
            error: None,
        }));
    }
}
