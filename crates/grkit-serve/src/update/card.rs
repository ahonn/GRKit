//! The card, from its root on Linux: the files of the running package, the
//! marks of an update, and the file operations that follow the rules of the
//! card (`super`).

use super::summary::CachedSummary;
use crate::directory;
use anyhow::{Context, Result};
use grkit_core::{
    card::{
        EFFECTS_FOLDER, PACKAGE_LIST, SLOT_GOOD, SLOT_REQUEST, SLOT_TRIES, SLOT_VERSION,
        STARTUP_FILE,
    },
    packaging::PackageList,
    release,
    runtime::update::{is_mark, Slot},
    Files,
};
use std::{
    fs,
    io::{Read, Write},
    path::{Path, PathBuf},
    sync::Mutex,
};

/// The error of a card whose package folder cannot be read yet, as soon
/// after power-on. It is not the same as a card without an update; the
/// client can try again.
#[derive(Debug)]
pub struct CardNotReady;

impl std::fmt::Display for CardNotReady {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("The card is not ready yet. Try again.")
    }
}

impl std::error::Error for CardNotReady {}

/// Whether `error` comes from a card that is not ready (`CardNotReady`).
pub fn card_not_ready(error: &anyhow::Error) -> bool {
    error.downcast_ref::<CardNotReady>().is_some()
}

/// The state of an update that has not started.
pub use grkit_protocol::update::JournalState;

/// Writes `bytes` over the file `path`, as the card cannot replace a file,
/// and reads them back.
pub(crate) fn write_checked(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    let mut file = fs::OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .open(path)?;
    file.write_all(bytes)?;
    file.sync_all()?;
    drop(file);
    let mut stored = Vec::with_capacity(bytes.len());
    fs::File::open(path)?
        .take(bytes.len() as u64 + 1)
        .read_to_end(&mut stored)?;
    if stored != bytes {
        return Err(std::io::Error::other("the file differs after the write"));
    }
    Ok(())
}

/// Looks up one name that no file of `directory` has, after a delete there:
/// on the camera, the lookup of the next new name in a folder can fail after
/// a delete, and Linux keeps that answer.
pub(crate) fn look_up_unused(directory: &Path) {
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |time| time.subsec_nanos() ^ time.as_secs() as u32);
    let _ = fs::metadata(directory.join(format!("{stamp:08X}.TMP")));
}

/// The card, from its root on Linux, the folder that runs, and the keys of
/// the releases that the card trusts.
pub struct Card {
    root: PathBuf,
    slot: Slot,
    keys: Vec<[u8; 32]>,
    pub(super) summary: Mutex<Option<CachedSummary>>,
}

impl Card {
    /// The card at `root`, which runs the folder `slot` and trusts the
    /// official releases.
    pub fn new(root: impl Into<PathBuf>, slot: Slot) -> Self {
        Self::with_keys(root, slot, release::OFFICIAL_KEYS.to_vec())
    }

