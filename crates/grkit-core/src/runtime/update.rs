//! An update of the package over Wi-Fi: the slots, and the scripts that
//! choose the one that a start runs.
//!
//! A computer writes a package to `card::PACKAGE_FOLDER`, the base. The
//! service on Linux (crates/grkit-serve) writes an update to a slot
//! (`card::SLOT_FOLDERS`), at the paths of the package folder, and never to
//! the base or to the slot that runs. No file moves: the camera's exFAT
//! driver does not write the flag of a moved file that tells how its clusters
//! are stored, so a moved file can read as the data of other files.
//!
//! A slot holds the files of the package itself (`in_slot`). The Looks, the
//! recipe library, the import library, and the files of each start stay in
//! the base for every slot, and the settings are in `card::DATA_FOLDER`.
//!
//! `SCRIPT/STARTUP.TTL` (`startup_script`) chooses. It is a file of the base:
//! an update does not change it, so each release must keep its rules.

use super::loader::core_path;
use crate::card::{
    EFFECTS_FOLDER, FRESH_FILE, LEGACY_BACKUP_FOLDER, LEGACY_JOURNAL_FILE, LEGACY_RECORD,
    LEGACY_REQUEST_FILE, LINUX_CARD, PACKAGE_FOLDER, RECIPES_PACKAGE_FILE, REPAIR_FOLDER,
    SLOT_FOLDERS, SLOT_GOOD, SLOT_REQUEST, SLOT_TRIES, SLOT_VERSION, STARTUP_FILE, START_FILE,
    UPDATE_RECORD,
};

/// The loader in the folder of a package (`card::START_FILE`). It takes that
/// folder from the variable `slot` (`Slot::number`).
pub const START_NAME: &str = "START.TTL";
/// The copy of the startup script in a slot, which no start runs: a slot has
/// each file that the release signed.
const STARTUP_NAME: &str = "STARTUP.TTL";

/// The folder of a package on the card.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Slot {
    /// `card::PACKAGE_FOLDER`, which a computer writes.
    Base,
    A,
    B,
}

impl Slot {
    pub const ALL: [Slot; 3] = [Slot::Base, Slot::A, Slot::B];
    pub const UPDATES: [Slot; 2] = [Slot::A, Slot::B];

    /// The value of the script variable `slot`, and the slot word that the
    /// loader gives a fast-boot file.
    pub const fn number(self) -> u32 {
        self as u32
    }

    /// The folder, from the card root.
    pub const fn folder(self) -> &'static str {
        match self {
            Slot::Base => PACKAGE_FOLDER,
            Slot::A => SLOT_FOLDERS[0],
            Slot::B => SLOT_FOLDERS[1],
        }
    }

    /// The folder on Linux.
    pub fn linux(self) -> String {
        format!("{LINUX_CARD}/{}", self.folder())
    }

    /// The path in the RTOS of the file `name` of the folder.
    pub fn rtos(self, name: &str) -> String {
        rtos(&format!("{}/{name}", self.folder()))
    }

    /// The path in this folder of the package file that is at `path` in a
    /// package (`in_slot`).
    pub fn path(self, path: &str) -> String {
        if self != Slot::Base && path == STARTUP_FILE {
            return format!("{}/{STARTUP_NAME}", self.folder());
        }
        match path.strip_prefix(PACKAGE_FOLDER) {
            Some(rest) if rest.starts_with('/') => format!("{}{rest}", self.folder()),
            _ => path.to_owned(),
        }
    }

    /// The path in a package of the file that is at `name` from this folder,
    /// the reverse of `path`.
    pub fn package_path(self, name: &str) -> String {
        if self != Slot::Base && name == STARTUP_NAME {
            STARTUP_FILE.to_owned()
        } else {
            format!("{PACKAGE_FOLDER}/{name}")
        }
    }

    /// The folder that has the program at `path` on Linux, such as
    /// `/media/storage1/SCRIPT/GRKITA/SERVE.BIN`; the base for another path.
    pub fn of_program(path: &str) -> Slot {
        let folder = path.rsplit_once('/').map_or("", |(folder, _)| folder);
        Slot::UPDATES
            .into_iter()
            .find(|slot| slot.linux() == folder)
            .unwrap_or(Slot::Base)
    }

    /// The slot that an update goes to while this one runs, if `good` tells
    /// the slots with an update that installed. While the base runs, a slot
    /// with such an update is the last choice.
    pub fn update_target(self, good: impl Fn(Slot) -> bool) -> Slot {
        match self {
            Slot::A => Slot::B,
            Slot::B => Slot::A,
            Slot::Base if good(Slot::A) => Slot::B,
            Slot::Base => Slot::A,
        }
    }
}

