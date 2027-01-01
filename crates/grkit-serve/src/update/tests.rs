// The tests read the host file system, not the camera card.
#![allow(clippy::disallowed_methods)]

use super::{
    card::JournalState,
    stage::{fail_unstaged, version_digits},
    *,
};
use grkit_core::{
    camera,
    card::{
        LEGACY_BACKUP_FOLDER, LEGACY_UPDATE_FOLDER, PACKAGE_LIST, SCAN_FILE, SLOT_GOOD,
        SLOT_REQUEST, SLOT_TRIES, SLOT_VERSION, STARTUP_FILE, START_FILE, UPDATE_RECORD,
    },
    packaging, release,
    runtime::update::Slot,
    testing,
};
use std::{fs, io::Write};

/// A package with `effects`, which the key of the tests signed. An
/// update carries no Looks, so each effect set gets its own version: the
/// runtime is what an update changes.
fn package(effects: &[&str]) -> Vec<u8> {
    let version = match effects.first().copied() {
        Some("second" | "other-effect") => "1.7.1",
        Some("third") => "1.7.2",
        Some("fourth") => "1.7.3",
        _ => "1.7.0",
    };
    testing::signed_package(&camera::GR3, version, effects)
}

fn gr3() -> Device {
    Device {
        model: "RICOH GR III".into(),
        firmware: "2.21".into(),
        free_bytes: Some(1 << 30),
        serial_number: Some("test-camera".into()),
    }
}

/// A card with the package `zip` on it, as a copy of `SD_ROOT` puts it.
fn card_with(zip: &[u8]) -> (tempfile::TempDir, Card) {
    let dir = tempfile::tempdir().unwrap();
    for (path, bytes) in packaging::card_files(zip).unwrap() {
        let target = dir.path().join(&path);
        fs::create_dir_all(target.parent().unwrap()).unwrap();
        fs::write(target, bytes).unwrap();
    }
    let card = test_card(dir.path());
    (dir, card)
}

/// The card at `root`, which trusts the key of the tests.
fn test_card(root: &std::path::Path) -> Card {
    card_running(root, Slot::Base)
}

/// The card at `root` while it runs the folder `slot`.
fn card_running(root: &std::path::Path, slot: Slot) -> Card {
    Card::with_keys(root, slot, vec![testing::release_key()])
}

/// The marks of the slots A and B.
fn marks(card: &Card) -> [Vec<String>; 2] {
    Slot::UPDATES.map(|slot| card.marks(slot).unwrap())
}

fn rename_mark(card: &Card, slot: Slot, from: &str, to: &str) {
    let path = |mark: &str| card.path(&format!("{}/{mark}", slot.folder()));
    fs::rename(path(from), path(to)).unwrap();
}

/// Confirms the update that waits in `slot`, as the camera does.
fn confirm(card: &Card, slot: Slot) {
    rename_mark(card, slot, SLOT_REQUEST, SLOT_TRIES[0]);
}

/// The next start runs the confirmed update in `slot`, which installs
/// (`grkit_core::runtime::update`).
fn install(card: &Card, slot: Slot) -> Card {
    rename_mark(card, slot, SLOT_TRIES[0], SLOT_GOOD);
    let other = slot.update_target(|_| false);
    let _ = fs::remove_file(card.path(&format!("{}/{SLOT_GOOD}", other.folder())));
    card_running(card.root(), slot)
}

fn remove_request(card: &Card, slot: Slot) {
    fs::remove_file(card.path(&format!("{}/{SLOT_REQUEST}", slot.folder()))).unwrap();
}

/// Changes the card file `path` on a computer.
fn change(card: &Card, path: &str) {
    let mut bytes = fs::read(card.path(path)).unwrap();
    bytes.extend_from_slice(b"\n");
    fs::write(card.path(path), bytes).unwrap();
}

fn read(card: &Card, path: &str) -> Option<Vec<u8>> {
    fs::read(card.path(path)).ok()
}

