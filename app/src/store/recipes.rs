//! Recipes of the connected camera: the list, changes, apply with undo, and
//! the presets of the release index. Each change answers with the list as
//! the camera has it after the change.

use nsh_core::prelude::*;

use grkit_core::recipes::Family;

use super::resource::{CameraValue, ChangeSlot, ReadState, ReorderDraft};
use super::session::{Sent, SessionEvent, Surface};
use super::{Alert, AppState, Notice, Route, Tab};
use crate::camera_api::Fetched;
use crate::domain::PeripheralId;
use crate::domain::recipes::{
    PresetItem, RecipeChange, RecipeError, RecipeItem, RecipesSnapshot, family_of,
};
use crate::records::snapshot::Kind;
use crate::strings::tr;

/// What a change to the recipes does, so that only its own control shows it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RecipeAction {
    Apply,
    Toggle,
    Rename,
    Delete,
    Undo,
    Add,
    Order,
}

/// What a change to the recipes is about.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RecipeKey {
    /// One recipe of the camera, by ID.
    Recipe(u32),
    /// The order of the recipes in the menu.
    Order,
    /// The Undo of the last apply.
    Undo,
    /// A preset of the site, by ID.
    Preset(String),
    /// The share that the person opened.
    Share,
    /// An item of the phone (`domain::library`), by ID.
    PhoneItem(String),
    /// The recipe of New Recipe.
    New,
}

/// The change under way: what it is about, and how.
pub(super) type RecipeWork = (RecipeKey, RecipeAction);

/// How long an Undo runs before a notice says so.
const UNDO_NOTICE_DELAY: std::time::Duration = std::time::Duration::from_millis(300);

/// Recipes state, kept in the app state (`Copy` handles).
#[derive(Clone, Copy)]
pub struct RecipesStore {
    /// The camera's recipes, kept with the camera's peripheral ID.
    snapshot: CameraValue<Option<PeripheralId>, RecipesSnapshot>,
    read: ReadState,
    error: Signal<Option<RecipeError>>,
    slot: ChangeSlot<RecipeWork>,
    /// The order of the recipes in the menu that Edit made, sent on Done
    /// (`commit_recipe_order`).
    order: ReorderDraft<Vec<u32>>,
    /// Edit is open on the list (`AppState::editing`); the end of a
    /// session closes it.
    pub(super) editing: Signal<bool>,
    /// The recipe that the camera's settings last matched in this session,
    /// or that the phone last applied: the settings changed since when no
    /// recipe matches now (`changed_recipe`). The camera keeps no such
    /// record.
    last_current: Signal<Option<u32>>,
    /// The Fn defaults of the camera's Looks by content hash, read from
    /// their files when a recipe shows its Fn values; `None` while read or
    /// when the file cannot be read.
    pub(super) fn_defaults: Signal<std::collections::HashMap<String, Option<[i8; 9]>>>,
}

impl RecipesStore {
    pub fn new() -> Self {
        Self {
            snapshot: CameraValue::new(),
            read: ReadState::new(),
            error: signal(None),
            slot: ChangeSlot::new(),
            order: ReorderDraft::new(),
            editing: signal(false),
            last_current: signal(None),
            fn_defaults: signal(std::collections::HashMap::new()),
        }
    }
}

impl Default for RecipesStore {
    fn default() -> Self {
        Self::new()
    }
}

impl AppState {
    /// The camera's recipes read in this session, in the order that Edit
    /// made while it is not sent yet.
    pub fn recipes_snapshot(self) -> Option<RecipesSnapshot> {
        let order = self.recipes.order.get();
        self.recipes.snapshot.live().map(|mut snapshot| {
            if let Some(ids) = order {
                sort_recipes(&mut snapshot, &ids);
            }
            snapshot
        })
    }

    /// The recipes of the saved camera as the phone last read them, while
    /// no camera is connected.
    pub fn offline_recipes(self) -> Option<RecipesSnapshot> {
        if self.camera_online() {
            return None;
        }
        let camera = self.remembered()?;
        self.recipes.snapshot.kept(&Some(camera.peripheral_id))
    }

    /// The recipes of the saved camera `camera` as the phone saved them, at
    /// start (`AppState::load_phone`).
    pub(super) fn restore_offline_recipes(self, camera: PeripheralId, snapshot: RecipesSnapshot) {
        self.recipes.snapshot.restore(Some(camera), snapshot);
    }

