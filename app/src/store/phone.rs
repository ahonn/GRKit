//! What the phone keeps: the collection (`domain::library`), which the
//! person fills, and the camera snapshot (`domain::camera_snapshot`), the
//! last lists that the saved camera sent.

use std::collections::HashMap;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use grkit_core::share::{Shared, SharedLook};
use nsh_core::prelude::*;

use super::AppState;
use super::share::ShareLook;
use crate::camera_api::last_body::{self, Kind as BodyKind};
use crate::domain::library::{self, Item, Kind, Origin};
use crate::domain::recipes::RecipeItem;
use crate::domain::share as link;
use crate::domain::{Look, camera_snapshot};
use crate::strings::tr;

/// The part of the Film Looks or Recipes tab that shows, with a camera:
/// each part is one press away (`pages::looks::part_control`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    /// In the camera menu, and not in it.
    Camera,
    /// On the card only (Film Looks).
    Card,
    /// On this phone (`domain::library`).
    Phone,
}

/// Phone state, kept in the app state (`Copy` handles).
#[derive(Clone, Copy)]
pub struct PhoneStore {
    /// The collection, newest first.
    items: Signal<Vec<Item>>,
    /// The SHA-256 of the Look file of each item, by item ID: a camera Look
    /// with that content hash is saved on the phone.
    file_hashes: Signal<HashMap<String, String>>,
    /// The saved camera's snapshot time, in seconds since 1970.
    snapshot_saved: Signal<Option<u64>>,
    /// The key of the save under way (`phone:<what>`).
    saving: Signal<Option<String>>,
    looks_part: Signal<Part>,
    recipes_part: Signal<Part>,
}

impl PhoneStore {
    pub fn new() -> Self {
        Self {
            items: signal(Vec::new()),
            file_hashes: signal(HashMap::new()),
            snapshot_saved: signal(None),
            saving: signal(None),
            looks_part: signal(Part::Camera),
            recipes_part: signal(Part::Camera),
        }
    }
}

impl Default for PhoneStore {
    fn default() -> Self {
        Self::new()
    }
}

fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

/// The folder under the data directory that a demo keeps its phone files
/// in, emptied at each start: a demo screen shows only what it seeds.
const DEMO_DIR: &str = "demo";

fn phone_dir(demo: bool) -> Option<PathBuf> {
    data_dir().map(|dir| if demo { dir.join(DEMO_DIR) } else { dir })
}

fn library_root(demo: bool) -> Option<PathBuf> {
    phone_dir(demo).map(|dir| library::root(&dir))
}

fn snapshot_root(demo: bool) -> Option<PathBuf> {
    phone_dir(demo).map(|dir| camera_snapshot::root(&dir))
}

/// A name that a camera takes: Looks the camera's rule
/// (`domain::looks::valid_name`), recipes 1 to 16 printable ASCII characters
/// without edge spaces.
pub fn valid_item_name(kind: Kind, name: &str) -> bool {
    match kind {
        Kind::Look => crate::domain::looks::valid_name(name),
        Kind::Recipe => {
            (1..=grkit_core::abi::RECIPE_NAME_CHARS).contains(&name.chars().count())
                && name.chars().all(|c| (' '..='~').contains(&c))
                && name.trim() == name
        }
    }
}

impl AppState {
    /// The part that the Film Looks tab shows.
    pub fn looks_part_signal(self) -> Signal<Part> {
        self.phone.looks_part
    }

    /// The part that the Recipes tab shows.
    pub fn recipes_part_signal(self) -> Signal<Part> {
        self.phone.recipes_part
    }

    // --- The collection -----------------------------------------------------

    pub fn phone_items(self) -> Vec<Item> {
        self.phone.items.get()
    }

    pub fn phone_item(self, id: &str) -> Option<Item> {
        self.phone
            .items
            .with(|items| items.iter().find(|i| i.id == id).cloned())
    }

    /// A save to the phone is under way for `key`.
    pub fn phone_saving(self, key: &str) -> bool {
        self.phone.saving.with(|s| s.as_deref() == Some(key))
    }

