//! The modules to add and remove with the next update: the person's draft,
//! kept for each saved camera, which the update installs
//! (`update::begin_update`).

use nsh_core::prelude::*;

use super::AppState;
use crate::domain::modules::{ModuleDraft, package_can_install};

/// The draft of the shown camera, kept in the module state.
#[derive(Clone, Copy)]
pub(super) struct DraftState {
    draft: Signal<ModuleDraft>,
}

impl DraftState {
    pub(super) fn new() -> Self {
        Self {
            draft: signal(ModuleDraft::default()),
        }
    }
}

impl AppState {
    /// Show the draft that the phone keeps for `camera`, which the module
    /// state was taken for.
    pub(super) fn load_module_draft(self, camera: &str) {
        let draft = self.records().module_draft(camera);
        self.modules.draft.draft.set(draft);
    }

    pub fn module_draft(self) -> ModuleDraft {
        self.modules.draft.draft.get()
    }

    fn change_module_draft(self, change: impl FnOnce(&mut ModuleDraft)) {
        let mut draft = self.modules.draft.draft.get();
        change(&mut draft);
        if let Some(camera) = self.adopted_camera() {
            self.records().save_module_draft(&camera, &draft);
        }
        self.modules.draft.draft.set(draft);
    }

    pub fn toggle_module_add(self, id: &str) {
        self.change_module_draft(|draft| draft.toggle_add(id));
    }

    pub fn toggle_module_remove(self, id: &str) {
        self.change_module_draft(|draft| draft.toggle_remove(id));
    }

    pub(super) fn clear_module_draft(self) {
        self.change_module_draft(|draft| *draft = ModuleDraft::default());
    }

    /// Modules can be added and removed: the camera is connected and no
    /// update waits or runs.
    pub fn modules_manageable(self) -> bool {
        self.camera_online() && self.camera_journal().is_none() && !self.update_running()
    }

    fn package_module_ids(self) -> Vec<String> {
        self.with_module_state(|state| {
            state
                .modules
                .iter()
                .filter(|module| !module.custom)
                .map(|module| module.id.clone())
                .collect()
        })
        .unwrap_or_default()
    }

    /// The package modules that the next update installs, when the person
    /// changed them.
    pub(super) fn drafted_modules(self) -> Vec<String> {
        let draft = self.modules.draft.draft.get();
        if draft.is_empty() {
            Vec::new()
        } else {
            draft.after(&self.package_module_ids())
        }
    }

    /// The changes would leave nothing that the camera can show.
    pub fn module_draft_blocked(self) -> bool {
        let draft = self.modules.draft.draft.get();
        !draft.is_empty() && !package_can_install(&draft.after(&self.package_module_ids()))
    }

    /// The official modules that this camera can use and does not have, with
    /// their names.
    pub fn installable_modules(self) -> Vec<(String, String)> {
        let (installed, monochrome): (Vec<String>, bool) = self
            .with_module_state(|state| {
                (
                    state.modules.iter().map(|m| m.id.clone()).collect(),
                    state.monochrome,
                )
            })
            .unwrap_or_default();
        self.release_modules()
            .into_iter()
            .filter(|(id, info)| !installed.contains(id) && !(monochrome && info.color_only))
            .map(|(id, _)| {
                let title = self.module_title(&id);
                (id, title)
            })
            .collect()
    }

    /// The changes of the draft: the ID, the name, and whether it is added.
    pub fn module_changes(self) -> Vec<(String, String, bool)> {
        let draft = self.modules.draft.draft.get();
        draft
            .add
            .iter()
            .map(|id| (id.clone(), self.module_title(id), true))
            .chain(
                draft
                    .remove
                    .iter()
                    .map(|id| (id.clone(), self.module_title(id), false)),
            )
            .collect()
    }
}
