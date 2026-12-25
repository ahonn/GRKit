//! What the phone keeps about cameras and for itself, in one place: the
//! saved cameras, the update this phone sent and the versions it saw, the
//! module changes that wait for an update and the module cache, the learned
//! access point warm-up, the pictures over the Looks, the camera snapshots,
//! and the collection's folder (`domain::library`).
//!
//! The small records are JSON files in the app's data directory, each
//! replaced whole by [`write_atomic`]; the demo keeps them in memory, and
//! its file trees in a folder of its own that each start empties.

mod module_cache;
pub mod snapshot;

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::time::Duration;

use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

pub use module_cache::{CachedIcon, ModuleCache};

use crate::domain::connect_policy::{WARM_RECONNECT_WINDOW, next_warmup};
use crate::domain::modules::ModuleDraft;
use crate::domain::{
    CameraModel, ConnectOptions, ConnectReport, PeripheralId, RememberedCamera, UpdateError,
    UpdateIntent, decode_saved, encode_saved, remove_saved,
};

const SAVED_CAMERAS: &str = "saved_cameras.json";
const INTENT: &str = "pending_update.json";
const SEEN_VERSIONS: &str = "seen_versions.json";
const SEEN_FIRMWARE: &str = "seen_firmware.json";
const RELEASE_CHECKS: &str = "release_checks.json";
const RECIPE_APPLIES: &str = "recipe_applies.json";
const WARMUP: &str = "connect-warmup.json";
const MODULE_DRAFTS: &str = "module-drafts-v1";
const MODULE_CACHE: &str = "module-cache-v1";
const LOOK_PICTURES: &str = "look_pictures.json";
const PICTURE_STYLE: &str = "look_picture_style.json";
const CHOSEN_PICTURES: &str = "look-pictures-v1";

/// The recipe apply that asks for a rating.
const REVIEW_RECIPE_APPLIES: u32 = 3;

/// Replace the file at `path` with `bytes` whole: written beside it, then
/// renamed over it, so a reader never sees half of it.
pub(crate) fn write_atomic(path: &Path, bytes: &[u8]) -> io::Result<()> {
    let parent = path.parent().unwrap_or(Path::new("."));
    fs::create_dir_all(parent)?;
    let name = path
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default();
    let temporary = parent.join(format!(".{name}.tmp"));
    fs::write(&temporary, bytes)?;
    fs::rename(temporary, path)
}

/// A name safe for one path component, and distinct for distinct input.
fn file_name(name: &str) -> String {
    let mut out = String::with_capacity(name.len());
    for byte in name.bytes() {
        if byte.is_ascii_alphanumeric() || byte == b'-' || byte == b'_' {
            out.push(byte as char);
        } else {
            out.push_str(&format!("%{byte:02X}"));
        }
    }
    out
}

/// Where the small records live.
enum Store {
    /// Files under the data directory; `None` without one.
    Files(Option<PathBuf>),
    /// The demo's records, which no file keeps.
    #[cfg_attr(not(demo), allow(dead_code))]
    Memory(RefCell<BTreeMap<String, Vec<u8>>>),
}

impl Store {
    fn read(&self, name: &str) -> Option<Vec<u8>> {
        match self {
            Store::Files(root) => fs::read(root.as_ref()?.join(name)).ok(),
            Store::Memory(records) => records.borrow().get(name).cloned(),
        }
    }

    fn write(&self, name: &str, bytes: &[u8]) -> io::Result<()> {
        match self {
            Store::Files(Some(root)) => write_atomic(&root.join(name), bytes),
            Store::Files(None) => Err(io::Error::other("App storage is unavailable")),
            Store::Memory(records) => {
                records.borrow_mut().insert(name.to_owned(), bytes.to_vec());
                Ok(())
            }
        }
    }

    fn remove(&self, name: &str) {
        match self {
            Store::Files(root) => {
                if let Some(root) = root {
                    let _ = fs::remove_file(root.join(name));
                }
            }
            Store::Memory(records) => {
                records.borrow_mut().remove(name);
            }
        }
    }

    fn read_json<T: DeserializeOwned>(&self, name: &str) -> Option<T> {
        serde_json::from_slice(&self.read(name)?).ok()
    }
}

