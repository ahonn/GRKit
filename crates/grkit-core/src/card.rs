//! The folders and files of GRKit on the SD card. A package names a file by
//! its path on the card, the installers on the camera's Linux, and the loader
//! in the RTOS (`C:\`). The three spellings of each folder come from one
//! literal here.

/// The package folder, with `$separator` between its parts.
macro_rules! package_folder {
    ($separator:literal) => {
        concat!("SCRIPT", $separator, "GRKIT")
    };
}
/// The data folder.
macro_rules! data_folder {
    () => {
        "GRKIT"
    };
}
/// The card on the camera's Linux.
macro_rules! linux_card {
    () => {
        "/media/storage1/"
    };
}

/// The card root on Linux.
pub const LINUX_CARD: &str = "/media/storage1";
/// The startup script of the firmware, which runs the loader.
pub const STARTUP_FILE: &str = "SCRIPT/STARTUP.TTL";
/// The folders of an update over Wi-Fi (`runtime::update`), in the order of
/// `Slot`. A computer writes the package to `PACKAGE_FOLDER`, and only a
/// computer. The service writes an update to the slot that does not run, so
/// it never changes or moves a file that the camera may need to start.
pub const SLOT_FOLDERS: [&str; 2] = [
    concat!(package_folder!("/"), "A"),
    concat!(package_folder!("/"), "B"),
];
/// The marks of a slot, in its folder. Each is a file whose name is the mark:
/// its contents have no meaning. `runtime::update::startup_script` gives the
/// rules.
///
/// The slot has an update that waits for the confirmation on the camera. The
/// resident loader renames it to the first of `SLOT_TRIES`.
pub const SLOT_REQUEST: &str = "COMMIT.REQ";
/// The version of that update, as six digits: two each for the major, minor,
/// and patch numbers, such as `010700` for 1.7.0. The service writes it
/// before `SLOT_REQUEST`.
pub const SLOT_VERSION: &str = "COMMIT.VER";
/// The slot has a confirmed update that has not started yet, with the starts
/// that remain: three, two, one, none.
pub const SLOT_TRIES: [&str; 4] = ["TRY3", "TRY2", "TRY1", "TRY0"];
/// The update in the slot installed at a start.
pub const SLOT_GOOD: &str = "GOOD";
/// A package that a computer writes has this file, and an update over Wi-Fi
/// has not. The next start then clears the marks of both slots, runs
/// `PACKAGE_FOLDER`, and deletes the file.
pub const FRESH_FILE: &str = concat!(package_folder!("/"), "/FRESH.TXT");
/// The record of the software request of the last update.
pub const UPDATE_RECORD: &str = concat!(data_folder!(), "/UPDATE.JSN");

/// The folders and the files of the updates of releases 1.7.0 to 1.7.4, which
/// moved the new files from `LEGACY_UPDATE_FOLDER` to `PACKAGE_FOLDER` and
/// the old ones to `LEGACY_BACKUP_FOLDER`. The first start after such an
/// update repairs the files (`runtime::update::repair_script`).
pub const LEGACY_UPDATE_FOLDER: &str = concat!(package_folder!("/"), "NEW");
pub const LEGACY_BACKUP_FOLDER: &str = concat!(package_folder!("/"), "OLD");
pub const LEGACY_RECORD: &str = concat!(package_folder!("/"), "OLD/RECORD.JSN");
pub const LEGACY_JOURNAL_FILE: &str = concat!(package_folder!("/"), "/COMMIT.TTL");
pub const LEGACY_REQUEST_FILE: &str = concat!(package_folder!("/"), "/COMMIT.REQ");
/// The folder that a file of such an update is in during its repair.
pub const REPAIR_FOLDER: &str = concat!(package_folder!("/"), "FIX");

/// The package folder on the card: the loader, the core, the package list,
/// the package modules in `MODULES`, and the inbox of the package effects in
/// `EFFECTS`, which SCAN copies into the effects library.
pub const PACKAGE_FOLDER: &str = package_folder!("/");
/// The package folder on Linux: the installers, their scripts, the package
/// files, and the files of each boot.
pub const LINUX_DIRECTORY: &str = concat!(linux_card!(), package_folder!("/"));
/// The package folder in the RTOS.
pub const RTOS_PACKAGE_FOLDER: &str = concat!("C:\\", package_folder!("\\"));