fn request_context() -> SoftwareContext {
    SoftwareContext {
        request_id: "550e8400-e29b-41d4-a716-446655440000".into(),
        boot_id: "service-boot".into(),
        card_id: "card-identity".into(),
    }
}

#[test]
fn request_survives_restart_and_success_requires_installed_hashes() {
    let (dir, card) = card_with(&package(&["first"]));
    let next = package(&["second"]); // Deliberately the same version.
    let request = stage_request(&card, &next, &gr3(), &request_context()).unwrap();
    assert_eq!(request.status, SoftwareStatus::Running);
    assert_eq!(request.phase, SoftwarePhase::AwaitingConfirmation);
    assert!(request.cancellable);
    assert_ne!(request.expected, request.before);
    assert_eq!(request.package_sha256, grkit_core::packaging::sha256(&next));
    assert_eq!(
        test_card(dir.path())
            .software_request()
            .unwrap()
            .unwrap()
            .request_id,
        request.request_id
    );
    confirm(&card, Slot::A);
    assert_eq!(
        card.software_request().unwrap().unwrap().phase,
        SoftwarePhase::AwaitingRestart
    );
    let card = install(&card, Slot::A);
    let complete = card.software_request().unwrap().unwrap();
    assert_eq!(complete.status, SoftwareStatus::Succeeded);
    assert_eq!(
        complete.expected,
        SoftwareIdentity::of(&card.live_files().unwrap())
    );
    assert_eq!(
        card_running(dir.path(), Slot::A)
            .software_request()
            .unwrap()
            .unwrap(),
        complete
    );
    // The phone reads the files at their paths in a package.
    assert!(complete
        .expected
        .content_hashes
        .keys()
        .all(|path| path == STARTUP_FILE || path.starts_with("SCRIPT/GRKIT/")));
}

/// The service of releases 1.7.0 to 1.7.4 does not know START.TTL, a file
/// of the package of later releases: an update that it asked for succeeds
/// without it.
#[test]
fn an_update_that_an_earlier_release_asked_for_succeeds() {
    let (_dir, card) = card_with(&package(&["first"]));
    let mut request =
        stage_request(&card, &package(&["second"]), &gr3(), &request_context()).unwrap();
    for identity in [&mut request.expected, &mut request.before] {
        assert!(identity.content_hashes.remove(START_FILE).is_some());
        identity.digest = packaging::sha256(&serde_json::to_vec(&identity.content_hashes).unwrap());
    }
    card.append_request(request).unwrap();
    confirm(&card, Slot::A);
    let card = install(&card, Slot::A);
    let complete = card.software_request().unwrap().unwrap();
    assert_eq!(complete.status, SoftwareStatus::Succeeded);
}

#[test]
fn an_update_of_the_same_version_removes_a_module() {
    let (_dir, card) = card_with(&testing::signed_package(&camera::GR3, "1.7.0", &["first"]));
    let runtimes = testing::release_runtimes(&camera::GR3, "1.7.0");
    let modules = testing::official_modules();
    let statement = release::Statement::of_release(&runtimes, &modules, &camera::GR3)
        .unwrap()
        .to_bytes()
        .unwrap();
    let signature = release::SigningKey::from_hex(testing::RELEASE_SEED)
        .unwrap()
        .sign(&statement);
    let kept = modules
        .into_iter()
        .map(|bytes| {
            let id = grkit_core::grm::Module::decode(&bytes).unwrap().id;
            (format!("{id}.GRM"), bytes)
        })
        // GR III has no Flash module of GR IV, which its statement does not
        // sign.
        .filter(|(name, _)| name != "GLOW.GRM" && name != "FLASH.GRM")
        .collect();
    let runtime = release::package_runtime_files(&runtimes, &camera::GR3).unwrap();
    let zip = release::assemble_update(&statement, &signature, &runtime, &kept).unwrap();
    stage_request(&card, &zip, &gr3(), &request_context()).unwrap();
    confirm(&card, Slot::A);
    let card = install(&card, Slot::A);
    assert_eq!(
        card.software_request().unwrap().unwrap().status,
        SoftwareStatus::Succeeded
    );
    let files = card.live_files().unwrap();
    assert!(!files.keys().any(|path| path.ends_with("/GLOW.GRM")));
    assert!(files.keys().any(|path| path.ends_with("/GRAIN.GRM")));
}