/// Where the saved cameras live.
enum SavedIn {
    /// With the other records.
    #[cfg_attr(target_os = "android", allow(dead_code))]
    Store,
    /// In the host's own storage (Android preferences).
    #[cfg(target_os = "android")]
    Host,
    /// Nowhere: the desktop build has no camera to save.
    #[cfg_attr(any(target_os = "ios", target_os = "android"), allow(dead_code))]
    Nowhere,
}

/// What the app remembers per camera between connects: the learned access
/// point warm-up and when the camera last connected.
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize)]
struct Warmup {
    learned_ms: Option<u64>,
    last_connected_ms: Option<u64>,
}

/// The photo of the person's that shows over a Look on its page, the Looks
/// tab and the camera tab in [`PictureStyle::Mine`], by Look ID: the ID
/// names the same Look on each camera.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct LookPicture {
    pub shows: PictureSource,
    /// The path on the card of the photo the person chose, if any. The
    /// phone keeps its preview, so it shows without the camera; another
    /// source keeps it for a later return.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chosen: Option<String>,
}

/// Which of the person's photos shows over a Look in [`PictureStyle::Mine`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PictureSource {
    /// The photo the person chose.
    Chosen,
    /// The newest photo of the card taken with the Look; also a source an
    /// older app kept.
    #[default]
    #[serde(other)]
    Latest,
}

/// What shows over each Look, for all of them at once.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PictureStyle {
    /// The same sample photo through each Look, to compare them.
    Sample,
    /// A photo the person took with each Look ([`LookPicture`]); a Look
    /// without one shows its cover only. The default: a choice saved
    /// before keeps its value.
    #[default]
    Mine,
}

/// What the phone keeps.
pub struct PhoneRecords {
    store: Store,
    /// The folder of the file trees: the collection, the snapshots and the
    /// module cache. `None` without a data directory.
    root: Option<PathBuf>,
    saved: SavedIn,
    /// The module cache is kept: the demo camera answers at once and keeps
    /// none.
    module_cache: bool,
}

impl PhoneRecords {
    /// The records of the phone, in the app's data directory.
    pub fn phone() -> Self {
        let root = nsh_core::prelude::data_dir();
        Self {
            store: Store::Files(root.clone()),
            root,
            saved: if cfg!(target_os = "ios") {
                SavedIn::Store
            } else {
                #[cfg(target_os = "android")]
                {
                    SavedIn::Host
                }
                #[cfg(not(target_os = "android"))]
                {
                    SavedIn::Nowhere
                }
            },
            module_cache: true,
        }
    }

    /// The demo's records: in memory, and its file trees in the `demo`
    /// folder of the data directory, emptied here, so a demo screen shows
    /// only what it seeds.
    #[cfg(demo)]
    pub fn demo() -> Self {
        let root = nsh_core::prelude::data_dir().map(|dir| dir.join("demo"));
        if let Some(root) = &root {
            let _ = fs::remove_dir_all(root);
        }
        Self {
            store: Store::Memory(RefCell::new(BTreeMap::new())),
            root,
            saved: SavedIn::Store,
            module_cache: false,
        }
    }

    // The saved cameras.

    /// The saved cameras, the most recent first.
    pub fn saved_cameras(&self) -> Vec<RememberedCamera> {
        let text = match self.saved {
            SavedIn::Store => self
                .store
                .read(SAVED_CAMERAS)
                .and_then(|bytes| String::from_utf8(bytes).ok()),
            #[cfg(target_os = "android")]
            SavedIn::Host => crate::platform::load_saved(),
            SavedIn::Nowhere => None,
        };
        text.and_then(|text| decode_saved(&text).ok())
            .unwrap_or_default()
    }

    pub fn save_cameras(&self, cameras: &[RememberedCamera]) -> Result<(), String> {
        if matches!(self.saved, SavedIn::Nowhere) {
            return Ok(());
        }
        let text = encode_saved(cameras)?;
        match self.saved {
            SavedIn::Store => self
                .store
                .write(SAVED_CAMERAS, text.as_bytes())
                .map_err(|e| e.to_string()),
            #[cfg(target_os = "android")]
            SavedIn::Host => crate::platform::save_saved(&text),
            SavedIn::Nowhere => Ok(()),
        }
    }

    // The update.