    /// The item that keeps this Look of the camera: one whose Look file is
    /// the same.
    pub fn phone_item_of_look(self, look: &Look) -> Option<Item> {
        let id = self.phone.file_hashes.with(|hashes| {
            hashes
                .iter()
                .find(|(_, hash)| hash.eq_ignore_ascii_case(&look.content_hash))
                .map(|(id, _)| id.clone())
        })?;
        self.phone_item(&id)
            .filter(|item| item.file.kind == Kind::Look)
    }

    /// The item that keeps this recipe of the camera, when the phone can tell:
    /// a recipe on a built-in Look, or on an imported Look whose file the
    /// phone has.
    pub fn phone_item_of_recipe(self, item: &RecipeItem) -> Option<Item> {
        let look_id = link::recipe_look_id(&item.recipe, item.effect_id.as_deref());
        let look_key = match look_id.as_deref() {
            Some(id) if link::is_imported(id) => {
                let look = self.look(id)?;
                let hash = look.content_hash.to_ascii_lowercase();
                let owner = self.phone.file_hashes.with(|hashes| {
                    hashes
                        .iter()
                        .find(|(_, h)| h.eq_ignore_ascii_case(&hash))
                        .map(|(id, _)| id.clone())
                })?;
                let grf = self.phone_item(&owner)?.look?.grf;
                Some(grkit_core::share::look_content_key(&grf).ok()?)
            }
            _ => None,
        };
        let key = grkit_core::share::recipe_content_key(&item.recipe, look_key.as_deref()).ok()?;
        self.phone.items.with(|items| {
            library::find(items, &key)
                .filter(|i| i.file.kind == Kind::Recipe)
                .cloned()
        })
    }

    /// Read the collection and the saved camera's snapshot, at start.
    pub(super) fn load_phone(self) {
        if self.demo {
            if let Some(dir) = phone_dir(true) {
                let _ = std::fs::remove_dir_all(dir);
            }
            return;
        }
        if let Some(root) = library_root(false) {
            self.set_items(library::load(&root));
        }
        let (Some(root), Some(camera)) = (snapshot_root(self.demo), self.remembered()) else {
            return;
        };
        let saved = camera_snapshot::read(&root, &camera.peripheral_id);
        self.phone.snapshot_saved.set(saved.saved);
        if let Some(snapshot) = saved
            .looks
            .and_then(|body| crate::domain::looks::parse_looks(&body).ok())
        {
            self.restore_offline_looks(camera.peripheral_id.clone(), snapshot);
        }
        if let Some(snapshot) = saved
            .recipes
            .and_then(|body| crate::domain::recipes::parse_recipes(&body).ok())
        {
            self.restore_offline_recipes(camera.peripheral_id, snapshot);
        }
    }

    fn set_items(self, items: Vec<Item>) {
        let hashes = items
            .iter()
            .filter_map(|item| {
                let grf = &item.look.as_ref()?.grf;
                Some((item.id.clone(), grkit_core::packaging::sha256(grf)))
            })
            .collect();
        self.phone.file_hashes.set(hashes);
        self.phone.items.set(items);
    }

    fn reload_items(self) {
        if let Some(root) = library_root(self.demo) {
            self.set_items(library::load(&root));
        }
    }

    /// Save `shared` as `name`, and say so. `then` runs after a save, also
    /// of content that the phone had.
    fn save_shared(
        self,
        key: String,
        shared: Shared,
        name: String,
        origin: Origin,
        then: impl FnOnce(AppState) + 'static,
    ) {
        let saved = library_root(self.demo)
            .ok_or_else(|| anyhow::anyhow!("no data directory"))
            .and_then(|root| {
                let mut item = library::new_item(&shared, &name, origin, now())?;
                item.file.look_name = self.look_name_of(&shared);
                library::save(&root, &item)
            });
        self.phone.saving.set(None);
        match saved {
            Ok((item, new)) => {
                self.reload_items();
                let name = item.file.name.clone();
                self.show_toast(if new {
                    tr("phone.saved", &[("name", &name)])
                } else {
                    tr("phone.already_saved", &[("name", &name)])
                });
                let _ = key;
                then(self);
            }
            Err(error) => {
                log::warn!("Could not save to the phone: {error:#}");
                self.show_toast(tr("phone.save_failed", &[]));
            }
        }
    }