    /// The recipe that the camera's settings matched until they changed in
    /// this session, while no recipe matches them. A change on the camera,
    /// such as a module value, makes it.
    pub fn changed_recipe(self) -> Option<RecipeItem> {
        let snapshot = self.recipes_snapshot()?;
        if snapshot.recipes.iter().any(|r| r.current) {
            return None;
        }
        let id = self.recipes.last_current.get()?;
        snapshot.recipes.into_iter().find(|r| r.id == id)
    }

    /// Keep the camera's list, and the recipe it shows as current.
    fn take_recipes(self, snapshot: RecipesSnapshot) {
        if let Some(current) = snapshot.recipes.iter().find(|r| r.current) {
            self.recipes.last_current.set(Some(current.id));
        }
        self.recipes.snapshot.set(self.session_camera(), snapshot);
    }

    pub fn recipes_error(self) -> Option<RecipeError> {
        self.recipes.error.get()
    }

    pub fn recipe(self, id: u32) -> Option<RecipeItem> {
        self.recipes
            .snapshot
            .live()
            .and_then(|s| s.get(id).cloned())
    }

    /// What the change under way is about.
    pub fn recipe_busy(self) -> Option<RecipeKey> {
        self.recipes.slot.busy().map(|(key, _)| key)
    }

    /// `action` is under way on `key`.
    pub fn recipe_working(self, key: &RecipeKey, action: RecipeAction) -> bool {
        self.recipes.slot.working(|(k, a)| k == key && *a == action)
    }

    /// A change is under way on the recipe `id`.
    pub fn recipe_row_busy(self, id: u32) -> bool {
        self.recipes
            .slot
            .working(|(key, _)| *key == RecipeKey::Recipe(id))
    }

    /// The preset `id` is being added.
    pub fn preset_adding(self, id: &str) -> bool {
        self.recipe_working(&RecipeKey::Preset(id.to_owned()), RecipeAction::Add)
    }

    pub fn recipes_loading(self) -> bool {
        self.recipes.read.loading()
    }

    /// The list is being read, or an order or Undo is being saved.
    pub fn recipes_refreshing(self) -> bool {
        self.recipes.read.loading()
            || self.recipe_working(&RecipeKey::Order, RecipeAction::Order)
            || self.recipe_working(&RecipeKey::Undo, RecipeAction::Undo)
    }

    /// The session's part in the recipes: a connect reads them, a loss
    /// keeps them for the pages without a camera, and a change of the
    /// camera, a page that shows them, or a pull reads them again.
    pub(super) fn recipes_on(self, event: SessionEvent) {
        match event {
            SessionEvent::Started => {
                self.reset_recipes();
                // The camera tab shows the current recipe.
                self.refresh_recipes();
            }
            SessionEvent::Ended => self.reset_recipes(),
            // A recipe saved, applied, or moved on the camera. A read under
            // way reads again.
            SessionEvent::Changed(_) => {
                if !self.recipes.read.changed()
                    && self.recipes_snapshot().is_some()
                    && self.recipe_busy().is_none()
                {
                    self.refresh_recipes()
                }
            }
            SessionEvent::Shown(Surface::Recipes | Surface::Share)
            | SessionEvent::Pulled(Surface::Recipes | Surface::Camera) => self.refresh_recipes(),
            SessionEvent::Shown(Surface::Modules) if self.recipes_snapshot().is_none() => {
                self.refresh_recipes()
            }
            _ => {}
        }
    }

    /// A session started or ended: a read or change that it cut off never
    /// reports back, and an order that Edit made is not sent to the next
    /// connection.
    fn reset_recipes(self) {
        self.recipes.snapshot.end_session();
        self.recipes.read.reset();
        self.recipes.slot.reset();
        self.recipes.order.discard();
        self.recipes.editing.set(false);
        self.recipes.error.set(None);
        self.recipes.last_current.set(None);
    }

    /// Take the one change slot as `work`, unless a change holds it.
    pub(super) fn claim_recipe(self, work: &RecipeWork) -> bool {
        self.recipes.slot.claim(work.clone())
    }

    pub(super) fn release_recipe(self, work: &RecipeWork) {
        self.recipes.slot.release_if(work);
    }

    /// `work` still holds the slot: the session's end has not reset it.
    pub(super) fn holds_recipe(self, work: &RecipeWork) -> bool {
        self.recipes.slot.holds(work)
    }