    /// The update this phone sent and has not seen end.
    pub fn intent(&self) -> Option<UpdateIntent> {
        self.store.read_json(INTENT)
    }

    pub fn save_intent(&self, intent: &UpdateIntent) -> Result<(), UpdateError> {
        serde_json::to_vec(intent)
            .map_err(io::Error::other)
            .and_then(|bytes| self.store.write(INTENT, &bytes))
            .map_err(|_| UpdateError::Service(crate::strings::tr("error.phone_save_body", &[])))
    }

    pub fn clear_intent(&self) {
        self.store.remove(INTENT);
    }

    fn seen_versions(&self) -> BTreeMap<String, String> {
        self.store.read_json(SEEN_VERSIONS).unwrap_or_default()
    }

    /// The GRKit version this phone last saw on `camera`.
    pub fn seen_version(&self, camera: &str) -> Option<String> {
        self.seen_versions().remove(camera)
    }

    pub fn save_seen_version(&self, camera: &str, version: &str) {
        let mut versions = self.seen_versions();
        if versions.get(camera).map(String::as_str) == Some(version) {
            return;
        }
        versions.insert(camera.to_owned(), version.to_owned());
        self.write_seen_versions(&versions);
    }

    fn write_seen_versions(&self, versions: &BTreeMap<String, String>) {
        if let Ok(bytes) = serde_json::to_vec(versions) {
            let _ = self.store.write(SEEN_VERSIONS, &bytes);
        }
    }

    /// The firmware that this phone last saw on `camera`.
    pub fn seen_firmware(&self, camera: &str) -> Option<String> {
        self.store
            .read_json::<BTreeMap<String, String>>(SEEN_FIRMWARE)
            .unwrap_or_default()
            .remove(camera)
    }

    pub fn save_seen_firmware(&self, camera: &str, firmware: &str) {
        self.update_map(SEEN_FIRMWARE, |map: &mut BTreeMap<String, String>| {
            map.insert(camera.to_owned(), firmware.to_owned()) != Some(firmware.to_owned())
        });
    }

    /// When the release site last answered a check for `camera` made
    /// without it, in milliseconds since 1970.
    pub fn release_checked_ms(&self, camera: &str) -> Option<u64> {
        self.store
            .read_json::<BTreeMap<String, u64>>(RELEASE_CHECKS)
            .unwrap_or_default()
            .remove(camera)
    }

    pub fn save_release_checked(&self, camera: &str) {
        let now = now_ms();
        self.update_map(RELEASE_CHECKS, |map: &mut BTreeMap<String, u64>| {
            map.insert(camera.to_owned(), now);
            true
        });
    }

    /// Change the JSON map in `name`; `change` says whether it changed it.
    fn update_map<V: Serialize + DeserializeOwned>(
        &self,
        name: &str,
        change: impl FnOnce(&mut BTreeMap<String, V>) -> bool,
    ) {
        let mut map = self.store.read_json(name).unwrap_or_default();
        if !change(&mut map) {
            return;
        }
        let saved = serde_json::to_vec(&map)
            .map_err(io::Error::other)
            .and_then(|bytes| self.store.write(name, &bytes));
        if let Err(error) = saved {
            app_warn!("Could not save {name}: {error}");
        }
    }

    /// Counts a recipe that applied: true for the one that asks for a rating,
    /// and never again after it.
    pub fn count_recipe_for_review(&self) -> bool {
        let count = self.store.read_json::<u32>(RECIPE_APPLIES).unwrap_or(0) + 1;
        if count > REVIEW_RECIPE_APPLIES {
            return false;
        }
        // A count that is not kept would ask again.
        self.store
            .write(RECIPE_APPLIES, count.to_string().as_bytes())
            .is_ok()
            && count == REVIEW_RECIPE_APPLIES
    }

    // The pictures over the Looks.

    /// The pictures that are not the default, by Look ID.
    pub fn look_pictures(&self) -> BTreeMap<String, LookPicture> {
        self.store.read_json(LOOK_PICTURES).unwrap_or_default()
    }

    pub fn save_look_picture(&self, look: &str, picture: &LookPicture) {
        self.update_map(LOOK_PICTURES, |map: &mut BTreeMap<String, LookPicture>| {
            let kept = *picture != LookPicture::default();
            if map.get(look) == kept.then_some(picture) {
                return false;
            }
            if kept {
                map.insert(look.to_owned(), picture.clone());
            } else {
                map.remove(look);
            }
            true
        });
    }