    pub fn with_keys(root: impl Into<PathBuf>, slot: Slot, keys: Vec<[u8; 32]>) -> Self {
        Card {
            root: root.into(),
            slot,
            keys,
            summary: Mutex::new(None),
        }
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    /// The folder of the package that runs.
    pub fn slot(&self) -> Slot {
        self.slot
    }

    /// The keys of the releases that the card trusts.
    pub fn release_keys(&self) -> &[[u8; 32]] {
        &self.keys
    }

    pub(super) fn path(&self, card_path: &str) -> PathBuf {
        self.root.join(card_path)
    }

    /// The file of the running package that is at `path` in a package.
    pub(super) fn read_package(&self, path: &str) -> std::io::Result<Vec<u8>> {
        fs::read(self.path(&self.slot.path(path)))
    }

    /// Calls `visit` with each file of the running package and its path in a
    /// package: the files of its folder and of the folders there, one level
    /// down. A slot has no Looks: those are the ones of the base.
    pub(super) fn walk_package(
        &self,
        mut visit: impl FnMut(String, &directory::Entry) -> Result<()>,
    ) -> Result<()> {
        let folder = self.slot.folder();
        for entry in
            directory::read(&self.path(folder)).with_context(|| format!("Read {folder}"))?
        {
            let name = entry.file_name().to_string_lossy().into_owned();
            if entry.is_dir() {
                walk_folder(&entry.path(), |inner_name, inner| {
                    visit(
                        self.slot.package_path(&format!("{name}/{inner_name}")),
                        inner,
                    )
                })?;
            } else if self.slot == Slot::Base || !is_mark(&name.to_ascii_uppercase()) {
                visit(self.slot.package_path(&name), &entry)?;
            }
        }
        let looks = self.path(EFFECTS_FOLDER);
        if self.slot != Slot::Base && looks.exists() {
            walk_folder(&looks, |name, entry| {
                visit(format!("{EFFECTS_FOLDER}/{name}"), entry)
            })?;
        }
        Ok(())
    }

    /// The list of the running package: the modules of its own list, and the
    /// Looks of the list in the base.
    pub(super) fn package_list(&self) -> std::io::Result<Vec<u8>> {
        let list = self.read_package(PACKAGE_LIST)?;
        if self.slot == Slot::Base {
            return Ok(list);
        }
        let base = fs::read(self.path(PACKAGE_LIST)).unwrap_or_default();
        Ok(PackageList::parse(&list)
            .with_looks_of(&PackageList::parse(&base))
            .to_bytes())
    }

    /// The files of the running package with the startup script, at their
    /// paths in a package.
    pub(super) fn live_files(&self) -> Result<Files> {
        let mut files = Files::new();
        self.walk_package(|path, entry| {
            let bytes = if path == PACKAGE_LIST {
                self.package_list()?
            } else {
                fs::read(entry.path())?
            };
            files.insert(path, bytes);
            Ok(())
        })?;
        if let Ok(startup) = self.read_package(STARTUP_FILE) {
            files.insert(STARTUP_FILE.to_owned(), startup);
        }
        Ok(files)
    }

    /// Drops the names that the kernel keeps. The camera deletes and renames
    /// the marks of an update on its own side: Linux then keeps the names
    /// that it knew before, and a change of such a name fails.
    fn forget_names(&self) {
        // 2: free the cached names and file nodes, not file contents.
        let _ = fs::write("/proc/sys/vm/drop_caches", "2");
    }

    /// Forgets the kernel's names when one of `paths` answers with an error
    /// other than a missing file.
    pub(super) fn forget_deleted<'a>(&self, paths: impl IntoIterator<Item = &'a str>) {
        let stale = paths.into_iter().any(|path| {
            fs::symlink_metadata(self.path(path))
                .is_err_and(|error| error.kind() != std::io::ErrorKind::NotFound)
        });
        if stale {
            self.forget_names();
        }
    }

