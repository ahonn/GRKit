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
//! creates, removes, and renames nothing (`crate::update`).
use super::{covers::Official, folder, write_checked, RequestContext, Session};
use crate::looks::{self, LookFile};
use grkit_core::{cover::Scheme, effects, packaging};
use std::collections::{BTreeMap, BTreeSet};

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
        return false;
    }
    // The update that waits replaces the software at the next start: the
    // Looks wait for it.
    let card = crate::update::Card::with_keys(root, context.release_keys.to_vec());
    if card.software_waits() {
        return false;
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
        return false;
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
        let path = folder(root, upgrade.stored).join(&upgrade.file.file);
        if write_checked(&path, &bytes) {
            replaced.entry(upgrade.file.id.clone()).or_insert(bytes);
        }
    }
    session.covers.upgraded(root, &replaced);
    !replaced.is_empty()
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