    /// The recipe family of the connected camera.
    pub fn recipe_family(self) -> Option<Family> {
        self.status
            .get()
            .map(|s| family_of(s.camera.model, s.camera.monochrome))
    }

    /// The presets for the connected camera.
    pub fn recipe_presets(self) -> Vec<PresetItem> {
        let family = self.recipe_family().unwrap_or(Family::Gr3);
        PresetItem::for_family(&self.index_presets(), family)
    }

    /// The release index has presets, but none for the connected camera.
    pub fn no_presets_for_camera(self) -> bool {
        !self.index_presets().is_empty() && self.recipe_presets().is_empty()
    }

    /// The name of a recipe as the camera shows it. An unnamed recipe whose
    /// Film Look the camera lacks takes the name of that Look, from the
    /// catalog or the firmware Looks; the line under it says it is missing.
    /// An unnamed recipe without a Film Look is named Recipe, as on the camera.
    pub fn recipe_name(self, item: &RecipeItem) -> String {
        let look_name = |code: u16| {
            self.builtin_look_name(|id| grkit_core::recipes::effect_code(id) == code)
                .unwrap_or_else(|| tr("recipes.film_look", &[]))
        };
        item.display_name(native_type_name, look_name, &tr("recipes.unnamed", &[]))
    }

    pub fn refresh_recipes(self) {
        if !self.camera_online() {
            return;
        }
        if !self.recipes_available() {
            self.recipes.error.set(None);
            return;
        }
        let list = self.api().recipes();
        self.read_in_session(
            self.recipes.read,
            self.recipes.slot,
            list,
            move |result, fresh| {
                if !self
                    .recipes
                    .slot
                    .accept_read(fresh, || self.refresh_recipes())
                {
                    return;
                }
                match result {
                    Ok(Fetched {
                        value: snapshot,
                        body,
                    }) => {
                        self.take_recipes(snapshot);
                        self.recipes.error.set(None);
                        self.save_snapshot(Kind::Recipes, &body);
                    }
                    Err(error) => {
                        app_warn!("Could not read recipes: {error:?}");
                        self.recipes.error.set(Some(error));
                    }
                }
            },
        );
    }

    /// Send one change and take the list it answers with. Whether the
    /// camera made it: not while another change holds the slot, nor when the
    /// camera refused it or the session's end cut it off.
    async fn recipe_change(
        self,
        key: RecipeKey,
        action: RecipeAction,
        change: RecipeChange,
    ) -> bool {
        let work = (key, action);
        self.claim_recipe(&work) && self.send_recipe_change(work, change).await
    }

    /// Send a change that holds the slot, and give the slot back. The
    /// camera's answer is the list after the change, which one update takes
    /// as the slot comes free. A change whose slot the session's end reset
    /// does not run, and an answer from an earlier session is dropped. A
    /// refused change reads the list again and shows why. Whether the
    /// camera made the change.
    pub(super) async fn send_recipe_change(self, work: RecipeWork, change: RecipeChange) -> bool {
        let snapshot = self.recipes.snapshot.live();
        let Some(snapshot) = snapshot.filter(|_| self.holds_recipe(&work)) else {
            self.release_recipe(&work);
            return false;
        };
        let answer = self.api().change_recipe(&snapshot.boot_id, change);
        let made = work.clone();
        let sent = self
            .send_in_session(self.recipes.slot, work, answer, move |answer| {
                answer.map(|snapshot| {
                    // An Apply makes its recipe the one the settings come
                    // from, even when it left a setting out; an Undo goes
                    // back to settings of no known recipe.
                    match made {
                        (RecipeKey::Recipe(id), RecipeAction::Apply) => {
                            self.recipes.last_current.set(Some(id));
                        }
                        (_, RecipeAction::Undo) => self.recipes.last_current.set(None),
                        _ => {}
                    }
                    self.take_recipes(snapshot);
                })
            })
            .await;
        match sent {
            Sent::Answered(Ok(())) => true,
            Sent::Answered(Err(error)) => {
                if !error.is_transport() {
                    app_warn!("The camera refused a recipe change: {error:?}");
                }
                self.refresh_recipes();
                self.change_failed(Alert::Recipe(error));
                false
            }
            Sent::Cut => false,
        }
    }