    /// Looks up `paths`, so that the card finds them after a delete in their
    /// folders. A path that does not exist is fine.
    pub(super) fn warm<'a>(&self, paths: impl IntoIterator<Item = &'a str>) {
        for path in paths {
            let _ = fs::symlink_metadata(self.path(path));
        }
    }

    /// Deletes the files in the folder `folder` and in its folders, and keeps
    /// the folders.
    pub(super) fn clear(&self, folder: &str) -> Result<()> {
        let path = self.path(folder);
        if !path.exists() {
            return Ok(());
        }
        let mut deleted = false;
        for entry in directory::read(&path)? {
            let card_path = format!("{folder}/{}", entry.file_name().to_string_lossy());
            if entry.is_dir() {
                self.clear(&card_path)?;
            } else {
                fs::remove_file(entry.path()).with_context(|| format!("Delete {card_path}"))?;
                deleted = true;
            }
        }
        if deleted {
            look_up_unused(&path);
            self.forget_summary();
        }
        Ok(())
    }

    /// The size of the files in the folder `folder` and in its folders.
    pub(super) fn size_of(&self, folder: &str) -> u64 {
        directory::read(&self.path(folder))
            .unwrap_or_default()
            .iter()
            .map(|entry| {
                if entry.is_dir() {
                    self.size_of(&format!("{folder}/{}", entry.file_name().to_string_lossy()))
                } else {
                    entry.metadata().map_or(0, |metadata| metadata.len())
                }
            })
            .sum()
    }

    /// Writes `bytes` to the card path `path`, then reads them back.
    pub(super) fn write_checked(&self, path: &str, bytes: &[u8]) -> Result<()> {
        let target = self.path(path);
        if let Some(parent) = target.parent() {
            fs::create_dir_all(parent).with_context(|| format!("Create the folder of {path}"))?;
        }
        self.forget_summary();
        write_checked(&target, bytes).with_context(|| format!("Write {path}"))
    }

    /// Reads the folder of the running package. Missing or an I/O error means
    /// the card is not ready yet; the client can retry. The listing reads to
    /// the end: the camera keeps the position of one that stops early
    /// (`crate::directory`).
    pub fn ensure_readable(&self) -> Result<()> {
        directory::read(&self.path(self.slot.folder()))
            .map(|_| ())
            .context(CardNotReady)
    }

    /// The slots that an update can go to: those that do not run.
    pub(super) fn other_slots(&self) -> impl Iterator<Item = Slot> + '_ {
        Slot::UPDATES.into_iter().filter(|slot| *slot != self.slot)
    }

    /// The marks in the folder of `slot`. The service never looks up a mark
    /// that the camera creates by its name (`super`): it reads the folder.
    pub(super) fn marks(&self, slot: Slot) -> Result<Vec<String>> {
        let entries = match directory::read(&self.path(slot.folder())) {
            Ok(entries) => entries,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
            Err(error) => return Err(error).context(CardNotReady),
        };
        Ok(entries
            .iter()
            .map(|entry| entry.file_name().to_string_lossy().to_ascii_uppercase())
            .filter(|name| is_mark(name))
            .collect())
    }

    /// The folder of the running package and the marks of the slots, for the
    /// diagnostics.
    pub fn slots(&self) -> serde_json::Value {
        serde_json::json!({
            "running": self.slot.folder(),
            "marks": Slot::UPDATES.map(|slot| self.marks(slot).unwrap_or_default()),
        })
    }

    /// Deletes the marks `marks` of `slot`, in this order, and returns
    /// whether the slot had one of them.
    pub(super) fn delete_marks(&self, slot: Slot, marks: &[&str]) -> Result<bool> {
        let held = self.marks(slot)?;
        let mut deleted = false;
        for mark in marks.iter().filter(|mark| held.iter().any(|m| m == *mark)) {
            let path = format!("{}/{mark}", slot.folder());
            fs::remove_file(self.path(&path))
                .or_else(|_| {
                    self.forget_names();
                    fs::remove_file(self.path(&path))
                })
                .with_context(|| format!("Delete {path}"))?;
            deleted = true;
        }
        if deleted {
            look_up_unused(&self.path(slot.folder()));
        }
        Ok(deleted)
    }

    /// The state of an update that has not started. An error means that the
    /// card cannot be read.
    pub fn state(&self) -> Result<JournalState> {
        self.ensure_readable()?;
        let mut state = JournalState::None;
        for slot in self.other_slots() {
            let marks = self.marks(slot)?;
            if marks.iter().any(|mark| mark == SLOT_TRIES[0]) {
                return Ok(JournalState::Confirmed);
            }
            if marks.iter().any(|mark| mark == SLOT_REQUEST) {
                state = JournalState::Waiting;
            }
        }
        Ok(state)
    }

    /// Whether the card has an update that started and did not install: the
    /// camera then ran the software before it again.
    pub(super) fn update_failed(&self) -> Result<bool> {
        for slot in self.other_slots() {
            let marks = self.marks(slot)?;
            if marks
                .iter()
                .any(|mark| SLOT_TRIES[1..].contains(&mark.as_str()))
                && !marks.iter().any(|mark| mark == SLOT_GOOD)
            {
                return Ok(true);
            }
        }
        Ok(false)
    }

    /// Removes an update that has not started, and returns whether there was
    /// one. Its files stay in the slot until the next update.
    pub fn cancel(&self) -> Result<bool> {
        self.ensure_readable()?;
        let mut had = false;
        for slot in self.other_slots() {
            had |= self.delete_marks(slot, &[SLOT_TRIES[0], SLOT_REQUEST])?;
            self.delete_marks(slot, &[SLOT_VERSION])?;
        }
        Ok(had)
    }

    /// Whether the card holds a release that one of its keys signed: the
    /// statement verifies, the card has each runtime file of the statement
    /// with its hash, and each module of the card is a module of the
    /// statement. Then the software of the card is known even though no
    /// request of the service put it there.
    pub(super) fn holds_signed_release(&self, live: &Files) -> bool {
        let Ok(statement) = crate::trust::installed_release(&self.root, self.slot, &self.keys)
        else {
            return false;
        };
        let modules = format!("{}/", grkit_core::card::MODULES_FOLDER);
        statement.runtime.iter().all(|(path, hash)| {
            live.get(path)
                .is_some_and(|bytes| grkit_core::packaging::sha256(bytes) == *hash)
        }) && live.iter().all(|(path, bytes)| {
            path.strip_prefix(&modules).is_none_or(|name| {
                statement.modules.get(name) == Some(&grkit_core::packaging::sha256(bytes))
            })
        })
    }
}

/// Calls `visit` with each file of the folder `folder` and its name.
fn walk_folder(
    folder: &Path,
    mut visit: impl FnMut(String, &directory::Entry) -> Result<()>,
) -> Result<()> {
    for entry in directory::read(folder)? {
        if entry.is_file() {
            visit(entry.file_name().to_string_lossy().into_owned(), &entry)?;
        }
    }
    Ok(())
}
