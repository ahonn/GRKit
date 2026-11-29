//! The collection: Film Looks and recipes that the person saved on this
//! phone (a share, an import, or a copy of a camera's). Only the person adds,
//! renames, or deletes an item; nothing changes one by itself.
//!
//! Each item is a directory of the library root, named by its kind and its
//! content key, so the same content is kept once:
//!
//! - `item.json`: the fields of [`ItemFile`];
//! - `look.grf` and `cover.json`: the imported Look of the item, if any.
//!
//! The directory is the record: there is no index to lose. A directory of a
//! newer format is listed read-only and never written or deleted.

use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail, ensure};
use grkit_core::cover::Cover;
use grkit_core::recipes::{Family, Recipe};
use grkit_core::share::{self, Shared, SharedLook};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

/// The format of `item.json`.
pub const VERSION: u32 = 1;
/// The directory of the collection under the app's data directory.
pub const DIR: &str = "library-v1";

const ITEM_FILE: &str = "item.json";
const LOOK_FILE: &str = "look.grf";
const COVER_FILE: &str = "cover.json";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    Look,
    Recipe,
}

/// Where an item came from.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Origin {
    Share,
    Import,
    Camera,
}

/// The fields of `item.json`. Fields that this version does not know are
/// kept, so a newer app's additions survive a rename here.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ItemFile {
    pub version: u32,
    pub kind: Kind,
    pub name: String,
    pub origin: Origin,
    /// Seconds since 1970 when the item was saved.
    pub added: u64,
    pub content_key: String,
    /// The recipe of a recipe item.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub recipe: Option<Recipe>,
    /// The built-in Look that a recipe names, by ID.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub look_id: Option<String>,
    /// The name of the recipe's Look when it was saved, shown without a
    /// camera, whose catalog names a built-in Look.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub look_name: Option<String>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

/// An item of the collection.
#[derive(Clone, Debug, PartialEq)]
pub struct Item {
    /// The name of its directory.
    pub id: String,
    pub file: ItemFile,
    /// The imported Look of the item: the Look itself, or the Look of a
    /// recipe.
    pub look: Option<SharedLook>,
    /// Written by a newer app: shown, never changed.
    pub read_only: bool,
}

impl Item {
    pub fn family(&self) -> Option<Family> {
        self.file.recipe.as_ref().map(|r| r.family)
    }

    /// The share that adds this item to a camera, or travels in a link.
    pub fn shared(&self) -> Option<Shared> {
        match self.file.kind {
            Kind::Look => self.look.clone().map(Shared::Look),
            Kind::Recipe => {
                let mut recipe = self.file.recipe.clone()?;
                recipe.name = self.file.name.clone();
                let look_id = match &self.look {
                    Some(look) => look.id().ok(),
                    None => self.file.look_id.clone(),
                };
                Some(Shared::Recipe {
                    recipe,
                    look_id,
                    look: self.look.clone(),
                })
            }
        }
    }
}

/// A new item from a share or a camera's Look or recipe, keyed by its
/// content. `name` is the name it shows.
pub fn new_item(shared: &Shared, name: &str, origin: Origin, added: u64) -> Result<Item> {
    let (kind, recipe, look_id, look) = match shared {
        Shared::Look(look) => (Kind::Look, None, None, Some(look.clone())),
        Shared::Recipe {
            recipe,
            look_id,
            look,
        } => (
            Kind::Recipe,
            Some(recipe.clone()),
            look_id.clone().filter(|_| look.is_none()),
            look.clone(),
        ),
    };
    let look_key = look
        .as_ref()
        .map(|l| share::look_content_key(&l.grf))
        .transpose()?;
    let content_key = match (&recipe, &look_key) {
        (Some(recipe), _) => share::recipe_content_key(recipe, look_key.as_deref())?,
        (None, Some(key)) => key.clone(),
        (None, None) => bail!("A Look item needs its Look"),
    };
    let id = format!(
        "{}-{}",
        match kind {
            Kind::Look => "look",
            Kind::Recipe => "recipe",
        },
        &content_key[..16]
    );
    Ok(Item {
        id,
        file: ItemFile {
            version: VERSION,
            kind,
            name: name.to_owned(),
            origin,
            added,
            content_key,
            recipe,
            look_id,
            look_name: None,
            extra: Map::new(),
        },
        look,
        read_only: false,
    })
}

/// Each item under `root`, newest first. A directory that cannot be read is
/// left out.
pub fn load(root: &Path) -> Vec<Item> {
    let Ok(entries) = fs::read_dir(root) else {
        return Vec::new();
    };
    let mut items: Vec<Item> = entries
        .filter_map(|entry| entry.ok())
        .filter(|entry| entry.path().is_dir())
        .filter_map(|entry| {
            let id = entry.file_name().to_str()?.to_owned();
            if id.starts_with('.') {
                return None;
            }
            read_item(&entry.path(), id).ok()
        })
        .collect();
    items.sort_by(|a, b| b.file.added.cmp(&a.file.added).then(a.id.cmp(&b.id)));
    items
}

