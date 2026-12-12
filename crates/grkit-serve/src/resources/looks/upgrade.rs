//! The official Looks of an earlier release. An update over Wi-Fi carries no
//! Looks (`update::stage`), so the card keeps the official files of the
//! release that it had, whose bodies can differ from the bodies of this
//! release. Once in a session, the service gives each such file the body of
//! this release (`Official::file`), with its name and its cover. The camera
//! loads the new file at its next start, as after a change of the phone.
//!
//! A file changes only when `effects/history.json` lists its body as a body
//! that the Look had in a release, and only when the statement of the card
//! names the official files of this build. A file that a person made with
//! an official ID, and the card of a development build, stay as they are.
//! The service writes each file over itself, as `put_content` does, and
//! removes and renames nothing (`crate::update`). Before it writes a file,
//! it writes the file and its name to `LOOKS.NEW` in the data folder. A
//! power loss or a failed write leaves a cut file, or no file: the camera
//! frees the file before it writes it again. The service then writes the
//! file from that record, at once after a failed write, else in the next
//! session. Between writes the record is `PENDING_DONE`: the service deletes
//! no file, and the card does not cut a file that a write leaves empty. A
//! new name or content of a Look uses the same record (`rewrite`), with
//! the old file: a Look that a write cut gets its old file again.
use super::{covers::Official, folder, write_checked, RequestContext, Session};
use crate::looks::{self, LookFile};
use grkit_core::{card::DATA_FOLDER_PATH, cover::Scheme, effects, packaging};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::{Path, PathBuf},
};

/// The record of the file that `run` writes, in the data folder.
const PENDING_FILE: &str = "LOOKS.NEW";
/// The start of a record, before the folder (1 in `GRKIT/STORED`), the length
/// of the file name, the file name, and the file.
const PENDING_MAGIC: &[u8; 8] = b"GRKLOOK1";
/// The record after its file is written.
const PENDING_DONE: &[u8; 8] = b"GRKLOOK0";

/// Give each official Look of an earlier release on the card the body of
/// this release. `camera` holds the files of `GRKIT/EFFECTS`, with their
/// bytes; the camera does not list those in `left_out`. True when a file
/// changed: the caller then reads the card again.
pub(super) fn run(
    context: &RequestContext<'_>,
    camera: &[LookFile],
    left_out: &BTreeSet<String>,
    session: &mut Session,
) -> bool {
    let root = context.root;
    // A record that is not done stays for the next session: a new record
    // must not take its place.
    let Some(finished) = finish_pending(root) else {
        return false;
    };
    // An official ID with another body (`Official::source`).
    let mut candidates: Vec<(LookFile, bool)> = camera
        .iter()
        .filter(|file| session.source(file) == "unknown")
        .map(|file| (file.clone(), false))
        .collect();
    for (file, source) in session.stored_files(root).unwrap_or_default() {
        if source != "unknown" {
            continue;
        }
        let path = looks::stored(root).join(&file.file);
        if let Some(bytes) = looks::read_grf(&path)
            .ok()
            .filter(|bytes| packaging::sha256(bytes) == file.content_hash)
        {
            candidates.push((LookFile { bytes, ..file }, true));
        }
    }
    if candidates.is_empty() {
        return finished;
    }
    // The update that waits replaces the software at the next start: the
    // Looks wait for it.
    let card = crate::update::Card::with_keys(root, context.slot, context.release_keys.to_vec());
    if card.software_waits() {
        return finished;
    }
    let official = &session.covers.official;
    let history = official.history();
    let mut upgrades: Vec<Upgrade> = candidates
        .into_iter()
        .filter_map(|(file, stored)| {
            let current = official.file(&file.id)?;
            let body = effects::body_hash(&file.bytes).ok()?;
            let known = history
                .get(&file.id)
                .is_some_and(|bodies| bodies.contains(&body));
            let (_, icon) = effects::decode(&file.bytes).ok()?;
            (known && effects::body_hash(&current).ok()? != body).then_some(Upgrade {
                file,
                stored,
                current,
                icon,
                imported: false,
            })
        })
        .collect();
    if upgrades.is_empty() {
        return finished;
    }
    // The icon stays when it draws the cover of the import or a variant of
    // the statement cover. Else it is the default cover of an earlier
    // release, and the Look gets the statement cover in the scheme of the
    // card. Drawing the covers for the scheme costs time, so only then.
    let mut redraw = false;
    for upgrade in &mut upgrades {
        let id = &upgrade.file.id;
        upgrade.imported = session.covers.import_draws(root, id, &upgrade.icon);
        let official = &session.covers.official;
        redraw |= !upgrade.imported
            && official.variant_of_icon(id, &upgrade.icon).is_none()
            && official.cover(id).is_some();
    }
    let scheme = redraw.then(|| {
        let sources: Vec<(&LookFile, &str)> = camera
            .iter()
            .filter(|file| !left_out.contains(&file.file.to_ascii_uppercase()))
            .map(|file| (file, session.source(file)))
            .collect();
        let upgraded: Vec<&LookFile> = upgrades.iter().map(|upgrade| &upgrade.file).collect();
        session.covers.scheme_after(root, &sources, &upgraded)
    });
    let mut replaced = BTreeMap::new();
    for upgrade in &upgrades {
        let Some(bytes) = upgrade.encode(&session.covers.official, scheme) else {
            continue;
        };
        if upgrade.stored {
            session.forget(&upgrade.file.id);
        }
        match write_recorded(root, upgrade.stored, &upgrade.file.file, &bytes, &bytes) {
            Written::Yes => {
                replaced.entry(upgrade.file.id.clone()).or_insert(bytes);
            }
            Written::No => {}
            // The record keeps the file for the next session.
            Written::Pending => break,
        }
    }
    session.covers.upgraded(root, &replaced);
    finished || !replaced.is_empty()
}