/// Whether `name` is a mark of a slot and not a file of its package.
pub fn is_mark(name: &str) -> bool {
    SLOT_TRIES.contains(&name) || [SLOT_GOOD, SLOT_REQUEST, SLOT_VERSION].contains(&name)
}

/// Whether a slot has its own copy of the package file `path`. The Looks, the
/// recipe library, and the mark of a computer install are only in the base.
pub fn in_slot(path: &str) -> bool {
    path == STARTUP_FILE
        || path
            .strip_prefix(PACKAGE_FOLDER)
            .is_some_and(|rest| rest.starts_with('/'))
            && !path.starts_with(&format!("{EFFECTS_FOLDER}/"))
            && ![RECIPES_PACKAGE_FILE, FRESH_FILE].contains(&path)
}

/// The card path `path` in the RTOS.
fn rtos(path: &str) -> String {
    format!("C:\\{}", path.replace('/', "\\"))
}

fn script(lines: Vec<String>) -> String {
    lines.join("\r\n") + "\r\n"
}

/// The lines that clear the marks of both slots.
fn clear_marks() -> impl Iterator<Item = String> {
    Slot::UPDATES.into_iter().flat_map(|slot| {
        SLOT_TRIES
            .into_iter()
            .chain([SLOT_GOOD, SLOT_REQUEST, SLOT_VERSION])
            .map(move |mark| format!("filedelete '{}'", slot.rtos(mark)))
    })
}

/// `SCRIPT/STARTUP.TTL`: it chooses the folder that this start runs, and
/// includes its loader.
///
/// - After a computer wrote the package (`FRESH_FILE`): the base. The marks
///   of both slots and what an update of releases 1.7.0 to 1.7.4 left go
///   first and the file last, so a power loss between them clears them again
///   and never starts an old update.
/// - Else, after such an earlier update: the rest of its journal, then the
///   base, whose loader repairs its files (`repair_script`).
/// - Else a slot with a confirmed update and a start that remains
///   (`SLOT_TRIES`). The script counts the start before it runs, so an update
///   that stops the camera ends after three starts. A slot with `SLOT_GOOD`
///   too did install, and only the end of its marks was lost (`good_script`).
/// - Else the slot with `SLOT_GOOD`.
/// - Else the base.
pub fn startup_script() -> String {
    let mut lines = vec![
        "slot = 0".to_owned(),
        format!("filesearch '{}'", rtos(FRESH_FILE)),
        "if result = 0 goto earlier".into(),
    ];
    lines.extend(clear_marks());
    lines.extend(
        [
            LEGACY_JOURNAL_FILE,
            LEGACY_REQUEST_FILE,
            LEGACY_RECORD,
            FRESH_FILE,
        ]
        .map(|path| format!("filedelete '{}'", rtos(path))),
    );
    let journal = rtos(LEGACY_JOURNAL_FILE);
    lines.extend([
        "goto start".into(),
        ":earlier".into(),
        format!("filesearch '{journal}'"),
        "if result = 0 goto record".into(),
        format!("include '{journal}'"),
        format!("filesearch '{journal}'"),
        "if result <> 0 end".into(),
        ":record".into(),
        format!("filesearch '{}'", rtos(LEGACY_RECORD)),
        "if result <> 0 goto start".into(),
    ]);
    for slot in Slot::UPDATES {
        let number = slot.number();
        for (index, mark) in SLOT_TRIES.into_iter().enumerate() {
            let next = format!("try_{number}_{index}");
            lines.extend([
                format!("filesearch '{}'", slot.rtos(mark)),
                format!("if result = 0 goto {next}"),
            ]);
            match SLOT_TRIES.get(index + 1) {
                Some(fewer) => lines.push(format!(
                    "filerename '{}' '{}'",
                    slot.rtos(mark),
                    slot.rtos(fewer)
                )),
                None => lines.extend([
                    format!("filesearch '{}'", slot.rtos(SLOT_GOOD)),
                    format!("if result = 0 goto {next}"),
                ]),
            }
            lines.extend([
                format!("slot = {number}"),
                "goto start".into(),
                format!(":{next}"),
            ]);
        }
    }
    for slot in Slot::UPDATES {
        lines.extend([
            format!("filesearch '{}'", slot.rtos(SLOT_GOOD)),
            format!("if result <> 0 slot = {}", slot.number()),
        ]);
    }
    lines.push(":start".into());
    for slot in Slot::UPDATES {
        let next = format!("not_{}", slot.number());
        lines.extend([
            format!("if slot <> {} goto {next}", slot.number()),
            format!("filesearch '{}'", slot.rtos(START_NAME)),
            "if result = 0 goto base".into(),
            format!("include '{}'", slot.rtos(START_NAME)),
            "end".into(),
            format!(":{next}"),
        ]);
    }
    // The base: also for a slot whose files are gone.
    lines.extend([
        ":base".into(),
        "slot = 0".into(),
        format!("filesearch '{}'", core_path("LOADER.TTL")),
        "if result = 0 goto done".into(),
        format!("include '{}'", core_path("LOADER.TTL")),
        ":done".into(),
        "end".into(),
    ]);
    script(lines)
}