/// The data folder at the card root, in the RTOS: the state files
/// (`capabilities::StateFile`), `REPORT.TXT`, the effects library in
/// `EFFECTS`, and the modules that a person adds in `MODULES`. No package
/// holds it, so a copy of a new package, by replace or by merge, keeps it.
/// The resident loader writes the state files through the camera's own file
/// system, never from Linux while the camera may write photos.
pub const DATA_FOLDER: &str = concat!("C:\\", data_folder!());
/// `DATA_FOLDER` on Linux.
pub const LINUX_DATA_DIRECTORY: &str = concat!(linux_card!(), data_folder!());
/// The folder of GRKit 1.2 and earlier on Linux: its state file and its
/// effects. INSTALL reads them once, when `DATA_FOLDER` has no state file or
/// no effects library.
pub const LINUX_LEGACY_DIRECTORY: &str = concat!(linux_card!(), "SCRIPT/PLUGINS");

/// The whole plan of a start, in RAM on Linux. SCAN writes it and INSTALL
/// reads it. The card gets only the plan header, which the loader reads, so a
/// start writes no large file to the card. RAM is empty at each power-on, so
/// a plan never reaches another start.
pub const LINUX_RAM_PLAN: &str = "/tmp/grkit-plan.bin";

/// The files of the package folder on the card.
pub const LOADER_FILE: &str = concat!(package_folder!("/"), "/LOADER.TTL");
/// The loader, which the startup script includes from the folder that a start
/// runs (`runtime::update`); in the base folder, `LOADER_FILE` includes it.
pub const START_FILE: &str = concat!(package_folder!("/"), "/START.TTL");
/// The resident part of the loader, which `START_FILE` includes after INSTALL
/// (`runtime::resident`).
pub const RESIDENT_FILE: &str = concat!(package_folder!("/"), "/RESIDENT.TTL");
pub const CORE_FILE: &str = concat!(package_folder!("/"), "/CORE.BIN");
pub const SCAN_FILE: &str = concat!(package_folder!("/"), "/SCAN.SH");
pub const INSTALL_FILE: &str = concat!(package_folder!("/"), "/INSTALL.SH");
/// The service on the camera's Linux, which a phone reaches over the camera's
/// Wi-Fi (crates/grkit-serve). It is the same file for each runtime build. A
/// runtime has it only when its build was given one. It starts from the card
/// and then runs from a copy in RAM, so it keeps no file on the card open.
pub const SERVE_FILE: &str = concat!(package_folder!("/"), "/SERVE.BIN");
/// The program of the Wireless Transfer module (crates/grkit-wireless), which the
/// service starts. Only a runtime for a camera with `Camera::joins_wifi` has it.
pub const WIRELESS_FILE: &str = concat!(package_folder!("/"), "/WIRELESS.BIN");
/// The wpa_supplicant that `WIRELESS_FILE` joins a Wi-Fi network with
/// (`.github/scripts/build-supplicant.sh`).
pub const SUPPLICANT_FILE: &str = concat!(package_folder!("/"), "/WPASUP");
/// The programs for the camera's Linux that a runtime can have. The scripts
/// are the same with or without them.
pub const LINUX_PROGRAMS: [&str; 3] = [SERVE_FILE, WIRELESS_FILE, SUPPLICANT_FILE];
/// The import library of the site (`crate::imports`). The camera does not read it.
pub const IMPORTS_FILE: &str = concat!(package_folder!("/"), "/IMPORTS.BIN");
/// The package list (`runtime/install_library.h`): the file name of each
/// effect and module of the package, one on each line. Each package has it,
/// also without effects, so a merge copy of a new package over an old one
/// gives the same result as a replace copy: the installer ignores the
/// package files that the list does not name.
pub const PACKAGE_LIST: &str = concat!(package_folder!("/"), "/PACKAGE.TXT");
/// The inbox of the package effects on the card. SCAN copies a new package
/// effect into the effects library, `GRKIT/EFFECTS`, where a person adds or
/// deletes effect files.
pub const EFFECTS_FOLDER: &str = concat!(package_folder!("/"), "/EFFECTS");
/// The recipe library of a package (`packaging::RECIPES_PACKAGE_PATH`).
pub const RECIPES_PACKAGE_FILE: &str = concat!(package_folder!("/"), "/RECIPES.BIN");
/// The data folder on the card, as a package path names it.
pub const DATA_FOLDER_PATH: &str = data_folder!();
/// The modules of a package (`grm`).
pub const MODULES_FOLDER: &str = concat!(package_folder!("/"), "/MODULES");

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_spelling_names_the_same_folder() {
        assert_eq!(LINUX_DIRECTORY, format!("/media/storage1/{PACKAGE_FOLDER}"));
        assert_eq!(
            RTOS_PACKAGE_FOLDER,
            format!("C:\\{}", PACKAGE_FOLDER.replace('/', "\\"))
        );
        assert_eq!(
            LINUX_DATA_DIRECTORY.strip_prefix("/media/storage1/"),
            DATA_FOLDER.strip_prefix("C:\\")
        );
    }
}
