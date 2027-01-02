//! Module settings of the connected camera. Everything shown comes from the
//! camera's catalog, kept on the phone by camera and language.
//!
//! A value or an Enable shows once the camera confirms it. A drag shows its
//! new order at once, and the old order returns when the camera refuses it.

mod cache;
mod edit;
mod lifecycle;
mod read;
mod write;

use std::{collections::BTreeMap, rc::Rc};

use nsh_core::prelude::*;

use super::resource::{CameraValue, ChangeSlot, ReadState, ReorderDraft};
use super::session::{Sent, SessionEvent, Surface};
use super::{Alert, AppState, MAX_DEPTH, Notice, Route, Tab};
use crate::camera_api::{CameraApi, ModuleAccess};
use crate::domain::{
    ServiceError,
    images::pixel_icon_svg,
    modules::{
        CatalogAnswer, LayoutEdits, Managed, ModuleCatalog, ModuleChange as Change, ModuleLayout,
        ModulePatch, ModulePlace, ModuleRow, ModuleStatus, ModulesState, StateEdits, has_setting,
        module_before, module_rows, settle,
    },
};
use crate::records::{CachedIcon, ModuleCache};
use crate::strings::{app_language, localized};

/// Why the tab shows a message in place of the modules.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ModulesBlock {
    /// This GRKit does not serve module settings.
    Unsupported,
    /// The camera's catalog is in a format newer than this app.
    AppTooOld,
}

/// The part of a module a change is saving, so only its control shows it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ModulePart {
    Enabled,
    Setting(String),
    /// One value being shown or hidden in ADJ.
    Option(i64),
    /// The order of the values.
    Options,
}

/// The change under way.
#[derive(Clone, Debug, PartialEq, Eq)]
enum ModuleWork {
    /// A part of one module, by ID.
    Part(String, ModulePart),
    /// The order or layout that Edit made.
    Order,
}

/// The saved camera and the language that module data is kept for.
type ModuleKey = (String, String);

/// Module settings state, kept in the app state (`Copy` handles).
#[derive(Clone, Copy)]
pub struct ModulesStore {
    /// The catalog and the state, kept with the saved camera and language
    /// they are from: the page without a camera shows them.
    catalog: CameraValue<ModuleKey, ModuleCatalog>,
    state: CameraValue<ModuleKey, ModulesState>,
    /// `data:` URIs of the icons by module ID.
    icons: Signal<BTreeMap<String, String>>,
    /// The saved camera and language that the shown data, the icons and the
    /// draft were taken for (`adopt_module_cache`).
    owner: Signal<Option<ModuleKey>>,
    /// The camera start of the last read, which changes must name.
    boot_id: Signal<Option<String>>,
    /// This session read the state, and the camera takes changes.
    writable: Signal<bool>,
    block: Signal<Option<ModulesBlock>>,
    read: ReadState,
    error: Signal<Option<ServiceError>>,
    slot: ChangeSlot<ModuleWork>,
    /// The state from before a change that shows at once, until it settles.
    rollback: Stored<Option<ModulesState>>,
    /// Edit is open on the list (`AppState::editing`); the end of a
    /// session closes it.
    pub(super) editing: Signal<bool>,
    /// The order or layout that Edit made, sent on Done
    /// (`commit_module_order`), with the state from before Edit moved it.
    order: ReorderDraft<(ModulesState, Change)>,
    /// The modules to add and remove with the next update
    /// (`module_draft`).
    pub(super) draft: super::module_draft::DraftState,
}

impl ModulesStore {
    pub fn new() -> Self {
        Self {
            catalog: CameraValue::new(),
            state: CameraValue::new(),
            icons: signal(BTreeMap::new()),
            owner: signal(None),
            boot_id: signal(None),
            writable: signal(false),
            block: signal(None),
            read: ReadState::new(),
            error: signal(None),
            slot: ChangeSlot::new(),
            rollback: stored(None),
            editing: signal(false),
            order: ReorderDraft::new(),
            draft: super::module_draft::DraftState::new(),
        }
    }
}

impl Default for ModulesStore {
    fn default() -> Self {
        Self::new()
    }
}

impl AppState {
    /// The catalog of the saved camera in the app language.
    fn module_catalog(self) -> Option<ModuleCatalog> {
        self.modules.catalog.kept(&self.module_owner())
    }

    /// The state of the saved camera, as read last.
    fn module_state(self) -> Option<ModulesState> {
        self.modules.state.kept(&self.module_owner())
    }

    /// [`Self::module_state`], read in place.
    pub(super) fn with_module_state<R>(self, read: impl FnOnce(&ModulesState) -> R) -> Option<R> {
        self.modules.state.kept_with(&self.module_owner(), read)
    }

    /// Keep `state` as the saved camera's.
    fn keep_module_state(self, state: ModulesState) {
        self.modules.state.set(self.module_owner(), state);
    }

    /// The modules in ADJ order, when the catalog and a state are known.
    pub fn module_rows(self) -> Option<Vec<ModuleRow>> {
        let catalog = self.module_catalog()?;
        let state = self.module_state()?;
        Some(module_rows(&catalog, &state))
    }

    pub fn module_row(self, id: &str) -> Option<ModuleRow> {
        self.module_rows()?.into_iter().find(|r| r.id() == id)
    }