fn pending_path(root: &Path) -> PathBuf {
    root.join(DATA_FOLDER_PATH).join(PENDING_FILE)
}

fn pending_record(stored: bool, name: &str, bytes: &[u8]) -> Vec<u8> {
    let mut record = PENDING_MAGIC.to_vec();
    record.push(u8::from(stored));
    record.push(name.len() as u8);
    record.extend_from_slice(name.as_bytes());
    record.extend_from_slice(bytes);
    record
}

/// How `write_recorded` ended.
#[derive(PartialEq)]
enum Written {
    /// The card holds the new file.
    Yes,
    /// The file did not change, or it has the file of the record again.
    No,
    /// The write cut the file, and the record that restores it stays.
    Pending,
}

/// Write `bytes` over the file `name` with a record of `restore` first
/// (`finish_pending`). A failed write can cut the file: the service then
/// writes `restore` from the record at once, or in the next session.
fn write_recorded(root: &Path, stored: bool, name: &str, bytes: &[u8], restore: &[u8]) -> Written {
    let pending = pending_path(root);
    // Without the record, a power loss could cut the file for good.
    if finish_pending(root).is_none()
        || !write_checked(&pending, &pending_record(stored, name, restore))
    {
        return Written::No;
    }
    if write_checked(&folder(root, stored).join(name), bytes) {
        write_checked(&pending, PENDING_DONE);
        return Written::Yes;
    }
    match finish_pending(root) {
        Some(true) if restore == bytes => Written::Yes,
        Some(_) => Written::No,
        None => Written::Pending,
    }
}

/// Write new content over the file `name` of a Look whose file is `old`.
/// True when the card holds `bytes`. A write that cut the file gives the
/// Look its old file again, at once or in the next session.
pub(super) fn rewrite(root: &Path, stored: bool, name: &str, old: &[u8], bytes: &[u8]) -> bool {
    write_recorded(root, stored, name, bytes, old) == Written::Yes
}

/// Write the file of the record that a power loss or a failed write cut or
/// freed, and mark the record done. A file that reads as a Look stays: the
/// write ended, or it never started. The first read of the Looks after a
/// power loss finishes the record, so the file of a Look that a person
/// removed later does not come back. Some(true) when a file changed; None
/// when the record is not done, because the card did not take the file: it
/// stays for the next session, and no other record may take its place.
fn finish_pending(root: &Path) -> Option<bool> {
    let pending = pending_path(root);
    let record = match fs::read(&pending) {
        Ok(record) => record,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Some(false),
        Err(_) => return None,
    };
    if record == PENDING_DONE {
        return Some(false);
    }
    let mut written = false;
    if let Some((stored, name, bytes)) = parse_pending(&record) {
        let path = folder(root, stored).join(name);
        let cut = match fs::symlink_metadata(&path) {
            Err(error) => error.kind() == std::io::ErrorKind::NotFound,
            Ok(meta) => {
                meta.is_file()
                    && looks::read_grf(&path)
                        .and_then(|file| effects::decode(&file))
                        .is_err()
            }
        };
        if cut && !write_checked(&path, bytes) {
            return None;
        }
        written = cut;
    }
    write_checked(&pending, PENDING_DONE);
    Some(written)
}

/// The folder, the file name and the file of a record: a name that the scan
/// takes (`looks::scan`), never a path.
fn parse_pending(record: &[u8]) -> Option<(bool, &str, &[u8])> {
    let rest = record.strip_prefix(PENDING_MAGIC.as_slice())?;
    let (&[stored, length], rest) = rest.split_first_chunk::<2>()?;
    let stored = match stored {
        0 => false,
        1 => true,
        _ => return None,
    };
    let (name, bytes) = rest.split_at_checked(usize::from(length))?;
    let name = std::str::from_utf8(name).ok()?;
    (effects::valid_filename(name) && effects::decode(bytes).is_ok())
        .then_some((stored, name, bytes))
}

/// An official Look of an earlier release that gets the body of this one.
struct Upgrade {
    /// The file on the card, with its bytes.
    file: LookFile,
    /// The file is in `GRKIT/STORED`.
    stored: bool,
    /// The official file of this build.
    current: Vec<u8>,
    /// The icon of `file`.
    icon: Vec<u8>,
    /// The cover of the import of the Look draws `icon`.
    imported: bool,
}

impl Upgrade {
    /// The file of this release with the name of the old file, and its icon
    /// or the statement cover in `scheme` (`run`). None when the new file
    /// would not be an official Look that the service can show.
    fn encode(&self, official: &Official, scheme: Option<Scheme>) -> Option<Vec<u8>> {
        let id = &self.file.id;
        let (mut effect, official_icon) = effects::decode(&self.current).ok()?;
        effect.name = effects::decode(&self.file.bytes).ok()?.0.name;
        let icon = if self.imported || official.variant_of_icon(id, &self.icon).is_some() {
            self.icon.clone()
        } else {
            match (official.cover(id), scheme) {
                (Some(statement), Some(scheme)) => {
                    scheme.cover(statement, effect.monochrome()).pixels().ok()?
                }
                // Without a statement cover, the icon of the official file.
                _ => official_icon,
            }
        };
        let bytes = effect.encode(&icon).ok()?;
        official
            .verified(id, &bytes, &icon, self.imported)
            .then_some(bytes)
    }
}
