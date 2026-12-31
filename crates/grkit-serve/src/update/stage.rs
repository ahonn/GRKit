//! Staging an update: check the package, write its files to a slot that does
//! not run, and mark the slot.

use super::{
    card::{Card, JournalState},
    record::{
        Record, SoftwareContext, SoftwareIdentity, SoftwarePhase, SoftwareRequest, SoftwareStatus,
        STAGING_FAILED,
    },
    summary::version_of,
    CardNotReady,
};
use anyhow::{bail, ensure, Context, Result};
use grkit_core::{
    card::{
        LEGACY_UPDATE_FOLDER, PACKAGE_LIST, SLOT_GOOD, SLOT_REQUEST, SLOT_TRIES, SLOT_VERSION,
        START_FILE, UPDATE_RECORD,
    },
    packaging::{in_effect_inbox, package_owned, PackageList},
    release,
    runtime::update::in_slot,
    Files,
};
use serde_json::{json, Value};

/// The largest package that the service takes. A release package has about
/// 5 MB; the service keeps the package and its entries in memory while it
/// checks them.
pub const MAX_PACKAGE: usize = 16 * 1024 * 1024;
/// The free space that the card keeps after an update.
const SPARE_BYTES: u64 = 4 * 1024 * 1024;
/// The size of the usual cluster of a large card: a file takes whole
/// clusters.
const CLUSTER_BYTES: u64 = 128 * 1024;

/// The card has no room for an update: it needs `bytes_needed` more free
/// bytes. The service answers it as `card_full` with the count.
#[derive(Debug, PartialEq, Eq)]
pub struct CardFull {
    pub bytes_needed: u64,
}

impl std::fmt::Display for CardFull {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "The card needs {} more bytes for the update",
            self.bytes_needed
        )
    }
}

impl std::error::Error for CardFull {}

/// What the service knows of the camera: the model and the firmware version
/// that the camera's own HTTP API gives, and the free space of the card.
pub struct Device {
    pub model: String,
    pub firmware: String,
    pub free_bytes: Option<u64>,
    pub serial_number: Option<String>,
}

/// Checks the package `zip` for `device`, writes its files to a slot that
/// does not run, and marks it. Returns what the update does.
pub fn stage(card: &Card, zip: &[u8], device: &Device) -> Result<Value> {
    stage_inner(card, zip, device, None)
}

pub fn stage_request(
    card: &Card,
    zip: &[u8],
    device: &Device,
    context: &SoftwareContext,
) -> Result<SoftwareRequest> {
    ensure!(context.valid(), "Invalid software request context");
    ensure!(
        card.state()? == JournalState::None,
        "A software request is already pending"
    );
    if let Some(previous) = card.software_request()? {
        ensure!(
            previous.status != SoftwareStatus::Running,
            "Recover the previous software request before writing"
        );
    }
    if let Err(error) = stage_inner(card, zip, device, Some(context)) {
        fail_unstaged(card, &context.request_id);
        return Err(error);
    }
    card.software_request()?
        .context("The software request was not retained")
}

/// A request whose mark never reached the card did not wait for a
/// confirmation: record its own failure, so that it does not read as one
/// that left the card.
pub(super) fn fail_unstaged(card: &Card, request_id: &str) {
    if card.state().ok() != Some(JournalState::None) {
        return;
    }
    let Ok(Some(mut request)) = card
        .read_record()
        .map(|record| record.and_then(|r| r.request))
    else {
        return;
    };
    if request.request_id.eq_ignore_ascii_case(request_id)
        && request.status == SoftwareStatus::Running
    {
        request.status = SoftwareStatus::Failed;
        request.phase = SoftwarePhase::Completed;
        request.cancellable = false;
        request.error = Some(STAGING_FAILED.into());
        let _ = card.append_request(request);
    }
}