    pub fn set_recipe_enabled(self, id: u32, enabled: bool) {
        self.run(async move {
            self.recipe_change(
                RecipeKey::Recipe(id),
                RecipeAction::Toggle,
                RecipeChange::Enabled(id, enabled),
            )
            .await;
        });
    }

    pub fn rename_recipe(self, id: u32, name: String) {
        let name = name.trim().to_owned();
        if !name.is_empty() && !crate::domain::valid_name(&name) {
            self.alert(Alert::Recipe(RecipeError::InvalidName));
            return;
        }
        let name = (!name.is_empty()).then_some(name);
        self.run(async move {
            let change = RecipeChange::Rename(id, name);
            if self
                .recipe_change(RecipeKey::Recipe(id), RecipeAction::Rename, change)
                .await
            {
                self.clear_name_draft();
            }
        });
    }

    pub fn delete_recipe(self, id: u32) {
        self.run(async move {
            let change = RecipeChange::Delete(id);
            if self
                .recipe_change(RecipeKey::Recipe(id), RecipeAction::Delete, change)
                .await
            {
                self.pop_to(Tab::Recipes, 0);
            }
        });
    }

    /// Move the recipe that is on at `from` to `to`, both counted among the
    /// ones that are on. The list shows the new order at once; the camera
    /// gets it on Done (`commit_recipe_order`).
    pub fn move_recipe(self, from: usize, to: usize) {
        let Some(snapshot) = self.recipes_snapshot() else {
            return;
        };
        if from == to {
            return;
        }
        self.recipes.order.set(snapshot.moved(from, to));
    }

    /// Done in Edit: send the order that Edit made, once, when it differs
    /// from the camera's, after a change under way. A refused order leaves
    /// the camera's. Whether an order went to the camera.
    pub(super) async fn commit_recipe_order(self) -> bool {
        self.recipes
            .order
            .commit(self.recipes.slot, move |ids| async move {
                let Some(snapshot) = self.recipes.snapshot.live() else {
                    return false;
                };
                let saved: Vec<u32> = snapshot.recipes.iter().map(|r| r.id).collect();
                let on: Vec<u32> = snapshot
                    .recipes
                    .iter()
                    .filter(|r| r.enabled)
                    .map(|r| r.id)
                    .collect();
                // The camera takes each recipe that is on, once: one turned
                // off in Edit leaves the order, and one turned on keeps its
                // place at the end.
                let ids = order_of_on(&ids, &on);
                if on == ids {
                    return false;
                }
                let session = self.session();
                // The list keeps the new order while the camera takes it.
                self.recipes
                    .snapshot
                    .update_live(|snapshot| sort_recipes(snapshot, &ids));
                let change = RecipeChange::Order(ids);
                let made = self
                    .recipe_change(RecipeKey::Order, RecipeAction::Order, change)
                    .await;
                // The camera kept its order, also when it cannot be read
                // now. A new session read the list of its own.
                if !made && self.in_session(session) {
                    self.recipes
                        .snapshot
                        .update_live(|snapshot| sort_recipes(snapshot, &saved));
                }
                true
            })
            .await
    }

    /// Done sent the order, and the camera has not answered yet.
    pub(super) fn recipe_order_saving(self) -> bool {
        self.recipes.order.saving()
    }

    pub fn apply_recipe(self, id: u32) {
        let Some(item) = self.recipe(id) else { return };
        let name = self.recipe_name(&item);
        self.run(async move {
            let change = RecipeChange::Apply(id);
            if !self
                .recipe_change(RecipeKey::Recipe(id), RecipeAction::Apply, change)
                .await
            {
                return;
            }
            let skipped: Vec<String> = self
                .recipes_snapshot()
                .map(|snapshot| snapshot.skipped)
                .unwrap_or_default()
                .iter()
                .map(|id| self.module_title(id))
                .collect();
            let complete = skipped.is_empty();
            self.notify(Notice::RecipeApplied { name, skipped });
            if complete {
                self.review_after_recipe();
            }
        });
    }

    pub fn undo_recipe(self) {
        self.run(async move {
            if self
                .recipe_change(RecipeKey::Undo, RecipeAction::Undo, RecipeChange::Undo)
                .await
            {
                self.notify(Notice::RecipeUndone);
            }
        });
        // The notice that started the Undo has closed.
        if !self.recipe_working(&RecipeKey::Undo, RecipeAction::Undo) {
            return;
        }
        self.spawn_task(async move {
            timer(UNDO_NOTICE_DELAY).await;
            if self.recipe_working(&RecipeKey::Undo, RecipeAction::Undo) {
                self.notify(Notice::RecipeUndoing);
            }
        });
    }