    /// What shows over the Looks.
    pub fn picture_style(&self) -> PictureStyle {
        self.store.read_json(PICTURE_STYLE).unwrap_or_default()
    }

    pub fn save_picture_style(&self, style: PictureStyle) {
        let saved = serde_json::to_vec(&style)
            .map_err(io::Error::other)
            .and_then(|bytes| self.store.write(PICTURE_STYLE, &bytes));
        if let Err(error) = saved {
            app_warn!("Could not save {PICTURE_STYLE}: {error}");
        }
    }

    fn chosen_name(look: &str) -> String {
        format!("{CHOSEN_PICTURES}/{}.jpg", file_name(look))
    }

    /// The preview of the photo chosen for the Look `look`, a JPEG.
    pub fn chosen_picture(&self, look: &str) -> Option<Vec<u8>> {
        self.store.read(&Self::chosen_name(look))
    }

    pub fn save_chosen_picture(&self, look: &str, jpeg: &[u8]) -> io::Result<()> {
        self.store.write(&Self::chosen_name(look), jpeg)
    }

    // Modules.

    fn draft_name(camera: &str) -> String {
        format!("{MODULE_DRAFTS}/{}.json", file_name(camera))
    }

    /// The module changes that wait for the next update of `camera`.
    pub fn module_draft(&self, camera: &str) -> ModuleDraft {
        self.store
            .read_json(&Self::draft_name(camera))
            .unwrap_or_default()
    }

    pub fn save_module_draft(&self, camera: &str, draft: &ModuleDraft) {
        let name = Self::draft_name(camera);
        if draft.is_empty() {
            self.store.remove(&name);
            return;
        }
        let saved = serde_json::to_vec(draft)
            .map_err(io::Error::other)
            .and_then(|bytes| self.store.write(&name, &bytes));
        if let Err(error) = saved {
            app_warn!("Could not save the module changes: {error}");
        }
    }

    /// The phone's copy of the module catalog, icons and state of `camera`
    /// in `language`.
    pub fn module_cache(&self, camera: &str, language: &str) -> Option<ModuleCache> {
        let root = self.root.as_ref().filter(|_| self.module_cache)?;
        Some(ModuleCache::at(
            &root
                .join(MODULE_CACHE)
                .join(file_name(camera))
                .join(file_name(language)),
        ))
    }

    // The access point warm-up.

    fn warmups(&self) -> BTreeMap<String, Warmup> {
        self.store.read_json(WARMUP).unwrap_or_default()
    }

    fn write_warmups(&self, entries: &BTreeMap<String, Warmup>) {
        let saved = serde_json::to_vec(entries)
            .map_err(io::Error::other)
            .and_then(|bytes| self.store.write(WARMUP, &bytes));
        if let Err(error) = saved {
            app_warn!("Could not save connect warm-up: {error}");
        }
    }

    /// The options for connecting to `camera`: its learned warm-up, and
    /// whether a recent connect finds its access point still up.
    pub fn connect_options(&self, camera: &str) -> ConnectOptions {
        let entry = self.warmups().get(camera).copied().unwrap_or_default();
        ConnectOptions {
            learned_warmup: entry.learned_ms.map(Duration::from_millis),
            cold_start: entry.last_connected_ms.is_none_or(|last| {
                now_ms().saturating_sub(last) >= WARM_RECONNECT_WINDOW.as_millis() as u64
            }),
            advertised_powered_on: false,
            unseen: false,
        }
    }

    /// Record a successful connect. Only a cold start teaches the warm-up.
    pub fn learn_warmup(
        &self,
        camera: &str,
        model: CameraModel,
        options: ConnectOptions,
        report: &ConnectReport,
    ) {
        let mut entries = self.warmups();
        let entry = entries.entry(camera.to_owned()).or_default();
        if options.cold_start {
            let next = next_warmup(
                options.learned_warmup,
                model,
                report.first_join,
                report.first_join_elapsed,
                report.first_join_verified,
            );
            entry.learned_ms = Some(next.as_millis() as u64);
        }
        entry.last_connected_ms = Some(now_ms());
        self.write_warmups(&entries);
    }

    // The file trees.