#[test]
fn a_request_whose_mark_was_not_written_fails_as_unstaged() {
    let (_dir, card) = card_with(&package(&["first"]));
    let request = stage_request(&card, &package(&["second"]), &gr3(), &request_context()).unwrap();
    // As when the write of the mark failed after the record.
    remove_request(&card, Slot::A);
    fail_unstaged(&card, &request.request_id);
    let failed = card.software_request().unwrap().unwrap();
    assert_eq!(failed.status, SoftwareStatus::Failed);
    assert_eq!(failed.error.as_deref(), Some(STAGING_FAILED));
    let mut next = request_context();
    next.request_id = "650e8400-e29b-41d4-a716-446655440000".into();
    stage_request(&card, &package(&["second"]), &gr3(), &next).unwrap();
    assert_eq!(card.state().unwrap(), JournalState::Waiting);
}

#[test]
fn cancellation_is_targeted_durable_and_cannot_remove_a_confirmed_update() {
    let (dir, card) = card_with(&package(&["first"]));
    let ctx = request_context();
    stage_request(&card, &package(&["second"]), &gr3(), &ctx).unwrap();
    assert!(card
        .cancel_software_request("650e8400-e29b-41d4-a716-446655440000")
        .is_err());
    assert_eq!(card.state().unwrap(), JournalState::Waiting);
    confirm(&card, Slot::A);
    assert!(card.cancel_software_request(&ctx.request_id).is_err());
    assert_eq!(card.state().unwrap(), JournalState::Confirmed);
    rename_mark(&card, Slot::A, SLOT_TRIES[0], SLOT_REQUEST);
    let cancelled = card.cancel_software_request(&ctx.request_id).unwrap();
    assert_eq!(cancelled.status, SoftwareStatus::Cancelled);
    assert_eq!(card.state().unwrap(), JournalState::None);
    assert_eq!(
        test_card(dir.path()).software_request().unwrap().unwrap(),
        cancelled
    );
    assert_eq!(
        card.cancel_software_request(&ctx.request_id).unwrap(),
        cancelled
    );
    // A card changed on a computer: its signed release ends the request,
    // and other software keeps the request that waits.
    let mut next = request_context();
    next.request_id = "650e8400-e29b-41d4-a716-446655440000".into();
    stage_request(&card, &package(&["third"]), &gr3(), &next).unwrap();
    let scan = read(&card, SCAN_FILE).unwrap();
    change(&card, SCAN_FILE);
    assert!(card.cancel_software_request(&next.request_id).is_err());
    assert_eq!(card.state().unwrap(), JournalState::Waiting);
    fs::write(card.path(SCAN_FILE), scan).unwrap();
    change(&card, PACKAGE_LIST);
    let replaced = card.cancel_software_request(&next.request_id).unwrap();
    assert_eq!(replaced.status, SoftwareStatus::Failed);
    assert_eq!(replaced.error.as_deref(), Some(SOFTWARE_REPLACED));
    assert_eq!(card.state().unwrap(), JournalState::None);
}