    /// Add a preset; its official Look first when the camera does not have
    /// it.
    pub fn add_preset(self, id: String) {
        let Some(preset) = self.recipe_presets().into_iter().find(|p| p.id == id) else {
            return;
        };
        if let Some(problem) = self
            .recipes
            .snapshot
            .live()
            .and_then(|s| (s.recipes.len() >= s.max_listed).then_some(RecipeError::CardFull))
        {
            self.alert(Alert::Recipe(problem));
            return;
        }
        let work = (RecipeKey::Preset(id.clone()), RecipeAction::Add);
        if !self.claim_recipe(&work) {
            return;
        }
        // A Look that the camera lacks goes on it too, and works after a
        // restart.
        let restart = preset
            .effect
            .as_deref()
            .is_some_and(|id| self.look(id).is_none());
        self.spawn_task(async move {
            let looked = async {
                match preset.effect.as_deref() {
                    Some(effect) => self.ensure_official_look(effect).await,
                    None => Ok(()),
                }
            };
            // The session's end reset the slot, and said so; a newer session
            // may hold an equal claim.
            let Some(looked) = self.within_session(looked).await else {
                return;
            };
            if let Err(error) = looked {
                self.release_recipe(&work);
                self.change_failed(Alert::Recipe(RecipeError::Look(error)));
                return;
            }
            if self.send_recipe_change(work, RecipeChange::Add(id)).await {
                let name = preset.recipe.name.clone();
                self.notify(Notice::RecipeAdded { name, restart });
            }
        });
    }

    /// The preset is on the camera: a recipe with its name and settings.
    /// The camera has a recipe with the preset's settings, under any name:
    /// the rule of a shared recipe (`domain::share::same_settings`).
    pub fn preset_added(self, preset: &PresetItem) -> bool {
        self.recipes.snapshot.live().is_some_and(|s| {
            s.recipes
                .iter()
                .any(|r| crate::domain::share::same_settings(&r.recipe, &preset.recipe))
        })
    }

    pub fn open_recipe_presets(self) {
        // The catalog names the Looks that presets add.
        self.load_catalog();
        self.clear_pasted();
        if self.index_presets().is_empty() {
            self.refresh_update_info();
        }
        self.push(Route::RecipePresets);
    }
}

/// The name of an Image Control type in the app language.
pub fn native_type_name(image_type: usize) -> String {
    tr(&format!("recipes.type.{image_type}"), &[])
}

/// Demo screens (`dev::screens`).
#[cfg(demo)]
impl AppState {
    /// The camera's settings came from the recipe `id`, and changed since.
    pub(crate) fn seed_changed_recipe(self, id: u32) {
        self.recipes.last_current.set(Some(id));
    }

    pub(crate) fn seed_recipes_failed(self) {
        self.recipes.snapshot.end_session();
        self.recipes.read.reset();
        self.recipes.error.set(Some(RecipeError::Service(
            crate::domain::ServiceError::Transport(crate::domain::TransportError::TimedOut),
        )));
    }
}

/// `snapshot`'s recipes in the order of `ids`; the others after them.
fn sort_recipes(snapshot: &mut RecipesSnapshot, ids: &[u32]) {
    snapshot
        .recipes
        .sort_by_key(|r| ids.iter().position(|id| *id == r.id).unwrap_or(usize::MAX));
}

/// The order that Edit made, `ids`, of the recipes that are on now, `on`:
/// each of them once, in the order of `ids`, then the others of `on`.
fn order_of_on(ids: &[u32], on: &[u32]) -> Vec<u32> {
    ids.iter()
        .copied()
        .filter(|id| on.contains(id))
        .chain(on.iter().copied().filter(|id| !ids.contains(id)))
        .collect()
}

#[cfg(test)]
mod order_tests {
    use super::order_of_on;

    #[test]
    fn the_order_names_each_recipe_that_is_on_once() {
        // Gamma moved up, Beta turned off, Delta turned on.
        assert_eq!(order_of_on(&[3, 1, 2], &[1, 3, 4]), [3, 1, 4]);
        assert_eq!(order_of_on(&[1, 2], &[1, 2]), [1, 2]);
    }
}