    /// The name of the built-in Look of a recipe share, as the camera or the
    /// catalog names it now.
    fn look_name_of(self, shared: &Shared) -> Option<String> {
        let Shared::Recipe {
            look_id: Some(id),
            look: None,
            ..
        } = shared
        else {
            return None;
        };
        self.look(id).map(|look| look.name).or_else(|| {
            self.catalog_items()?
                .into_iter()
                .find(|item| item.look.id == *id)
                .map(|item| item.look.name)
        })
    }

    /// Save the open share (Save to Phone on its page).
    pub fn save_share_to_phone(self) {
        let Some(shared) = self.incoming_share() else {
            return;
        };
        let name = shared_name(&shared);
        self.save_shared("phone:share".into(), shared, name, Origin::Share, |_| {});
    }

    /// Save a Look of the camera, its file read from the camera.
    pub fn save_camera_look(self, id: String) {
        self.save_camera_look_then(id, |_| {});
    }

    /// As [`Self::save_camera_look`], then `then` (Save to Phone and Delete).
    pub fn save_camera_look_then(self, id: String, then: impl FnOnce(AppState) + 'static) {
        let Some(look) = self.look(&id) else { return };
        let key = format!("phone:look:{id}");
        if !self.claim_save(&key) {
            return;
        }
        self.run(async move {
            match self.shared_look_data(&look).await {
                Ok(data) => {
                    let name = look.name.clone();
                    self.save_shared(key, Shared::Look(data), name, Origin::Camera, then);
                }
                Err(error) => {
                    self.phone.saving.set(None);
                    self.alert(super::Alert::Share(error));
                }
            }
        });
    }

    /// Save a recipe of the camera, with its imported Look.
    pub fn save_camera_recipe(self, id: u32) {
        self.save_camera_recipe_then(id, |_| {});
    }

    /// As [`Self::save_camera_recipe`], then `then`.
    pub fn save_camera_recipe_then(self, id: u32, then: impl FnOnce(AppState) + 'static) {
        let Some(item) = self.recipe(id) else { return };
        let key = format!("phone:recipe:{id}");
        if !self.claim_save(&key) {
            return;
        }
        let name = self.recipe_name(&item);
        self.run(async move {
            let look_id = link::recipe_look_id(&item.recipe, item.effect_id.as_deref());
            let look = match look_id.as_deref() {
                Some(id) if link::is_imported(id) => match self.look(id) {
                    Some(look) => match self.shared_look_data(&look).await {
                        Ok(data) => Some(data),
                        Err(error) => {
                            self.phone.saving.set(None);
                            self.alert(super::Alert::Share(error));
                            return;
                        }
                    },
                    None => None,
                },
                _ => None,
            };
            let mut recipe = item.recipe.clone();
            recipe.name = name.clone();
            let shared = Shared::Recipe {
                recipe,
                look_id,
                look,
            };
            self.save_shared(key, shared, name, Origin::Camera, then);
        });
    }

    /// Save an imported Look made on the phone (`AppState::save_import`).
    pub(super) fn save_import_to_phone(self, look: SharedLook, name: String) {
        if !self.claim_save("phone:import") {
            return;
        }
        self.save_shared(
            "phone:import".into(),
            Shared::Look(look),
            name,
            Origin::Import,
            |app| {
                app.discard_import();
                app.pop_to(super::Tab::Looks, 0);
            },
        );
    }

    fn claim_save(self, key: &str) -> bool {
        if self.phone.saving.with(Option::is_some) {
            return false;
        }
        self.phone.saving.set(Some(key.to_owned()));
        true
    }

    /// Rename the item `id`; false when the name does not fit a camera.
    pub fn rename_phone_item(self, id: &str, name: &str) -> bool {
        let Some(item) = self.phone_item(id) else {
            return false;
        };
        let name = name.trim();
        if !valid_item_name(item.file.kind, name) {
            return false;
        }
        let Some(root) = library_root(self.demo) else {
            return false;
        };
        match library::rename(&root, id, name) {
            Ok(_) => {
                self.reload_items();
                true
            }
            Err(error) => {
                log::warn!("Could not rename {id}: {error:#}");
                false
            }
        }
    }

    /// Give the Look item `id` the cover `cover`. False when it could not
    /// be saved.
    pub fn set_phone_cover(self, id: &str, cover: &grkit_core::cover::Cover) -> bool {
        let Some(root) = library_root(self.demo) else {
            return false;
        };
        match library::set_cover(&root, id, cover) {
            Ok(_) => {
                self.reload_items();
                true
            }
            Err(error) => {
                log::warn!("Could not change the cover of {id}: {error:#}");
                false
            }
        }
    }