#[test]
fn a_request_that_left_the_card_ends_from_the_software_of_the_card() {
    let (dir, card) = card_with(&package(&["first"]));
    let mut ctx = request_context();
    stage_request(&card, &package(&["second"]), &gr3(), &ctx).unwrap();
    // The request leaves the card without an install.
    remove_request(&card, Slot::A);
    let removed = card.software_request().unwrap().unwrap();
    assert_eq!(removed.status, SoftwareStatus::Failed);
    assert_eq!(removed.error.as_deref(), Some(REQUEST_REMOVED));
    assert!(!removed.cancellable);
    // The outcome survives a restart of the service.
    assert_eq!(
        test_card(dir.path()).software_request().unwrap().unwrap(),
        removed
    );
    // A computer wrote a signed release: the request ends.
    ctx.request_id = "650e8400-e29b-41d4-a716-446655440000".into();
    stage_request(&card, &package(&["third"]), &gr3(), &ctx).unwrap();
    remove_request(&card, Slot::A);
    change(&card, PACKAGE_LIST);
    let replaced = card.software_request().unwrap().unwrap();
    assert_eq!(replaced.status, SoftwareStatus::Failed);
    assert_eq!(replaced.error.as_deref(), Some(SOFTWARE_REPLACED));
    // Software that no key signed is uncertain, and blocks updates.
    ctx.request_id = "750e8400-e29b-41d4-a716-446655440000".into();
    stage_request(&card, &package(&["fourth"]), &gr3(), &ctx).unwrap();
    remove_request(&card, Slot::A);
    change(&card, SCAN_FILE);
    let unknown = card.software_request().unwrap().unwrap();
    assert_eq!(unknown.status, SoftwareStatus::Running);
    assert_eq!(unknown.phase, SoftwarePhase::Recovering);
    ctx.request_id = "850e8400-e29b-41d4-a716-446655440000".into();
    assert!(stage_request(&card, &package(&["second"]), &gr3(), &ctx).is_err());
}

#[test]
fn interrupted_cancellation_recovers_without_overwriting_the_record() {
    let (dir, card) = card_with(&package(&["first"]));
    let ctx = request_context();
    let mut request = stage_request(&card, &package(&["second"]), &gr3(), &ctx).unwrap();
    request.phase = SoftwarePhase::Cancelling;
    request.cancellable = false;
    card.append_request(request.clone()).unwrap();
    let once = card.read_record_bytes().unwrap().unwrap();
    // A cancel that is sent again takes no other checkpoint.
    card.append_request(request).unwrap();
    assert_eq!(card.read_record_bytes().unwrap().unwrap(), once);
    remove_request(&card, Slot::A);
    let before = card.read_record_bytes().unwrap().unwrap();
    // A torn terminal checkpoint is ignored, then safely truncated when
    // recovery appends its verified terminal outcome.
    let mut file = fs::OpenOptions::new()
        .append(true)
        .open(card.path(UPDATE_RECORD))
        .unwrap();
    file.write_all(b"{\"request\":").unwrap();
    file.sync_all().unwrap();
    drop(file);
    let result = test_card(dir.path()).software_request().unwrap().unwrap();
    assert_eq!(result.status, SoftwareStatus::Cancelled);
    assert!(card
        .read_record_bytes()
        .unwrap()
        .unwrap()
        .starts_with(&before));
    // A torn checkpoint that a later append ended, as on a card that keeps
    // the length of a file, hides no state.
    let mut file = fs::OpenOptions::new()
        .append(true)
        .open(card.path(UPDATE_RECORD))
        .unwrap();
    file.write_all(b"{\"request\":\n").unwrap();
    drop(file);
    assert_eq!(
        test_card(dir.path()).software_request().unwrap().unwrap(),
        result
    );
}

#[test]
fn updates_alternate_between_the_slots_and_never_write_the_running_package() {
    let files = |card: &Card, slot: Slot| {
        let mut files = Vec::new();
        for folder in [
            slot.folder().to_owned(),
            format!("{}/MODULES", slot.folder()),
        ] {
            for entry in fs::read_dir(card.path(&folder)).unwrap() {
                let path = entry.unwrap().path();
                if path.is_file() {
                    files.push((path.clone(), fs::read(path).unwrap()));
                }
            }
        }
        files.sort();
        files
    };
    let (dir, mut card) = card_with(&package(&["first"]));
    let base = files(&card, Slot::Base);
    let steps = [("second", Slot::A), ("third", Slot::B), ("fourth", Slot::A)];
    for (n, (effect, target)) in steps.into_iter().enumerate() {
        let running = (card.slot(), files(&card, card.slot()));
        let mut ctx = request_context();
        ctx.request_id = format!("{n}50e8400-e29b-41d4-a716-446655440000");
        stage_request(&card, &package(&[effect]), &gr3(), &ctx).unwrap();
        assert!(marks(&card)[target as usize - 1].contains(&SLOT_REQUEST.to_owned()));
        assert_eq!(files(&card, running.0), running.1, "{effect}");
        confirm(&card, target);
        card = install(&card, target);
        let request = card.software_request().unwrap().unwrap();
        assert_eq!(request.status, SoftwareStatus::Succeeded, "{effect}");
        assert_eq!(
            card.package().unwrap().version.unwrap(),
            format!("1.7.{}", n + 1)
        );
    }
    assert_eq!(files(&card, Slot::Base), base);
    drop(dir);
}