    /// The folder of the collection (`domain::library`).
    pub fn library_root(&self) -> Option<PathBuf> {
        self.root.as_deref().map(crate::domain::library::root)
    }

    /// The folder of the camera snapshots ([`snapshot`]).
    pub fn snapshot_root(&self) -> Option<PathBuf> {
        self.root.as_deref().map(snapshot::root)
    }

    // Forgetting a camera.

    /// Forget `camera`: its saved entry, its snapshot, the version and
    /// firmware this phone saw on it, its last release check, its module changes and module cache, and its learned
    /// warm-up. An update this phone sent to it stays: the camera may be
    /// mid-update, and its recovery record must not go silently. Returns the
    /// saved cameras that are left.
    pub fn forget(&self, camera: &PeripheralId) -> Result<Vec<RememberedCamera>, String> {
        let mut cameras = self.saved_cameras();
        remove_saved(&mut cameras, camera);
        let saved = self.save_cameras(&cameras);
        if let Some(root) = self.snapshot_root() {
            snapshot::remove(&root, camera);
        }
        let mut versions = self.seen_versions();
        if versions.remove(camera.as_str()).is_some() {
            self.write_seen_versions(&versions);
        }
        for name in [SEEN_FIRMWARE, RELEASE_CHECKS] {
            self.update_map(name, |map: &mut BTreeMap<String, serde_json::Value>| {
                map.remove(camera.as_str()).is_some()
            });
        }
        self.store.remove(&Self::draft_name(camera));
        if let Some(root) = &self.root {
            let _ = fs::remove_dir_all(root.join(MODULE_CACHE).join(file_name(camera)));
        }
        let mut warmups = self.warmups();
        if warmups.remove(camera.as_str()).is_some() {
            self.write_warmups(&warmups);
        }
        if self
            .intent()
            .is_some_and(|intent| intent.camera_id == *camera)
        {
            app_info!("forget camera: its pending update stays");
        }
        saved.map(|()| cameras)
    }
}

fn now_ms() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn forgetting_a_camera_keeps_its_pending_update() {
        let root = std::env::temp_dir().join(format!("grkit-records-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let records = PhoneRecords {
            store: Store::Files(Some(root.clone())),
            root: Some(root.clone()),
            saved: SavedIn::Store,
            module_cache: true,
        };
        let camera = &PeripheralId::new("CAM-1");
        records
            .save_cameras(&[RememberedCamera::new(
                camera.clone(),
                CameraModel::Gr3,
                "GR",
            )])
            .unwrap();
        records.save_seen_version(camera, "1.7.0");
        records.save_seen_firmware(camera, "2.21");
        records.save_release_checked(camera);
        assert_eq!(records.seen_firmware(camera).as_deref(), Some("2.21"));
        assert!(records.release_checked_ms(camera).is_some());
        records.save_module_draft(
            camera,
            &ModuleDraft {
                add: ["A".to_owned()].into(),
                ..ModuleDraft::default()
            },
        );
        records
            .module_cache(camera, "en")
            .unwrap()
            .save_icon("A", None);
        let intent = UpdateIntent {
            camera_id: camera.clone(),
            kind: crate::domain::UpdateKind::Install,
            baseline: "1.6.0".into(),
            target: "1.7.0".into(),
            confirmed: true,
            modules: Vec::new(),
        };
        records.save_intent(&intent).unwrap();

        assert_eq!(records.forget(camera).unwrap(), Vec::new());
        assert!(records.saved_cameras().is_empty());
        assert_eq!(records.seen_version(camera), None);
        assert_eq!(records.seen_firmware(camera), None);
        assert_eq!(records.release_checked_ms(camera), None);
        assert!(records.module_draft(camera).is_empty());
        assert_eq!(records.module_cache(camera, "en").unwrap().icon("A"), None);
        assert_eq!(records.intent(), Some(intent));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn the_third_recipe_alone_asks_for_a_review() {
        let records = PhoneRecords {
            store: Store::Memory(RefCell::new(BTreeMap::new())),
            root: None,
            saved: SavedIn::Store,
            module_cache: false,
        };
        let asks: Vec<bool> = (0..5).map(|_| records.count_recipe_for_review()).collect();
        assert_eq!(asks, [false, false, true, false, false]);
    }
}