/// The lines of the loader after INSTALL, for a start of a confirmed update:
/// it installed, so its slot is the one to run from now on. The order keeps
/// one installed update on the card at each power loss: the new mark, then
/// the mark of the other slot, then the count of the starts. While both slots
/// are good, the one with a count is the new one (`startup_script`).
pub(super) fn good_script() -> Vec<String> {
    let mut lines = Vec::new();
    for slot in Slot::UPDATES {
        let next = format!("good_end_{}", slot.number());
        let other = slot.update_target(|_| false);
        lines.extend([
            format!("if slot <> {} goto {next}", slot.number()),
            "trial = 0".into(),
        ]);
        for mark in &SLOT_TRIES[1..] {
            lines.extend([
                format!("filesearch '{}'", slot.rtos(mark)),
                "if result <> 0 trial = 1".into(),
            ]);
        }
        lines.extend([
            format!("if trial = 0 goto {next}"),
            format!("filesearch '{}'", slot.rtos(SLOT_GOOD)),
            format!("if result <> 0 goto good_{}", slot.number()),
            format!("filecreate gfh '{}'", slot.rtos(SLOT_GOOD)),
            format!("if gfh < 0 goto {next}"),
            "fileclose gfh".into(),
            format!(":good_{}", slot.number()),
            format!("filedelete '{}'", other.rtos(SLOT_GOOD)),
        ]);
        for mark in &SLOT_TRIES[1..] {
            lines.push(format!("filedelete '{}'", slot.rtos(mark)));
        }
        lines.push(format!(":{next}"));
    }
    lines
}