/// The update started three times and did not install, so the camera runs the
/// earlier software: the request fails, and the next update uses the slot.
#[test]
fn an_update_that_does_not_install_fails_its_request() {
    let (_dir, card) = card_with(&package(&["first"]));
    stage_request(&card, &package(&["second"]), &gr3(), &request_context()).unwrap();
    rename_mark(&card, Slot::A, SLOT_REQUEST, SLOT_TRIES[3]);
    let failed = card.software_request().unwrap().unwrap();
    assert_eq!(failed.status, SoftwareStatus::Failed);
    assert_eq!(failed.error.as_deref(), Some(UPDATE_FAILED));
    let mut next = request_context();
    next.request_id = "650e8400-e29b-41d4-a716-446655440000".into();
    stage_request(&card, &package(&["third"]), &gr3(), &next).unwrap();
    assert_eq!(marks(&card)[0].len(), 2, "{:?}", marks(&card));
    confirm(&card, Slot::A);
    let card = install(&card, Slot::A);
    assert_eq!(
        card.software_request().unwrap().unwrap().status,
        SoftwareStatus::Succeeded
    );
}

/// The first start of this release after an update of release 1.7.0 to 1.7.4,
/// whose journal moved the files to the base.
#[test]
fn the_update_folder_of_an_earlier_update_becomes_empty() {
    let (_dir, card) = card_with(&package(&["first"]));
    stage_request(&card, &package(&["first"]), &gr3(), &request_context()).unwrap();
    let mut request = card.software_request().unwrap().unwrap();
    request.status = SoftwareStatus::Running;
    request.phase = SoftwarePhase::AwaitingConfirmation;
    request.cancellable = true;
    card.append_request(request).unwrap();
    let old = [
        format!("{LEGACY_BACKUP_FOLDER}/CORE1.BIN"),
        format!("{LEGACY_UPDATE_FOLDER}/MODULES/GRAIN.GRM"),
    ];
    for path in &old {
        fs::create_dir_all(card.path(path).parent().unwrap()).unwrap();
        fs::write(card.path(path), b"old").unwrap();
    }
    assert_eq!(
        card.software_request().unwrap().unwrap().status,
        SoftwareStatus::Succeeded
    );
    // The camera must not delete the files in the backup folder.
    assert_eq!(read(&card, &old[0]).as_deref(), Some(&b"old"[..]));
    assert!(read(&card, &old[1]).is_none());
}

#[test]
fn a_noop_request_succeeds_and_an_invalid_context_writes_nothing() {
    let (_dir, card) = card_with(&package(&["first"]));
    let mut invalid = request_context();
    invalid.request_id = "not-a-uuid".into();
    assert!(stage_request(&card, &package(&["second"]), &gr3(), &invalid).is_err());
    assert!(!card.path(UPDATE_RECORD).exists());
    let next = package(&["second"]);
    stage_request(&card, &next, &gr3(), &request_context()).unwrap();
    confirm(&card, Slot::A);
    let card = install(&card, Slot::A);
    let mut second = request_context();
    second.request_id = "650e8400-e29b-41d4-a716-446655440000".into();
    let noop = stage_request(&card, &next, &gr3(), &second).unwrap();
    assert_eq!(noop.status, SoftwareStatus::Succeeded);
    assert_eq!(noop.request_id, second.request_id);
    // Updates without a change replace the record instead of filling it.
    for n in 0..20 {
        second.request_id = format!("650e8400-e29b-41d4-a716-4466554400{n:02}");
        stage_request(&card, &next, &gr3(), &second).unwrap();
    }
}

