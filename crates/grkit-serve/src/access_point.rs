//! The access point of the camera, which the program of Wireless Transfer
//! leaves for another network (`wireless`). Its script `JOIN.SH`
//! (crates/grkit-wireless) brings the access point back. This side waits for
//! that, and does it when the script ended without it.

use std::{
    fs,
    path::Path,
    process::{Command, Stdio},
    time::{Duration, Instant},
};

/// The folder in RAM of a script that runs. The script deletes it last.
pub const JOIN_FOLDER: &str = "/tmp/grkit-wireless-wifi";
/// The supplicant (`grkit_core::card::SUPPLICANT_FILE`), next to `SERVE.BIN`.
pub const SUPPLICANT: &str = "WPASUP";
const POLL: Duration = Duration::from_millis(500);
/// Longer than the script takes to end from any of its steps.
const SCRIPT: Duration = Duration::from_secs(60);
/// The pause after a start of the access point that failed.
const RETRY: Duration = Duration::from_secs(5);
/// How long the supplicant takes to end.
const END: Duration = Duration::from_secs(3);

/// Whether a script of an earlier service still runs, or was killed.
pub fn left() -> bool {
    Path::new(JOIN_FOLDER).exists()
}

/// Wait until the camera is on no other network: its access point is back, or
/// the person turned the wireless LAN off.
pub fn wait() {
    let start = Instant::now();
    while !lan_off() && !runs() {
        // A script that runs brings the access point back itself.
        if start.elapsed() < SCRIPT && !processes("join.sh").is_empty() {
            std::thread::sleep(POLL);
            continue;
        }
        restore();
        if !runs() {
            std::thread::sleep(RETRY);
        }
    }
}

fn lan_off() -> bool {
    fs::read_to_string("/tmp/wlan_mode").is_ok_and(|mode| mode.trim() == "off")
}
/// Whether the camera's `hostapd` has the interface.
fn runs() -> bool {
    shell("hostapd_cli status")
}
/// The end of `JOIN.SH`, after a script that was killed.
fn restore() {
    // The interface stays busy until the supplicant is gone.
    let start = Instant::now();
    loop {
        let mut supplicants = processes(SUPPLICANT);
        // The hidden access point of AirDrop on GR IV.
        supplicants.extend(processes("wpa.conf"));
        if supplicants.is_empty() || start.elapsed() >= END {
            break;
        }
        for id in supplicants {
            shell(&format!("kill -9 {id}"));
        }
        std::thread::sleep(POLL);
    }
    shell("iw dev grkitmon del");
    shell("ifconfig wlan0 down");
    shell("ifconfig mlan0 down");
    shell("stop_wlan.sh ap");
    if !lan_off() {
        shell("start_wlan.sh ap");
    }
    remove_folder();
}
/// Delete `JOIN_FOLDER`. On GR IV it is a file system of its own.
pub fn remove_folder() {
    shell(&format!("umount -l {JOIN_FOLDER}"));
    let _ = fs::remove_dir_all(JOIN_FOLDER);
}
/// Whether `command` succeeds. The shell finds the programs of the camera: the
/// service has no `PATH`.
fn shell(command: &str) -> bool {
    Command::new("/bin/sh")
        .args(["-c", command])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .is_ok_and(|status| status.success())
}
/// The IDs of the processes that run the file `name` of `JOIN_FOLDER`. A
/// process that ended has no command line.
fn processes(name: &str) -> Vec<String> {
    let file = format!("{JOIN_FOLDER}/{name}");
    let runs = |id: &String| {
        fs::read(format!("/proc/{id}/cmdline")).is_ok_and(|line| {
            line.split(|byte| *byte == 0)
                .any(|part| part == file.as_bytes())
        })
    };
    #[allow(clippy::disallowed_methods, reason = "/proc is not on the card")]
    let Ok(folder) = fs::read_dir("/proc") else {
        return Vec::new();
    };
    folder
        .flatten()
        .filter_map(|process| process.file_name().into_string().ok())
        .filter(runs)
        .collect()
}