/// `LOADER.TTL` of the base: it repairs the files that an update of a release
/// from 1.7.0 to 1.7.4 moved to the base, then includes the loader. The
/// startup script of those releases includes it too, in the start that moves
/// the files, so it sets `slot` itself.
///
/// The camera wrote each moved file with a cluster chain, but the name that
/// the move gave it can have the flag of the old file, which says that the
/// clusters follow each other. A move to another folder gives the file a name
/// without that flag. A file that is made and deleted at the old name then
/// leaves the right flag there for the move back.
///
/// `files` are the package files that can have more than one cluster. Only
/// one that replaced a file in `LEGACY_BACKUP_FOLDER` was moved, and
/// `START_FILE`, which those releases did not have. A file that a computer
/// wrote has no chain and must not move. For the same reason the camera must
/// not delete the files in `LEGACY_BACKUP_FOLDER`: it would free the clusters
/// that an earlier file left in the table. Only a computer deletes them. A
/// power loss leaves a file
/// in the repair folder or in its place, and a repair of a repaired file
/// changes nothing: while the record of that update is at its old path, the
/// next start does it again. The new service reads the record at
/// `UPDATE_RECORD`.
pub fn repair_script<'a>(files: impl IntoIterator<Item = &'a str>) -> String {
    let (record, new_record) = (rtos(LEGACY_RECORD), rtos(UPDATE_RECORD));
    let mut lines = vec![
        "slot = 0".to_owned(),
        format!("filesearch '{record}'"),
        "if result = 0 goto repaired".into(),
    ];
    lines.extend(clear_marks());
    lines.extend([
        format!("foldersearch '{}'", rtos(REPAIR_FOLDER)),
        format!("if result = 0 foldercreate '{}'", rtos(REPAIR_FOLDER)),
    ]);
    let files = [START_FILE].into_iter().chain(files);
    for (index, path) in files.enumerate() {
        let live = rtos(path);
        let old = rtos(&path.replacen(PACKAGE_FOLDER, LEGACY_BACKUP_FOLDER, 1));
        let away = rtos(&format!("{REPAIR_FOLDER}/R{index}"));
        lines.extend([
            format!("filesearch '{away}'"),
            format!("if result <> 0 goto back_{index}"),
        ]);
        if path != START_FILE {
            lines.extend([
                format!("filesearch '{old}'"),
                format!("if result = 0 goto next_{index}"),
            ]);
        }
        lines.extend([
            format!("filerename '{live}' '{away}'"),
            format!("filesearch '{away}'"),
            format!("if result = 0 goto next_{index}"),
            format!(":back_{index}"),
        ]);
        lines.extend(move_to(&away, &live));
        lines.push(format!(":next_{index}"));
    }
    lines.extend(move_to(&record, &new_record));
    lines.extend([
        // While the record is at its old path, each start runs the base.
        format!("filedelete '{record}'"),
        ":repaired".into(),
        format!("include '{}'", core_path(START_NAME)),
        "end".into(),
    ]);
    script(lines)
}