    /// The icon of a module: from the camera, else from the release, else that
    /// of the module that held its settings before.
    pub fn module_icon(self, id: &str) -> Option<String> {
        self.modules
            .icons
            .with(|icons| icons.get(id).cloned())
            .or_else(|| pixel_icon_svg(&self.release_module(id)?.icon))
            .or_else(|| self.module_icon(module_before(id)?))
    }

    pub fn modules_block(self) -> Option<ModulesBlock> {
        self.modules.block.get()
    }

    pub fn modules_error(self) -> Option<ServiceError> {
        self.modules.error.get()
    }

    pub fn modules_loading(self) -> bool {
        self.modules.read.loading()
    }

    /// Controls work: the camera is connected, this session read its state,
    /// and no other change is running.
    pub fn modules_editable(self) -> bool {
        self.camera_online() && self.modules.writable.get() && !self.modules.slot.is_busy()
    }

    /// The camera can take changes now, whether or not one is running.
    pub fn modules_writable(self) -> bool {
        self.camera_online() && self.modules.writable.get()
    }

    /// A module change is under way.
    pub fn module_busy(self) -> bool {
        self.modules.slot.is_busy()
    }

    pub fn module_part_busy(self, id: &str, part: &ModulePart) -> bool {
        self.modules
            .slot
            .working(|work| matches!(work, ModuleWork::Part(i, p) if i == id && p == part))
    }

    /// Film Look runs, so the Looks tab shows. Before the first read, or on
    /// a camera that does not report it, the tab shows.
    pub fn looks_available(self) -> bool {
        self.with_module_state(|s| s.features)
            .flatten()
            .is_none_or(|features| features.looks)
    }

    pub fn recipes_available(self) -> bool {
        self.with_module_state(|s| s.features)
            .flatten()
            .is_none_or(|features| features.recipes)
    }

    /// The boot that the module reads came from, for a change to name.
    /// Before a read of the modules in this session, the camera's props name
    /// it: an empty one would be refused.
    pub(super) fn session_boot_id(
        self,
    ) -> impl Future<Output = Result<String, ServiceError>> + 'static {
        let known = self.modules.boot_id.get();
        let api = self.api();
        async move {
            match known {
                Some(boot_id) => Ok(boot_id),
                None => api.module_access().await.map(|access| access.boot_id),
            }
        }
    }

    pub fn tab_available(self, tab: Tab) -> bool {
        match tab {
            Tab::Camera | Tab::Settings => true,
            // Without a camera, the tabs show what the phone keeps.
            Tab::Looks => self.looks_available(),
            Tab::Recipes => self.recipes_available(),
        }
    }

    /// The camera has the setting `module`.`key`, as its modules name it.
    pub fn camera_has_setting(self, module: &str, key: &str) -> bool {
        self.with_module_state(|s| has_setting(s, module, key))
            .unwrap_or(false)
    }

    /// The GRKit switch or the mode dial stops every module.
    pub fn grkit_paused(self) -> bool {
        self.with_module_state(|s| !s.grkit_enabled)
            .unwrap_or(false)
    }

    pub fn safe_mode(self) -> bool {
        self.with_module_state(|s| s.modules.iter().any(|m| m.status == ModuleStatus::Safe))
            .unwrap_or(false)
    }

    /// The Film Look module, while its Enable is off.
    pub fn film_look_off(self) -> Option<String> {
        self.module_rows()?
            .into_iter()
            .find(|row| row.managed() == Some(Managed::Looks) && !row.state.enabled)
            .map(|row| row.id().to_owned())
    }

    /// The name of a module: from the camera, else from the release.
    pub(crate) fn module_title(self, id: &str) -> String {
        if let Some(title) = self
            .modules
            .catalog
            .kept_with(&self.module_owner(), |catalog| {
                catalog
                    .modules
                    .iter()
                    .find(|module| module.id == id)
                    .map(|module| module.title.clone())
            })
            .flatten()
            && !title.is_empty()
        {
            return title;
        }
        self.release_module(id)
            .and_then(|info| localized(&info.titles))
            .unwrap_or_else(|| id.to_owned())
    }
}

/// Demo screens (`dev::screens`).
#[cfg(demo)]
impl AppState {
    /// The modules as the phone last read them.
    pub(crate) fn seed_modules(self, catalog: ModuleCatalog, state: ModulesState) {
        self.modules.catalog.set(self.module_owner(), catalog);
        self.keep_module_state(state);
    }

    /// A read of the modules that has not answered yet.
    pub(crate) fn seed_modules_loading(self) {
        self.modules.catalog.keep(self.module_owner(), None);
        self.modules.state.keep(self.module_owner(), None);
        let _ = self.modules.read.begin(self.modules.slot);
    }

    pub(crate) fn seed_modules_failed(self) {
        self.modules.catalog.keep(self.module_owner(), None);
        self.modules.state.keep(self.module_owner(), None);
        self.modules.read.reset();
        self.modules.error.set(Some(ServiceError::Transport(
            crate::domain::TransportError::TimedOut,
        )));
    }

    /// A module change being saved.
    pub(crate) fn seed_module_saving(self, id: &str, part: ModulePart) {
        self.modules
            .slot
            .claim(ModuleWork::Part(id.to_owned(), part));
    }
}