fn read_item(dir: &Path, id: String) -> Result<Item> {
    let value: Value = serde_json::from_slice(&fs::read(dir.join(ITEM_FILE))?)?;
    let version = value["version"].as_u64().context("no version")?;
    if version > u64::from(VERSION) {
        // Shown by name only: its fields may mean something else now.
        let file = ItemFile {
            version: version as u32,
            kind: serde_json::from_value(value["kind"].clone()).unwrap_or(Kind::Look),
            name: value["name"].as_str().unwrap_or_default().to_owned(),
            origin: Origin::Camera,
            added: value["added"].as_u64().unwrap_or_default(),
            content_key: String::new(),
            recipe: None,
            look_id: None,
            look_name: None,
            extra: Map::new(),
        };
        return Ok(Item {
            id,
            file,
            look: None,
            read_only: true,
        });
    }
    let file: ItemFile = serde_json::from_value(value)?;
    let look = match fs::read(dir.join(LOOK_FILE)) {
        Ok(grf) => {
            let cover: Value = serde_json::from_slice(&fs::read(dir.join(COVER_FILE))?)?;
            Some(SharedLook {
                grf,
                cover: Cover::from_json(&cover)?,
            })
        }
        Err(_) => None,
    };
    ensure!(
        file.kind == Kind::Recipe || look.is_some(),
        "A Look item without its Look"
    );
    Ok(Item {
        id,
        file,
        look,
        read_only: false,
    })
}

/// Save `item` under `root`. The same content already there is returned
/// instead, unchanged (`false`); a new one is written (`true`).
pub fn save(root: &Path, item: &Item) -> Result<(Item, bool)> {
    let dir = root.join(&item.id);
    if dir.exists() {
        if let Ok(have) = read_item(&dir, item.id.clone()) {
            return Ok((have, false));
        }
        // A broken directory of the same content: write it again.
        fs::remove_dir_all(&dir)?;
    }
    write_dir(root, item)?;
    Ok((item.clone(), true))
}

/// Rename the item `id`.
pub fn rename(root: &Path, id: &str, name: &str) -> Result<Item> {
    let mut item = read_item(&root.join(id), id.to_owned())?;
    ensure!(!item.read_only, "The item is of a newer version");
    // A Look carries its name in its file, which the camera shows. A cover
    // that drew the old name draws the new one.
    if let (Kind::Look, Some(look)) = (item.file.kind, &mut item.look) {
        if look.cover == Cover::for_name(&item.file.name) {
            look.cover = Cover::for_name(name);
        }
        let id = look.id()?;
        look.grf = crate::domain::look_media::relabel(&look.grf, &id, name, &look.cover)?;
    }
    item.file.name = name.to_owned();
    // The directory is replaced whole, so a rename never leaves half a file.
    write_dir(root, &item)?;
    Ok(item)
}

/// Give the Look item `id` the cover `cover`, which its file draws too.
pub fn set_cover(root: &Path, id: &str, cover: &Cover) -> Result<Item> {
    let mut item = read_item(&root.join(id), id.to_owned())?;
    ensure!(!item.read_only, "The item is of a newer version");
    let Some(look) = item.look.as_mut() else {
        bail!("The item is not a Film Look");
    };
    let look_id = look.id()?;
    look.grf = crate::domain::look_media::relabel(&look.grf, &look_id, &item.file.name, cover)?;
    look.cover = cover.clone();
    write_dir(root, &item)?;
    Ok(item)
}

/// Delete the item `id`.
pub fn delete(root: &Path, id: &str) -> Result<()> {
    let dir = root.join(id);
    if let Ok(item) = read_item(&dir, id.to_owned()) {
        ensure!(!item.read_only, "The item is of a newer version");
    }
    match fs::remove_dir_all(&dir) {
        Err(error) if error.kind() != std::io::ErrorKind::NotFound => Err(error.into()),
        _ => Ok(()),
    }
}

/// Write the item's files to a new directory, then put it in place.
fn write_dir(root: &Path, item: &Item) -> Result<()> {
    fs::create_dir_all(root)?;
    let temporary = root.join(format!(".{}.tmp", item.id));
    if temporary.exists() {
        fs::remove_dir_all(&temporary)?;
    }
    fs::create_dir(&temporary)?;
    fs::write(
        temporary.join(ITEM_FILE),
        serde_json::to_vec_pretty(&item.file)?,
    )?;
    if let Some(look) = &item.look {
        fs::write(temporary.join(LOOK_FILE), &look.grf)?;
        fs::write(
            temporary.join(COVER_FILE),
            serde_json::to_vec(&look.cover.to_json())?,
        )?;
    }
    let dir = root.join(&item.id);
    let old = root.join(format!(".{}.old", item.id));
    if dir.exists() {
        if old.exists() {
            fs::remove_dir_all(&old)?;
        }
        fs::rename(&dir, &old)?;
    }
    fs::rename(&temporary, &dir)?;
    if old.exists() {
        fs::remove_dir_all(&old)?;
    }
    Ok(())
}

/// The collection's directory under the app's data directory.
pub fn root(data_dir: &Path) -> PathBuf {
    data_dir.join(DIR)
}

/// The item of `items` with this content, if any.
pub fn find<'a>(items: &'a [Item], content_key: &str) -> Option<&'a Item> {
    items
        .iter()
        .find(|item| item.file.content_key == content_key)
}

#[cfg(test)]
mod tests;