/// The lines that move the file `from` to `to`, which gets the right flag:
/// first they delete the file at `to` or an empty one that an earlier start
/// left, then they make and delete the one that gives the name its flag.
fn move_to(from: &str, to: &str) -> [String; 5] {
    [
        format!("filedelete '{to}'"),
        format!("filecreate rfh '{to}'"),
        "if rfh >= 0 fileclose rfh".into(),
        format!("filedelete '{to}'"),
        format!("filerename '{from}' '{to}'"),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::{BTreeMap, HashMap};

    /// The card: its files by RTOS path, and the changes that remain before
    /// the power goes.
    #[derive(Clone, Default)]
    struct Card {
        files: BTreeMap<String, String>,
        changes: Option<usize>,
    }

    /// The end of a start: the folder whose loader it ran, or no power.
    #[derive(Clone, Copy, Debug, PartialEq)]
    enum Start {
        Loader(u32),
        Ended,
        NoPower,
    }

    impl Card {
        fn with(files: &[&str]) -> Self {
            let files = files.iter().map(|f| (rtos(f), (*f).to_owned()));
            Card {
                files: files.collect(),
                changes: None,
            }
        }

        fn names(&self) -> Vec<&str> {
            self.files.keys().map(|f| &f["C:\\".len()..]).collect()
        }

        fn change(&mut self) -> bool {
            match &mut self.changes {
                Some(0) => false,
                Some(left) => {
                    *left -= 1;
                    true
                }
                None => true,
            }
        }

        /// Runs the commands that the scripts of this module use, as the
        /// interpreter of the camera does.
        fn run(&mut self, script: &str, variables: &mut HashMap<String, i64>) -> Start {
            let lines: Vec<&str> = script.lines().collect();
            let mut at = 0;
            while let Some(line) = lines.get(at) {
                at += 1;
                let mut statement = *line;
                if let Some(rest) = line.strip_prefix("if ") {
                    let mut words = rest.splitn(4, ' ');
                    let left = variables[words.next().unwrap()];
                    let operator = words.next().unwrap();
                    let right: i64 = words.next().unwrap().parse().unwrap();
                    let holds = match operator {
                        "=" => left == right,
                        "<>" => left != right,
                        "<" => left < right,
                        ">=" => left >= right,
                        _ => panic!("{line}"),
                    };
                    if !holds {
                        continue;
                    }
                    statement = words.next().unwrap();
                }
                let paths: Vec<String> = statement
                    .split('\'')
                    .skip(1)
                    .step_by(2)
                    .map(str::to_owned)
                    .collect();
                let command = statement.split(' ').next().unwrap();
                if ["filedelete", "filerename", "filecreate"].contains(&command) && !self.change() {
                    return Start::NoPower;
                }
                match command {
                    "filesearch" => {
                        let found = self.files.contains_key(&paths[0]);
                        variables.insert("result".into(), found.into());
                    }
                    "foldersearch" => {
                        variables.insert("result".into(), 1);
                    }
                    "filedelete" => {
                        self.files.remove(&paths[0]);
                    }
                    // It replaces no file.
                    "filerename" if !self.files.contains_key(&paths[1]) => {
                        if let Some(file) = self.files.remove(&paths[0]) {
                            self.files.insert(paths[1].clone(), file);
                        }
                    }
                    "filerename" | "fileclose" | "foldercreate" => {}
                    "filecreate" => {
                        self.files.insert(paths[0].clone(), String::new());
                        variables.insert(statement.split(' ').nth(1).unwrap().into(), 1);
                    }
                    "goto" => {
                        let label = format!(":{}", &statement["goto ".len()..]);
                        at = lines.iter().position(|l| *l == label).expect(&label);
                    }
                    "include" if paths[0].ends_with(START_NAME) => {
                        return Start::Loader(variables["slot"] as u32);
                    }
                    "include" => {
                        let script = self.files[&paths[0]].clone();
                        match self.run(&script, variables) {
                            Start::Ended => {}
                            start => return start,
                        }
                    }
                    "end" => return Start::Ended,
                    _ if command.starts_with(':') => {}
                    _ => {
                        let (name, value) = statement.split_once(" = ").expect(statement);
                        variables.insert(name.into(), value.parse().expect(statement));
                    }
                }
            }
            Start::Ended
        }

        /// A power-on. `changes` bounds the changes before the power goes;
        /// `installs` tells whether INSTALL succeeds.
        fn start(&mut self, changes: Option<usize>, installs: bool) -> Start {
            self.changes = changes;
            let mut variables = HashMap::new();
            let start = self.run(&startup_script(), &mut variables);
            if installs && matches!(start, Start::Loader(_)) {
                let good = script(good_script());
                if self.run(&good, &mut variables) == Start::NoPower {
                    return Start::NoPower;
                }
            }
            start
        }
    }

    /// A card with a loader in each folder and the files `more`.
    fn card(more: &[&str]) -> Card {
        let mut card = Card::with(more);
        for slot in Slot::ALL {
            card.files.insert(slot.rtos(START_NAME), String::new());
        }
        let loader = repair_script(["SCRIPT/GRKIT/CORE1.BIN", "SCRIPT/GRKIT/CORE2.BIN"]);
        card.files.insert(core_path("LOADER.TTL"), loader);
        card
    }

    fn marks(card: &Card) -> Vec<&str> {
        let marks = [&SLOT_TRIES[..], &[SLOT_GOOD, SLOT_REQUEST, SLOT_VERSION]].concat();
        let mut names = card.names();
        names.retain(|name| {
            marks
                .iter()
                .any(|mark| name.ends_with(&format!("\\{mark}")))
        });
        names
    }

    const A_GOOD: &str = "SCRIPT/GRKITA/GOOD";
    const B_TRY3: &str = "SCRIPT/GRKITB/TRY3";

    #[test]
    fn an_update_that_never_installs_gets_three_starts() {
        for (before, slot) in [(vec![B_TRY3], 0), (vec![A_GOOD, B_TRY3], 1)] {
            let mut card = card(&before);
            let starts: Vec<_> = (0..5).map(|_| card.start(None, false)).collect();
            assert_eq!(starts, [2, 2, 2, slot, slot].map(Start::Loader));
        }
        // An update that nobody confirmed does not start.
        let mut waiting = card(&[A_GOOD, "SCRIPT/GRKITB/COMMIT.REQ"]);
        assert_eq!(waiting.start(None, true), Start::Loader(1));
    }

    /// A start installs the update, and the power goes after each change: the
    /// next starts run the update. Only the last of its starts can lose it,
    /// before the card has the mark of the install.
    #[test]
    fn an_installed_update_stays_after_a_power_loss_at_each_step() {
        for first in [B_TRY3, "SCRIPT/GRKITB/TRY1"] {
            for changes in 0.. {
                let mut card = card(&[A_GOOD, first]);
                let end = card.start(Some(changes), true);
                if first == B_TRY3 || card.names().contains(&"SCRIPT\\GRKITB\\GOOD") {
                    for _ in 0..2 {
                        assert_eq!(card.start(None, true), Start::Loader(2), "{changes}");
                    }
                    assert_eq!(marks(&card), ["SCRIPT\\GRKITB\\GOOD"]);
                }
                if end != Start::NoPower {
                    break;
                }
            }
        }
    }

    #[test]
    fn a_package_from_a_computer_wins_after_a_power_loss_at_each_step() {
        for changes in 0.. {
            let mut card = card(&[
                FRESH_FILE,
                A_GOOD,
                B_TRY3,
                LEGACY_RECORD,
                LEGACY_JOURNAL_FILE,
                "SCRIPT/GRKIT/CORE1.BIN",
                "SCRIPT/GRKITOLD/CORE1.BIN",
            ]);
            let end = card.start(Some(changes), false);
            assert_eq!(card.start(None, false), Start::Loader(0), "{changes}");
            assert_eq!(card.start(None, false), Start::Loader(0), "{changes}");
            assert!(marks(&card).is_empty());
            if end != Start::NoPower {
                break;
            }
        }
    }

    /// The repair of the files that an update of a release up to 1.7.4 moved:
    /// the power can go after each change, and a file that it did not move
    /// stays where a computer wrote it.
    #[test]
    fn the_repair_keeps_each_file_after_a_power_loss_at_each_step() {
        let [moved, kept, record] = [
            "SCRIPT/GRKIT/CORE1.BIN",
            "SCRIPT/GRKIT/CORE2.BIN",
            LEGACY_RECORD,
        ];
        for changes in 0.. {
            let mut card = card(&[moved, kept, record, "SCRIPT/GRKITOLD/CORE1.BIN", A_GOOD]);
            let end = card.start(Some(changes), false);
            assert_eq!(card.files[&rtos(kept)], kept);
            assert_eq!(card.start(None, false), Start::Loader(0), "{changes}");
            assert_eq!(card.files[&rtos(moved)], moved, "{changes}");
            assert_eq!(card.files[&rtos(UPDATE_RECORD)], record, "{changes}");
            assert!(!card.files.contains_key(&rtos(record)));
            assert!(!card.names().iter().any(|name| name.contains("GRKITFIX")));
            assert!(marks(&card).is_empty());
            if end != Start::NoPower {
                break;
            }
        }
    }

    /// The interpreter stops at a variable that has the name of a label.
    #[test]
    fn no_script_names_a_variable_as_a_label() {
        for script in [startup_script(), repair_script(["SCRIPT/GRKIT/CORE1.BIN"])] {
            for label in script.lines().filter_map(|line| line.strip_prefix(':')) {
                assert!(!["slot", "result", "rfh"].contains(&label), "{label}");
            }
        }
    }

    #[test]
    fn a_slot_has_the_files_of_the_package_itself() {
        let cases = [
            (
                "SCRIPT/GRKIT/MODULES/GLOW.GRM",
                "SCRIPT/GRKITA/MODULES/GLOW.GRM",
            ),
            (STARTUP_FILE, "SCRIPT/GRKITA/STARTUP.TTL"),
        ];
        for (path, copy) in cases {
            assert!(in_slot(path));
            assert_eq!(Slot::A.path(path), copy);
            assert_eq!(Slot::Base.path(path), path);
        }
        for path in ["SCRIPT/GRKIT/EFFECTS/A.GRF", FRESH_FILE, "GRKIT/STATE.TXT"] {
            assert!(!in_slot(path), "{path}");
        }
        for slot in Slot::ALL {
            assert_eq!(
                Slot::of_program(&format!("{}/SERVE.BIN", slot.linux())),
                slot
            );
        }
        assert_eq!(Slot::Base.update_target(|slot| slot == Slot::A), Slot::B);
    }
}
