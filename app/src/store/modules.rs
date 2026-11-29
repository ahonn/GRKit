//! Module settings of the connected camera. Everything shown comes from the
//! camera's catalog, kept on the phone by camera and language.
//!
//! A value or an Enable shows once the camera confirms it. A drag shows its
//! new order at once, and the old order returns when the camera refuses it.

use std::{collections::BTreeMap, rc::Rc};

use nsh_core::prelude::*;

use super::resource::{CameraValue, ChangeSlot, ReadState, ReorderDraft};
use super::session::{SessionEvent, Surface};
use super::{Alert, AppState, MAX_DEPTH, Notice, Route, Tab};
use crate::camera_api::CameraApi;
use crate::domain::{
    ServiceError,
    images::pixel_icon_svg,
    modules::{
        CatalogAnswer, LayoutEdits, Managed, ModuleCatalog, ModuleChange as Change, ModuleDraft,
        ModuleLayout, ModulePatch, ModulePlace, ModuleRow, ModuleStatus, ModulesState, StateEdits,
        module_rows, package_can_install, settle,
    },
};
use crate::records::{CachedIcon, ModuleCache};
use crate::strings::app_language;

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
    pub(crate) editing: Signal<bool>,
    /// The order or layout that Edit made, sent on Done
    /// (`commit_module_order`), with the state from before Edit moved it.
    order: ReorderDraft<(ModulesState, Change)>,
    /// The modules to add and remove with the next update.
    draft: Signal<ModuleDraft>,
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
            draft: signal(ModuleDraft::default()),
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
    fn with_module_state<R>(self, read: impl FnOnce(&ModulesState) -> R) -> Option<R> {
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

    pub fn module_icon(self, id: &str) -> Option<String> {
        self.modules.icons.with(|icons| icons.get(id).cloned())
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

    fn module_owner(self) -> ModuleKey {
        let camera = self
            .remembered()
            .map_or_else(|| "camera".to_owned(), |c| c.peripheral_id.to_string());
        (camera, app_language().to_owned())
    }

    /// Drop data of another camera or language, and show what the cache holds
    /// for this one until the camera answers.
    fn adopt_module_cache(self) -> Option<ModuleCache> {
        let owner = self.module_owner();
        let cache = self.records().module_cache(&owner.0, &owner.1);
        if self.modules.owner.with(|o| o.as_ref() != Some(&owner)) {
            self.modules
                .draft
                .set(self.records().module_draft(&owner.0));
            self.modules.owner.set(Some(owner.clone()));
            self.modules
                .catalog
                .keep(owner.clone(), cache.as_ref().and_then(ModuleCache::catalog));
            self.modules
                .state
                .keep(owner, cache.as_ref().and_then(ModuleCache::state));
            self.modules.icons.set(BTreeMap::new());
            if let Some(cache) = &cache {
                self.load_cached_icons(cache);
            }
        }
        cache
    }

    fn load_cached_icons(self, cache: &ModuleCache) {
        let Some(catalog) = self.module_catalog() else {
            return;
        };
        let icons = catalog
            .modules
            .iter()
            .filter_map(|module| match cache.icon(&module.id)? {
                CachedIcon::Image(bytes) => Some((module.id.clone(), pixel_icon_svg(&bytes)?)),
                CachedIcon::Missing => None,
            })
            .collect();
        if self.modules.icons.with(|shown| *shown != icons) {
            self.modules.icons.set(icons);
        }
    }

    /// Open the Modules page over the camera tab.
    pub fn open_modules_page(self) {
        self.set_tab(Tab::Camera);
        if !self.modules_page_open() {
            self.push(Route::Modules);
        }
        self.shown(Surface::Modules);
    }

    /// Where the Modules page is on the camera tab's stack, when it is open.
    fn modules_page_depth(self) -> Option<usize> {
        (0..MAX_DEPTH).find(|depth| self.route_at(Tab::Camera, *depth) == Some(Route::Modules))
    }

    pub(super) fn modules_page_open(self) -> bool {
        self.modules_page_depth().is_some()
    }

    /// Close the Modules page and the pages above it.
    pub(super) fn close_modules_page(self) {
        if let Some(depth) = self.modules_page_depth() {
            self.pop_to(Tab::Camera, depth);
        }
    }

    /// Close the pages above the Modules page.
    pub(super) fn close_module_subpages(self) {
        if let Some(depth) = self.modules_page_depth() {
            self.pop_to(Tab::Camera, depth + 1);
        }
    }

    /// The session's part in the modules: the tabs follow what runs from
    /// the first screen on, and the Modules page shows the rest. A loss
    /// keeps the catalog and the state, for the page without a camera.
    pub(super) fn modules_on(self, event: SessionEvent) {
        match event {
            SessionEvent::Started => {
                self.reset_module_read();
                self.refresh_modules_shown();
            }
            SessionEvent::Ended => self.reset_module_read(),
            // A module changed in MENU or ADJ.
            SessionEvent::Changed(_) => {
                if !self.module_busy() {
                    self.refresh_modules_shown();
                }
            }
            SessionEvent::Shown(Surface::Modules) => {
                if self.camera_online() {
                    self.refresh_modules();
                } else {
                    self.adopt_module_cache();
                }
            }
            SessionEvent::Pulled(Surface::Modules | Surface::Camera) => self.refresh_modules(),
            _ => {}
        }
    }

    /// Read what the camera tab or the Modules page shows: the whole catalog
    /// with the page, else what runs (`refresh_module_state`).
    fn refresh_modules_shown(self) {
        if self.modules_page_open() {
            self.refresh_modules();
        } else {
            self.refresh_module_state();
        }
    }

    pub fn refresh_modules(self) {
        if !self.camera_online() || self.modules.read.loading() {
            return;
        }
        let cache = self.adopt_module_cache();
        let language = app_language();
        let api = self.api();
        let read = {
            let cache = cache.clone();
            async move { read_modules(&api, language, cache).await }
        };
        self.read_in_session(
            self.modules.read,
            self.modules.slot,
            read,
            move |result, fresh| match result {
                Ok(ModulesRead::Blocked(block)) => {
                    self.modules.block.set(Some(block));
                    self.modules.writable.set(false);
                    self.modules.error.set(None);
                }
                Ok(ModulesRead::Ready {
                    catalog,
                    state,
                    boot_id,
                    write,
                }) => {
                    self.modules.block.set(None);
                    self.modules.error.set(None);
                    self.modules.boot_id.set(Some(boot_id));
                    self.modules.writable.set(write);
                    self.modules.catalog.set(self.module_owner(), catalog);
                    // A change made during the read has the newer state.
                    if fresh {
                        if let Some(cache) = &cache {
                            cache.save_state(&state);
                        }
                        self.set_module_state(state);
                    }
                    if let Some(cache) = &cache {
                        self.load_cached_icons(cache);
                    }
                    let session = self.session();
                    self.run(async move {
                        self.fetch_module_icons(cache.as_ref(), session).await;
                    });
                }
                Err(error) => {
                    log::warn!("Could not read modules: {error:?}");
                    self.modules.error.set(Some(error));
                }
            },
        );
    }

    /// Fetch the icons the cache does not hold, one at a time. A module the
    /// camera had no icon for is asked again: a camera can answer so while
    /// its runtime still starts. Without a cache, each icon is fetched.
    async fn fetch_module_icons(
        self,
        cache: Option<&ModuleCache>,
        session: super::session::Session,
    ) {
        let Some(catalog) = self.module_catalog() else {
            return;
        };
        let api = self.api();
        for module in &catalog.modules {
            if cache
                .is_some_and(|cache| matches!(cache.icon(&module.id), Some(CachedIcon::Image(_))))
            {
                continue;
            }
            let icon = match api.module_icon(&module.id).await {
                Ok(icon) => icon,
                Err(error) if error.is_transport() => return,
                // Not recorded: a later read tries again.
                Err(_) => continue,
            };
            if !self.in_session(session) {
                return;
            }
            let uri = icon.as_deref().and_then(pixel_icon_svg);
            if let Some(cache) = cache {
                cache.save_icon(
                    &module.id,
                    uri.is_some().then_some(icon.as_deref()).flatten(),
                );
            }
            if let Some(uri) = uri {
                self.modules.icons.update(|icons| {
                    icons.insert(module.id.clone(), uri);
                });
            }
        }
    }

    /// A session started or ended: a read or change that it cut off never
    /// reports back. The catalog and the state stay, for the page without a
    /// camera.
    fn reset_module_read(self) {
        self.modules.read.reset();
        self.modules.error.set(None);
        self.modules.slot.reset();
        self.modules.block.set(None);
        self.modules.writable.set(false);
        self.modules.boot_id.set(None);
        self.modules.editing.set(false);
        self.modules.order.discard();
        // A change the session's end cut off: the next read says what the
        // camera kept.
        if let Some(before) = self.modules.rollback.with(Option::take) {
            self.keep_module_state(before);
        }
    }

    /// Send one change. `shown` is the state to display until the camera
    /// answers, for a change that shows at once.
    fn send_module_change(self, work: ModuleWork, change: Change, shown: Option<ModulesState>) {
        self.run(async move {
            self.module_change(work, change, shown).await;
        });
    }

    /// [`Self::send_module_change`], awaited: whether the change went to
    /// the camera.
    async fn module_change(
        self,
        work: ModuleWork,
        change: Change,
        shown: Option<ModulesState>,
    ) -> bool {
        if !self.modules_writable() {
            return false;
        }
        let Some(before) = self.module_state() else {
            return false;
        };
        if !self.modules.slot.claim(work.clone()) {
            return false;
        }
        self.modules.slot.mark();
        if let Some(shown) = shown {
            let saved = before.clone();
            self.modules.rollback.with(|slot| *slot = Some(saved));
            self.keep_module_state(shown);
        }
        let boot_id = self.modules.boot_id.get().unwrap_or_default();
        let api = self.api();
        let answer = self
            .within_session(async move { api.change_modules(&boot_id, change).await })
            .await;
        // The session's end freed the slot and put the state back.
        let Some(answer) = answer else {
            return true;
        };
        self.modules.slot.mark();
        let answer = answer.map(|answer| answer.after(&before));
        self.finish_module_change(work, before, answer);
        true
    }

    fn finish_module_change(
        self,
        work: ModuleWork,
        before: ModulesState,
        answer: Result<ModulesState, ServiceError>,
    ) {
        self.modules.rollback.with(|slot| *slot = None);
        let (state, error) = settle(before, answer);
        if error.is_none()
            && let Some((camera, language)) = self.modules.owner.get()
            && let Some(cache) = self.records().module_cache(&camera, &language)
        {
            cache.save_state(&state);
        }
        // One update: a switch shows the value asked for until the slot is
        // free, and must not show the old value between the two.
        batch(|| {
            self.modules.slot.release_if(&work);
            self.set_module_state(state);
        });
        // The GRKit settings come and go with the modules.
        self.refresh_camera_settings();
        if let Some(error) = error {
            if !error.is_transport() {
                self.refresh_modules();
            }
            self.change_failed(Alert::Module(error));
        } else {
            // A change of Enable can start or stop a feature with its tab.
            self.refresh_module_state();
        }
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
    pub(super) fn modules_boot_id(self) -> String {
        self.modules.boot_id.get().unwrap_or_default()
    }

    pub fn tab_available(self, tab: Tab) -> bool {
        match tab {
            Tab::Camera | Tab::Settings => true,
            // Without a camera, the tabs show what the phone keeps.
            Tab::Looks => self.looks_available(),
            Tab::Recipes => self.recipes_available(),
        }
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

    /// Keep a state. A feature that stopped closes its tab, and one that
    /// started is read.
    fn set_module_state(self, state: ModulesState) {
        let before = self.with_module_state(|s| s.features).flatten();
        let after = state.features;
        self.keep_module_state(state);
        if before == after {
            return;
        }
        let looks_were_on = before.is_none_or(|features| features.looks);
        let recipes_were_on = before.is_none_or(|features| features.recipes);
        if self.looks_available() {
            if !looks_were_on {
                self.refresh_looks();
            }
        } else if self.tab() == Tab::Looks {
            self.leave_stopped_tab(Tab::Looks);
        }
        if self.recipes_available() {
            if !recipes_were_on {
                self.refresh_recipes();
            }
        } else if self.tab() == Tab::Recipes {
            self.leave_stopped_tab(Tab::Recipes);
        }
    }

    fn leave_stopped_tab(self, tab: Tab) {
        self.pop_to(tab, 0);
        self.set_tab(Tab::Camera);
        self.notify(Notice::FeatureOff(tab));
    }

    /// Read what runs on the camera, without its catalog: the tabs follow it
    /// from the first screen on.
    pub(super) fn refresh_module_state(self) {
        if !self.camera_online() || self.modules.read.loading() {
            return;
        }
        let cache = self.adopt_module_cache();
        // Not a read of the page: it does not hold `loading`.
        let stamp = self.modules.slot.stamp();
        let api = self.api();
        let read = async move {
            let access = api.module_access().await?;
            if !access.read {
                return Ok(None);
            }
            let state = api.module_state().await?;
            Ok::<_, ServiceError>(Some((access, state)))
        };
        self.run_in_session(read, move |result| {
            let (access, state) = match result {
                Ok(Some(read)) => read,
                Ok(None) => return,
                // A failed read says so on the home row instead of reading
                // on there.
                Err(error) => {
                    self.modules.error.set(Some(error));
                    return;
                }
            };
            self.modules.error.set(None);
            self.modules.boot_id.set(Some(access.boot_id));
            self.modules.writable.set(access.write);
            // A change made during the read has the newer state.
            if !self.modules.slot.overtook(stamp) {
                if let Some(cache) = &cache {
                    cache.save_state(&state);
                }
                self.set_module_state(state);
            }
            // The home row and the way to turn a feature on name the
            // modules, so a camera without a cached catalog reads it.
            if self.module_catalog().is_none() {
                self.refresh_modules();
            }
        });
    }

    /// The Film Look module, while its Enable is off.
    pub fn film_look_off(self) -> Option<String> {
        self.module_rows()?
            .into_iter()
            .find(|row| row.managed() == Some(Managed::Looks) && !row.state.enabled)
            .map(|row| row.id().to_owned())
    }

    pub fn module_draft(self) -> ModuleDraft {
        self.modules.draft.get()
    }

    fn change_module_draft(self, change: impl FnOnce(&mut ModuleDraft)) {
        let mut draft = self.modules.draft.get();
        change(&mut draft);
        if let Some((camera, _)) = self.modules.owner.get() {
            self.records().save_module_draft(&camera, &draft);
        }
        self.modules.draft.set(draft);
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
        let draft = self.modules.draft.get();
        if draft.is_empty() {
            Vec::new()
        } else {
            draft.after(&self.package_module_ids())
        }
    }

    /// The changes would leave nothing that the camera can show.
    pub fn module_draft_blocked(self) -> bool {
        let draft = self.modules.draft.get();
        !draft.is_empty() && !package_can_install(&draft.after(&self.package_module_ids()))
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
        self.release_modules()
            .into_iter()
            .find(|(module, _)| module == id)
            .and_then(|(_, info)| {
                info.titles
                    .get(app_language())
                    .or_else(|| info.titles.get("en"))
                    .cloned()
            })
            .unwrap_or_else(|| id.to_owned())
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
        let draft = self.modules.draft.get();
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

    pub fn set_module_enabled(self, id: &str, enabled: bool) {
        self.send_module_change(
            ModuleWork::Part(id.to_owned(), ModulePart::Enabled),
            Change::Patch(id.to_owned(), ModulePatch::enabled(enabled)),
            None,
        );
    }

    pub fn set_module_value(self, id: &str, key: &str, value: i64) {
        self.send_module_change(
            ModuleWork::Part(id.to_owned(), ModulePart::Setting(key.to_owned())),
            Change::Patch(id.to_owned(), ModulePatch::value(key, value)),
            None,
        );
    }

    /// Show or hide one value in ADJ. The last shown value stays.
    pub fn toggle_module_option(self, id: &str, value: i64) {
        let Some(row) = self.module_row(id) else {
            return;
        };
        let Some(options) = row.choices() else { return };
        let Some(next) = options.choices.toggled(value) else {
            return;
        };
        self.save_module_options(id, next, options.ordered, ModulePart::Option(value), false);
    }

    /// Move a shown value, both places counted among the shown values.
    pub fn move_module_option(self, id: &str, from: usize, to: usize) {
        let Some(options) = self.module_row(id).and_then(|row| row.choices()) else {
            return;
        };
        if from == to || !options.ordered {
            return;
        }
        self.save_module_options(
            id,
            options.choices.moved(from, to),
            true,
            ModulePart::Options,
            true,
        );
    }

    fn save_module_options(
        self,
        id: &str,
        choices: crate::domain::modules::OptionChoices,
        ordered: bool,
        part: ModulePart,
        show_at_once: bool,
    ) {
        let Some(state) = self.module_state() else {
            return;
        };
        let order = ordered.then(|| choices.order());
        let shown = show_at_once.then(|| state.with_choices(id, &choices, ordered));
        self.send_module_change(
            ModuleWork::Part(id.to_owned(), part),
            Change::Patch(
                id.to_owned(),
                ModulePatch::options(choices.hidden.clone(), order),
            ),
            shown,
        );
    }

    /// Move an orderable module, both places counted among the orderable
    /// modules.
    pub fn move_module(self, from: usize, to: usize) {
        let Some(state) = self.module_state() else {
            return;
        };
        if from == to {
            return;
        }
        let ids = state.moved_ids(from, to);
        let shown = state.with_order(&ids);
        self.hold_order(state, shown, Change::Order(ids));
    }

    /// Show the order that Edit made at once, and keep it for Done: one
    /// request for all the moves of a visit to Edit.
    fn hold_order(self, state: ModulesState, shown: ModulesState, change: Change) {
        let before = self.modules.order.get().map_or(state, |(before, _)| before);
        self.modules.order.set((before, change));
        self.keep_module_state(shown);
    }

    /// Done in Edit: send the order or layout that Edit made, after a change
    /// under way. Whether a change went to the camera.
    pub(super) async fn commit_module_order(self) -> bool {
        self.modules
            .order
            .commit(self.modules.slot, move |(before, change)| async move {
                let Some(shown) = self.module_state() else {
                    return false;
                };
                // The change goes from the state before Edit, so that a
                // refused one goes back to it; the list keeps showing the
                // new order.
                self.keep_module_state(before);
                self.module_change(ModuleWork::Order, change, Some(shown))
                    .await
            })
            .await
    }

    /// Done sent the order or layout, and the camera has not answered yet.
    pub(super) fn module_order_saving(self) -> bool {
        self.modules.order.saving()
    }

    /// The layout of ADJ, from a GRKit that takes a whole layout.
    pub fn module_layout(self) -> Option<ModuleLayout> {
        self.with_module_state(ModulesState::layout).flatten()
    }

    pub fn toolbar_max(self) -> usize {
        self.with_module_state(|s| s.toolbar_max)
            .flatten()
            .unwrap_or(0)
    }

    /// Move a module within its place of ADJ.
    pub fn move_in_place(self, place: ModulePlace, from: usize, to: usize) {
        if let Some(layout) = self.module_layout().filter(|_| from != to) {
            self.save_layout(layout.moved(place, from, to));
        }
    }

    /// Move a module to the end of another place of ADJ.
    pub fn move_to_place(self, id: &str, place: ModulePlace) {
        if let Some(layout) = self.module_layout() {
            self.save_layout(layout.placed(id, place));
        }
    }

    fn save_layout(self, layout: ModuleLayout) {
        let Some(state) = self.module_state() else {
            return;
        };
        let shown = state.with_layout(&layout);
        self.hold_order(state, shown, Change::Layout(layout));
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

enum ModulesRead {
    Blocked(ModulesBlock),
    Ready {
        catalog: ModuleCatalog,
        state: ModulesState,
        boot_id: String,
        write: bool,
    },
}

/// Read what the camera can do, its catalog (through the cache), and its
/// state.
async fn read_modules(
    api: &Rc<dyn CameraApi>,
    language: &'static str,
    cache: Option<ModuleCache>,
) -> Result<ModulesRead, ServiceError> {
    let access = api.module_access().await?;
    if !access.read {
        return Ok(ModulesRead::Blocked(ModulesBlock::Unsupported));
    }
    let cached = cache.as_ref().and_then(ModuleCache::catalog);
    let catalog = match api.module_catalog(language, cached).await {
        Ok(CatalogAnswer::Fresh(catalog, bytes)) => {
            if let Some(cache) = &cache {
                cache.save_catalog(&bytes);
            }
            catalog
        }
        Ok(CatalogAnswer::Cached(catalog)) => catalog,
        Ok(CatalogAnswer::TooNew) => return Ok(ModulesRead::Blocked(ModulesBlock::AppTooOld)),
        // The capability said yes, but this GRKit has no such route.
        Err(error) if error.status() == Some(404) => {
            return Ok(ModulesRead::Blocked(ModulesBlock::Unsupported));
        }
        Err(error) => return Err(error),
    };
    let state = api.module_state().await?;
    Ok(ModulesRead::Ready {
        catalog,
        state,
        boot_id: access.boot_id,
        write: access.write,
    })
}