#[test]
fn a_record_that_a_power_loss_cut_reads_as_no_request() {
    let (_dir, card) = card_with(&package(&["first"]));
    stage_request(&card, &package(&["second"]), &gr3(), &request_context()).unwrap();
    // The power went off while the service wrote the base line, before the
    // mark.
    remove_request(&card, Slot::A);
    fs::write(card.path(UPDATE_RECORD), b"{\"request\":{\"requ").unwrap();
    assert_eq!(card.software_request().unwrap(), None);
    let mut next = request_context();
    next.request_id = "650e8400-e29b-41d4-a716-446655440000".into();
    stage_request(&card, &package(&["second"]), &gr3(), &next).unwrap();
    assert_eq!(card.state().unwrap(), JournalState::Waiting);
}

#[test]
fn an_update_keeps_the_looks_and_the_files_of_the_base() {
    let (_dir, card) = card_with(&package(&["test-effect"]));
    // The card also leaves a Look out.
    let mut list = read(&card, PACKAGE_LIST).unwrap();
    list.extend_from_slice(b"-LEFT.GRF\n");
    fs::write(card.path(PACKAGE_LIST), &list).unwrap();
    fs::write(card.path("SCRIPT/GRKIT/IMPORTS.BIN"), b"imports").unwrap();
    let before = card.package().unwrap();
    let summary = stage(&card, &package(&["other-effect"]), &gr3()).unwrap();
    assert_eq!(summary["state"], "waiting");
    assert_eq!(summary["camera"], "gr3");
    assert_eq!(summary["remove"], 0);
    assert!(!card.path("SCRIPT/GRKITA/EFFECTS").exists());
    assert!(!card.path("SCRIPT/GRKITA/FRESH.TXT").exists());
    confirm(&card, Slot::A);
    let card = install(&card, Slot::A);
    let after = card.package().unwrap();
    assert_eq!(after.version.as_deref(), Some("1.7.1"));
    assert_eq!(after.modules, before.modules);
    assert_eq!(after.effects, before.effects);
    assert_eq!(after.left_out, ["LEFT.GRF"]);
    assert_eq!(read(&card, PACKAGE_LIST).unwrap(), list);
    assert_eq!(read(&card, "SCRIPT/GRKIT/IMPORTS.BIN").unwrap(), b"imports");
}

#[test]
fn a_package_of_the_running_version_removes_the_update_that_waits() {
    let (_dir, card) = card_with(&package(&["test-effect"]));
    stage(&card, &package(&["other-effect"]), &gr3()).unwrap();
    let summary = stage(&card, &package(&["test-effect"]), &gr3()).unwrap();
    assert_eq!(summary["state"], "none");
    assert_eq!(summary["install"], 0);
    assert_eq!(summary["remove"], 0);
    assert_eq!(card.state().unwrap(), JournalState::None);
}

#[test]
fn the_slot_has_the_version_of_its_update() {
    assert_eq!(version_digits(Some("1.7.0")), b"010700");
    assert_eq!(version_digits(Some("12.3.45")), b"120345");
    for version in [Some("1.7"), Some("100.0.0"), None] {
        assert_eq!(version_digits(version), b"000000");
    }
    let (_dir, card) = card_with(&package(&["test-effect"]));
    stage(&card, &package(&["other-effect"]), &gr3()).unwrap();
    let version = format!("{}/{SLOT_VERSION}", Slot::A.folder());
    assert_eq!(read(&card, &version).unwrap(), b"010701");
    card.cancel().unwrap();
    assert!(read(&card, &version).is_none());
}