    /// Close the page `route` and the pages above it, on each tab.
    pub fn close_route(self, route: &super::Route) {
        self.stacks.update(|stacks| {
            for stack in stacks.iter_mut() {
                if let Some(at) = stack.iter().position(|r| r == route) {
                    stack.truncate(at);
                }
            }
        });
    }

    /// Delete the item `id` (after the confirm of its page).
    pub fn delete_phone_item(self, id: &str) {
        let Some(root) = library_root(self.demo) else {
            return;
        };
        match library::delete(&root, id) {
            Ok(()) => self.reload_items(),
            Err(error) => {
                log::warn!("Could not delete {id}: {error:#}");
                self.show_toast(tr("phone.delete_failed", &[]));
            }
        }
    }

    /// Leave the page of the item `id` (it was deleted).
    pub fn close_phone_item(self, id: &str) {
        self.close_route(&super::Route::PhoneItem(id.to_owned()));
    }

    /// Share the item `id`, as a camera's Look or recipe is shared.
    pub fn share_phone_item(self, id: &str) {
        let Some(item) = self.phone_item(id) else {
            return;
        };
        let Some(shared) = item.shared() else { return };
        let title = format!("{} · GRKit", item.file.name);
        let look = match &item.look {
            Some(data) => ShareLook::Phone(data.clone()),
            None => ShareLook::None,
        };
        self.share_flow(format!("phone:{id}"), title, look, move |_| match shared {
            Shared::Look(look) => link::look_payload(&look),
            Shared::Recipe {
                recipe,
                look_id,
                look,
            } => link::recipe_payload(&recipe, look_id.as_deref(), look.as_ref()),
        });
    }

    /// Put the item `id` on the connected camera (the share plan).
    pub fn put_phone_item_on_camera(self, id: &str) {
        let Some(shared) = self.phone_item(id).and_then(|i| i.shared()) else {
            return;
        };
        self.add_shared(shared, &format!("phone:{id}"), |_| {});
    }

    // --- The camera snapshot --------------------------------------------------

    /// When the phone last read the saved camera.
    pub fn snapshot_saved(self) -> Option<u64> {
        self.phone.snapshot_saved.get()
    }

    /// Keep the camera's last answer of `kind` as the snapshot of the saved
    /// camera.
    pub(super) fn save_snapshot(self, kind: BodyKind) {
        let Some(body) = last_body::take(kind) else {
            return;
        };
        let (Some(root), Some(camera)) = (snapshot_root(self.demo), self.remembered()) else {
            return;
        };
        let time = now();
        match camera_snapshot::write(&root, &camera.peripheral_id, kind, &body, time) {
            Ok(()) => self.phone.snapshot_saved.set(Some(time)),
            Err(error) => log::warn!("Could not save the camera snapshot: {error:#}"),
        }
    }

    /// Forget the snapshot of a camera that the person forgot.
    pub(super) fn forget_snapshot(self, camera: &str) {
        if let Some(root) = snapshot_root(self.demo) {
            camera_snapshot::remove(&root, camera);
        }
    }
}

/// The name that a share shows: its recipe's, or its Look's.
pub fn shared_name(shared: &Shared) -> String {
    match shared {
        Shared::Recipe { recipe, .. } => recipe.name.clone(),
        Shared::Look(look) => grkit_core::effects::decode(&look.grf)
            .map(|(effect, _)| effect.name)
            .unwrap_or_default(),
    }
}

/// Demo screens (`dev::screens`).
#[cfg(demo)]
impl AppState {
    /// The collection of a demo screen, kept in memory only.
    pub(crate) fn seed_phone_items(self, items: Vec<Item>) {
        self.set_items(items);
    }

    /// A camera snapshot of a demo screen.
    pub(crate) fn seed_snapshot(
        self,
        camera: String,
        looks: crate::domain::LooksSnapshot,
        recipes: crate::domain::recipes::RecipesSnapshot,
        saved: u64,
    ) {
        self.phone.snapshot_saved.set(Some(saved));
        self.restore_offline_looks(camera.clone(), looks);
        self.restore_offline_recipes(camera, recipes);
    }
}
