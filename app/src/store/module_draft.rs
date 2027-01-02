//! The modules to add and remove with the next update: the person's draft,
//! kept for each saved camera, which the update installs
//! (`update::begin_update`).

use std::collections::BTreeSet;

use nsh_core::prelude::*;

use super::{AppState, ReleaseState};
use crate::domain::modules::{ModuleDraft, package_can_install, split_modules};
use crate::domain::version_at_least;
use crate::strings::localized;

/// An official module that the camera can add.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InstallableModule {
    pub id: String,
    pub title: String,
    /// What it does, or empty.
    pub description: String,
    /// The first GRKit version with it, when the release names one.
    since: Option<String>,
}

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

    /// The changes of the person, and the modules that the version on offer
    /// needs to keep the settings of this camera.
    pub fn module_draft(self) -> ModuleDraft {
        self.modules
            .draft
            .draft
            .get()
            .with_split(self.split_modules())
    }

    /// The new modules that take a setting over from a module of the camera
    /// (`domain::modules::split_modules`).
    fn split_modules(self) -> BTreeSet<String> {
        if !matches!(self.release_state(), ReleaseState::Available(_)) {
            return BTreeSet::new();
        }
        let mut split = self.with_module_state(split_modules).unwrap_or_default();
        if !split.is_empty() {
            let new = self.new_modules();
            split.retain(|id| new.iter().any(|module| module.id == *id));
        }
        split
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
        let split = self.split_modules().contains(id);
        self.change_module_draft(|draft| {
            if split {
                draft.toggle_split(id);
            } else {
                draft.toggle_add(id);
            }
        });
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
        let draft = self.module_draft();
        if draft.is_empty() {
            Vec::new()
        } else {
            draft.after(&self.package_module_ids())
        }
    }

    /// The changes would leave nothing that the camera can show.
    pub fn module_draft_blocked(self) -> bool {
        let draft = self.module_draft();
        !draft.is_empty() && !package_can_install(&draft.after(&self.package_module_ids()))
    }

    /// The official modules that this camera can use and does not have. Empty
    /// until the camera's modules are read.
    pub fn installable_modules(self) -> Vec<InstallableModule> {
        let Some((installed, monochrome)) = self.with_module_state(|state| {
            let ids: Vec<String> = state.modules.iter().map(|m| m.id.clone()).collect();
            (ids, state.monochrome)
        }) else {
            return Vec::new();
        };
        self.release_modules()
            .into_iter()
            .filter(|(id, info)| !installed.contains(id) && !(monochrome && info.color_only))
            .map(|(id, info)| InstallableModule {
                title: self.module_title(&id),
                description: localized(&info.descriptions).unwrap_or_default(),
                since: info.since,
                id,
            })
            .collect()
    }

    /// The modules of [`Self::installable_modules`] that came after the
    /// installed GRKit. A module that the person left out of an earlier
    /// version is not new.
    pub fn new_modules(self) -> Vec<InstallableModule> {
        let installed = self
            .package
            .with(|package| package.as_ref().map(|p| p.installed.clone()))
            .filter(|installed| !installed.is_empty());
        let Some(installed) = installed else {
            return Vec::new();
        };
        let mut modules = self.installable_modules();
        modules.retain(|module| {
            module
                .since
                .as_deref()
                .is_some_and(|since| !version_at_least(&installed, since))
        });
        modules
    }

    /// The changes of the draft: the ID, the name, and whether it is added.
    pub fn module_changes(self) -> Vec<(String, String, bool)> {
        let draft = self.module_draft();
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