#[test]
fn a_cancel_removes_the_update() {
    let (_dir, card) = card_with(&package(&["test-effect"]));
    stage(&card, &package(&["other-effect"]), &gr3()).unwrap();
    assert!(card.cancel().unwrap());
    assert_eq!(card.state().unwrap(), JournalState::None);
    // A confirmed update can be removed before the next power-on too.
    stage(&card, &package(&["other-effect"]), &gr3()).unwrap();
    confirm(&card, Slot::A);
    assert_eq!(card.state().unwrap(), JournalState::Confirmed);
    assert!(card.cancel().unwrap());
    assert_eq!(card.state().unwrap(), JournalState::None);
    assert!(!card.cancel().unwrap());
}

#[test]
fn the_package_must_be_for_this_camera_and_its_firmware() {
    let (_dir, card) = card_with(&package(&["test-effect"]));
    let next = package(&["other-effect"]);
    for (model, firmware, error) in [
        ("RICOH GR IV", "1.21", "is for the GR III, not the GR IV"),
        ("RICOH GR III", "9.99", "does not support firmware 9.99"),
        ("RICOH GR II", "4.10", "does not support the RICOH GR II"),
    ] {
        let device = Device {
            model: model.into(),
            firmware: firmware.into(),
            free_bytes: None,
            serial_number: None,
        };
        let message = format!("{:#}", stage(&card, &next, &device).unwrap_err());
        assert!(message.contains(error), "{message}");
    }
    // An HDF model has the package of its camera.
    let hdf = Device {
        model: "RICOH GR III HDF".into(),
        ..gr3()
    };
    stage(&card, &next, &hdf).unwrap();
}

/// Each model takes the package of its camera, with each firmware version
/// that the model shows, and no other package or version.
#[test]
fn each_model_and_version_takes_only_its_package() {
    let models: [(&str, &camera::Camera, &[&str]); 7] = [
        ("GR III", &camera::GR3, &["2.10", "2.20", "2.21", "2.22"]),
        (
            "GR III HDF",
            &camera::GR3,
            &["2.10", "2.20", "2.21", "2.22"],
        ),
        ("GR IIIx", &camera::GR3X, &["1.60", "1.70", "1.71", "1.72"]),
        (
            "GR IIIx HDF",
            &camera::GR3X,
            &["1.60", "1.70", "1.71", "1.72"],
        ),
        ("GR IV", &camera::GR4, &["1.11", "1.20", "1.21"]),
        ("GR IV HDF", &camera::GR4, &["1.11", "1.20", "1.21"]),
        ("GR IV Monochrome", &camera::GR4, &["1.00", "1.10", "1.11"]),
    ];
    let mut versions: Vec<&str> = models.iter().flat_map(|model| model.2).copied().collect();
    versions.extend(["1.04", "9.99"]);
    versions.sort_unstable();
    versions.dedup();
    for target in camera::CAMERAS {
        let package = |version| testing::signed_package(target, version, &["test-effect"]);
        let (_dir, card) = card_with(&package("1.7.0"));
        let next = package("1.7.1");
        for (model, own, supported) in models {
            for firmware in &versions {
                let device = Device {
                    model: format!("RICOH {model}"),
                    firmware: (*firmware).into(),
                    ..gr3()
                };
                let result = stage(&card, &next, &device);
                let error = result.as_ref().err().map(|error| format!("{error:#}"));
                let context = format!("{model} {firmware}, package {}: {error:?}", target.id);
                if own != target {
                    assert!(
                        error.unwrap().contains("The package is for the"),
                        "{context}"
                    );
                } else if supported.contains(firmware) {
                    assert!(card.cancel().unwrap(), "{context}");
                } else {
                    let expected = format!("firmware {firmware} of the {model}");
                    assert!(error.unwrap().ends_with(&expected), "{context}");
                }
            }
        }
    }
}