fn stage_inner(
    card: &Card,
    zip: &[u8],
    device: &Device,
    context: Option<&SoftwareContext>,
) -> Result<Value> {
    ensure!(zip.len() <= MAX_PACKAGE, "The package is too large");
    let (update, files) =
        release::verify_update(zip, card.release_keys()).context("Check the package")?;
    check_camera(&update.statement, device)?;
    // The files of a slot: the update keeps the ModeSet files of the package
    // off the card, as SD scripts are on. An update carries no Looks: the
    // phone manages them on their own, and they stay in the base with the
    // list that names them. After the install, the new service gives the
    // official Looks of an earlier release the colors of its own
    // (`resources::looks::upgrade`).
    let files: Files = files
        .into_iter()
        .filter(|(path, _)| in_slot(path))
        .collect();
    // The startup script of the card runs the loader of a slot. A release
    // before the slots has none.
    ensure!(
        files.contains_key(START_FILE),
        "The package is of a release before 1.7.5, which only a computer can install"
    );
    let live = card.live_files().context(CardNotReady)?;
    // The running package after the update, as `Card::live_files` reads it.
    let mut new = files.clone();
    if let Some(list) = new.get_mut(PACKAGE_LIST) {
        let card_list = live
            .get(PACKAGE_LIST)
            .map(|bytes| PackageList::parse(bytes))
            .unwrap_or_default();
        *list = PackageList::parse(list)
            .with_looks_of(&card_list)
            .to_bytes();
    }
    let (installs, removes) = changes(&live, &new);
    let unchanged = installs + removes == 0;
    let request = context.map(|context| SoftwareRequest {
        request_id: context.request_id.to_ascii_lowercase(),
        boot_id: context.boot_id.clone(),
        card_id: context.card_id.clone(),
        status: if unchanged {
            SoftwareStatus::Succeeded
        } else {
            SoftwareStatus::Running
        },
        phase: if unchanged {
            SoftwarePhase::Completed
        } else {
            SoftwarePhase::AwaitingConfirmation
        },
        cancellable: !unchanged,
        // The card after the update: the new package and the Looks it keeps.
        expected: SoftwareIdentity::of(
            new.iter()
                .chain(live.iter().filter(|(path, _)| in_effect_inbox(path))),
        ),
        before: SoftwareIdentity::of(&live),
        package_sha256: grkit_core::packaging::sha256(zip),
        error: None,
    });
    let record = Record {
        request: request.clone(),
    }
    .to_bytes()?;
    let summary = |state: JournalState, bytes: u64| {
        json!({
            "state": state,
            "camera": update.statement.camera.id,
            "version": update.statement.version,
            "modules": update.modules,
            "effects": update.effect_ids.len(),
            "install": installs,
            "remove": removes,
            "bytes": bytes,
        })
    };
    if unchanged {
        // A new update replaces an update that has not been installed.
        card.cancel()?;
        // The request ends at once: its record replaces the last one, so
        // that repeated updates without a change never fill the record.
        if request.is_some() {
            card.write_checked(UPDATE_RECORD, &record)?;
        }
        return Ok(summary(JournalState::None, 0));
    }
    // A slot whose update installed is the last choice (`Slot`).
    let mut good = Vec::new();
    for slot in card.other_slots() {
        if card.marks(slot)?.iter().any(|mark| mark == SLOT_GOOD) {
            good.push(slot);
        }
    }
    let target = card.slot().update_target(|slot| good.contains(&slot));
    let staged: Vec<(String, &Vec<u8>)> = files
        .iter()
        .map(|(path, bytes)| (target.path(path), bytes))
        .collect();
    let bytes: u64 = staged.iter().map(|(_, data)| data.len() as u64).sum();
    if let Some(free) = device.free_bytes {
        let needed = SPARE_BYTES
            + staged
                .iter()
                .map(|(_, data)| (data.len() as u64).next_multiple_of(CLUSTER_BYTES))
                .sum::<u64>();
        let freed = card.size_of(target.folder()) + card.size_of(LEGACY_UPDATE_FOLDER);
        if free + freed < needed {
            return Err(CardFull {
                bytes_needed: needed - free - freed,
            }
            .into());
        }
    }
    let mark = |name: &str| format!("{}/{name}", target.folder());
    let (request_mark, version_mark) = (mark(SLOT_REQUEST), mark(SLOT_VERSION));
    card.forget_deleted([request_mark.as_str(), &version_mark]);
    card.warm(staged.iter().map(|(path, _)| path.as_str()).chain([
        request_mark.as_str(),
        &version_mark,
        UPDATE_RECORD,
    ]));
    // No start can choose the slot before a file of it changes: first the
    // marks of an update that has not started, then those of one that did.
    for slot in card.other_slots() {
        card.delete_marks(slot, &[SLOT_REQUEST, SLOT_VERSION])?;
        card.delete_marks(slot, &SLOT_TRIES)?;
    }
    card.delete_marks(target, &[SLOT_GOOD])?;
    card.clear(target.folder())?;
    card.clear_legacy()?;
    for (path, data) in &staged {
        card.write_checked(path, data)?;
    }
    // The record of the request is on the card before the camera can see the
    // update.
    card.write_checked(UPDATE_RECORD, &record)?;
    // The camera asks for the confirmation as soon as it sees the request: it
    // is the last file. The camera then reads the version.
    card.write_checked(
        &version_mark,
        &version_digits(version_of(&files).as_deref()),
    )?;
    // It is empty: the camera renames it, and on exFAT a moved file with data
    // has a flag that a computer reports.
    card.write_checked(&request_mark, b"")?;
    ensure!(
        card.state()? == JournalState::Waiting,
        "The request is not on the card"
    );
    Ok(summary(JournalState::Waiting, bytes))
}

/// Checks that the release `statement` is for the camera of `device`, and
/// that it signs the firmware of the camera: the runtime of the release
/// does not load on another firmware.
fn check_camera(statement: &release::Statement, device: &Device) -> Result<()> {
    let Some(camera) = grkit_core::camera::of_api_model(&device.model) else {
        bail!("GRKit does not support the {}", device.model);
    };
    ensure!(
        statement.camera == camera,
        "The package is for the {}, not the {}",
        statement.camera.name,
        camera.name
    );
    let monochrome = camera.is_monochrome(&device.model);
    ensure!(
        camera
            .shown_versions(monochrome, &statement.firmware)
            .contains(&device.firmware.as_str()),
        "The package does not support firmware {} of the {}",
        device.firmware,
        device.model.strip_prefix("RICOH ").unwrap_or(&device.model)
    );
    Ok(())
}

/// The number of package files that differ between the running package,
/// `live`, and `new`, and of those that `new` does not have.
fn changes(live: &Files, new: &Files) -> (usize, usize) {
    let installs = new
        .iter()
        .filter(|(path, bytes)| live.get(*path) != Some(*bytes))
        .count();
    let removes = live
        .keys()
        .filter(|path| !new.contains_key(*path) && package_owned(path) && !in_effect_inbox(path))
        .count();
    (installs, removes)
}

/// `SLOT_VERSION` of `version`: six digits, or zeros.
pub(super) fn version_digits(version: Option<&str>) -> Vec<u8> {
    let parts: Option<Vec<u32>> = version
        .map(|version| version.split('.').map(|part| part.parse().ok()).collect())
        .and_then(|parts: Option<Vec<u32>>| parts);
    match parts.as_deref() {
        Some([major, minor, patch]) if [major, minor, patch].iter().all(|part| **part < 100) => {
            format!("{major:02}{minor:02}{patch:02}").into_bytes()
        }
        _ => b"000000".to_vec(),
    }
}