#[test]
fn a_package_that_is_not_valid_or_does_not_fit_changes_nothing() {
    let (_dir, card) = card_with(&package(&["test-effect"]));
    let mut broken = package(&["other-effect"]);
    // In the data of a file that the release signs, after its name.
    let name = b"RESIDENT.TTL";
    let at = broken.windows(name.len()).position(|w| w == name).unwrap() + 1000;
    broken[at] ^= 0xff;
    assert!(stage(&card, &broken, &gr3()).is_err());
    let full = Device {
        free_bytes: Some(1024),
        ..gr3()
    };
    let error = stage(&card, &package(&["other-effect"]), &full).unwrap_err();
    assert!(
        error
            .downcast_ref::<CardFull>()
            .is_some_and(|full| full.bytes_needed > 0),
        "{error:#}"
    );
    assert_eq!(card.state().unwrap(), JournalState::None);
    assert!(!card.path(Slot::A.folder()).exists());
}

#[test]
fn only_a_package_that_a_release_key_signed_is_staged() {
    let (_dir, card) = card_with(&package(&["test-effect"]));
    let next = package(&["other-effect"]);
    // Another key.
    let message = format!(
        "{:#}",
        stage(&Card::new(card.root(), Slot::Base), &next, &gr3()).unwrap_err()
    );
    assert!(message.contains("No GRKit release key"), "{message}");
    // No signature.
    let unsigned = packaging::assemble(
        &testing::release_runtimes(&camera::GR3, "1.7.0"),
        &testing::effect_set(&["other-effect"]),
        &testing::official_modules(),
        &camera::GR3,
        &packaging::Guide {
            language: grkit_core::language::Language::English,
            pdf: b"%PDF-1.7\n",
        },
    )
    .unwrap()
    .bytes;
    let message = format!("{:#}", stage(&card, &unsigned, &gr3()).unwrap_err());
    assert!(message.contains("not signed"), "{message}");
    assert_eq!(card.state().unwrap(), JournalState::None);
    assert!(!card.path(Slot::A.folder()).exists());
}

#[test]
fn the_package_lists_its_modules_effects_and_left_out() {
    let (_dir, card) = card_with(&package(&["test-effect"]));
    let info = card.package().unwrap();
    assert_eq!(info.version.as_deref(), Some("1.7.0"));
    let modules = &info.modules;
    assert!(modules.iter().any(|id| id == "FILMLOOK"));
    assert!(modules.windows(2).all(|pair| pair[0] <= pair[1]));
    let effect = grkit_core::effects::filename("test-effect").unwrap();
    assert_eq!(info.effects, [effect]);
    assert!(info.left_out.is_empty());
    let list = card.path(PACKAGE_LIST);
    let mut text = String::from_utf8(fs::read(&list).unwrap()).unwrap();
    text.push_str("-LEFT_OUT.GRF\n");
    fs::write(&list, text).unwrap();
    assert_eq!(card.package().unwrap().left_out, ["LEFT_OUT.GRF"]);
}

/// The summary of the package files answers repeated reads without
/// reading the files again, and a change of the service shows at once,
/// even one that keeps the size and the time of a file.
#[test]
fn the_package_summary_follows_each_change_of_the_card() {
    let (_dir, card) = card_with(&package(&["test-effect"]));
    let first = card.inventory().unwrap();
    assert_eq!(card.inventory().unwrap(), first);
    let list = card.path(PACKAGE_LIST);
    let text = fs::read(&list).unwrap();
    let time = fs::metadata(&list).unwrap().modified().unwrap();
    let mut changed = text.clone();
    let last = changed.len() - 2;
    changed[last] = if changed[last] == b'F' { b'G' } else { b'F' };
    fs::write(&list, &changed).unwrap();
    fs::File::options()
        .write(true)
        .open(&list)
        .unwrap()
        .set_modified(time)
        .unwrap();
    card.forget_summary();
    let after = card.inventory().unwrap();
    assert_ne!(after.content_hashes, first.content_hashes);
    assert_ne!(after.package, first.package);
}

#[test]
fn a_missing_package_folder_is_not_ready() {
    let dir = tempfile::tempdir().unwrap();
    let card = Card::new(dir.path(), Slot::Base);
    assert!(card_not_ready(&card.ensure_readable().unwrap_err()));
    assert!(card_not_ready(&card.state().unwrap_err()));
    assert!(card_not_ready(&card.package().unwrap_err()));
}
