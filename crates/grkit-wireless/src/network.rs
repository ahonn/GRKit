//! The network of the person, or the cell of AirDrop: `JOIN.SH` leaves the access
//! point of the camera, joins the network with our `wpa_supplicant`, and brings
//! the access point back.
//! The camera finds the networks around it while its access point runs.

use crate::{
    chip::{self, Chip},
    page::{End, Settings},
};
use anyhow::{bail, ensure, Context, Result};
use grkit_core::abi::{WIRELESS_DETAIL_NETWORK, WIRELESS_DETAIL_PASSWORD, WIRELESS_NETWORKS};
use grkit_serve::access_point::{self, JOIN_FOLDER, SUPPLICANT};
use std::{
    fs,
    io::{BufRead, BufReader, Write},
    os::unix::fs::{DirBuilderExt, OpenOptionsExt},
    path::Path,
    process::{Child, Command, Stdio},
    sync::mpsc::{Receiver, RecvTimeoutError},
    time::{Duration, Instant},
};

const STEP: Duration = Duration::from_millis(500);
/// How long the access point can take to come back.
const RESTORE: Duration = Duration::from_secs(30);

pub struct Network {
    script: Child,
    lines: Receiver<String>,
}
impl Network {
    /// Start the script that joins the network of `settings`.
    pub fn start(settings: &Settings, package: &Path) -> Result<Self> {
        let folder = Path::new(JOIN_FOLDER);
        let nxp = Chip::of_camera() == Chip::Nxp;
        let conf = match (settings.airdrop, nxp) {
            (true, false) => CELL.to_owned(),
            (true, true) => hidden(chip::cell_channel(), crate::airdrop::random()?),
            (false, _) => configuration(settings)?,
        };
        // A script that was killed leaves its folder.
        access_point::remove_folder();
        fs::DirBuilder::new().mode(0o700).create(folder)?;
        if nxp {
            programs_run(folder)?;
        }
        let file = |name: &str, mode: u32, bytes: &[u8]| -> Result<()> {
            fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .mode(mode)
                .open(folder.join(name))?
                .write_all(bytes)?;
            Ok(())
        };
        let supplicant = fs::read(package.join(SUPPLICANT)).context("no supplicant")?;
        file(SUPPLICANT, 0o700, &supplicant)?;
        file("wpa.conf", 0o600, conf.as_bytes())?;
        file("dhcp.sh", 0o700, include_bytes!("DHCP.SH"))?;
        file("join.sh", 0o700, include_bytes!("JOIN.SH"))?;
        let mut script = Command::new("/bin/sh")
            .arg(folder.join("join.sh"))
            .arg(folder)
            .args(settings.airdrop.then_some("cell"))
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()?;
        let output = script.stdout.take().context("no output")?;
        let (send, lines) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            for line in BufReader::new(output).lines().map_while(Result::ok) {
                if send.send(line).is_err() {
                    break;
                }
            }
        });
        Ok(Self { script, lines })
    }
    /// Wait until the camera is on the network. `step` runs meanwhile, and
    /// its error ends the join. `log` takes the lines of the script.
    pub fn join(
        &self,
        step: &mut dyn FnMut() -> Result<(), End>,
        log: &mut dyn FnMut(&str),
    ) -> Result<()> {
        loop {
            step()?;
            match self.lines.recv_timeout(STEP) {
                Ok(line) => {
                    log(&line);
                    if line == "joined" {
                        return Ok(());
                    }
                    match line.strip_prefix("failed: ") {
                        Some("wrong password") => bail!(End::Failed(WIRELESS_DETAIL_PASSWORD)),
                        Some("network not found") => bail!(End::Failed(WIRELESS_DETAIL_NETWORK)),
                        Some(_) => bail!("join the network"),
                        None => {}
                    }
                }
                Err(RecvTimeoutError::Timeout) => {}
                Err(RecvTimeoutError::Disconnected) => bail!("the join ended"),
            }
        }
    }
    /// Bring the access point back, and wait for it.
    pub fn leave(mut self, log: &mut dyn FnMut(&str)) {
        self.end();
        while let Ok(line) = self.lines.recv_timeout(STEP) {
            log(&line);
        }
    }
    /// The end of its input ends the script, which restores the access point.
    /// The signal ends a join that still runs.
    fn end(&mut self) {
        if self.script.stdin.take().is_none() {
            return;
        }
        #[cfg(target_os = "linux")]
        // SAFETY: the child is not collected yet, so its ID is its own.
        unsafe {
            libc::kill(self.script.id() as libc::pid_t, libc::SIGTERM);
        }
        let end = Instant::now() + RESTORE;
        while matches!(self.script.try_wait(), Ok(None)) && Instant::now() < end {
            std::thread::sleep(Duration::from_millis(100));
        }
    }
}
impl Drop for Network {
    fn drop(&mut self) {
        self.end();
    }
}

pub const WL: &str = "/usr/sbin/wl";
/// How long the Wi-Fi chip looks for networks in one scan.
const SCAN: Duration = Duration::from_secs(4);
/// One scan can miss a network, so a search joins the networks of some.
const SCANS: u32 = 2;

/// The signal and the rate of the connection, for the log.
pub fn quality() -> String {
    if Chip::of_camera() == Chip::Nxp {
        let text = chip::output(chip::IW, &["dev", chip::STATION, "link"]).unwrap_or_default();
        let wanted = |line: &&str| {
            ["freq", "signal", "tx bitrate"]
                .iter()
                .any(|key| line.starts_with(key))
        };
        return text
            .lines()
            .map(str::trim)
            .filter(wanted)
            .collect::<Vec<_>>()
            .join(", ");
    }
    ["rssi", "rate"]
        .map(|what| {
            let output = Command::new(WL).arg(what).stdin(Stdio::null()).output();
            output.map_or_else(
                |_| String::new(),
                |output| format!("{what} {}", String::from_utf8_lossy(&output.stdout).trim()),
            )
        })
        .join(", ")
}
/// An access point that a scan found.
#[derive(Clone)]
struct Found {
    signal: i32,
    /// The channel or the frequency, as the tool of the chip writes it.
    channel: String,
    name: String,
    /// JOIN.SH joins the networks with a WPA2 password.
    joins: bool,
}

/// The names of the networks that the camera can join, the strongest first.
/// `log` takes each access point of each scan.
pub fn scan(log: &mut dyn FnMut(&str)) -> Vec<String> {
    let mut all = Vec::new();
    for number in 1..=SCANS {
        let found = scan_once();
        log(&match &found {
            Some(found) => format!("scan {number}: {} access points", found.len()),
            None => format!("scan {number} did not run"),
        });
        for one in found.into_iter().flatten() {
            let Found {
                signal,
                channel,
                name,
                joins,
            } = &one;
            let other = if *joins { "" } else { ", not WPA2" };
            log(&format!("{signal} dBm, {channel}{other}: {name}"));
            all.push(one);
        }
    }
    strongest(all)
}
/// None when the chip refused the scan.
fn scan_once() -> Option<Vec<Found>> {
    if Chip::of_camera() == Chip::Nxp {
        // The scan needs the interface, which the camera does not use.
        let _ = chip::output("/sbin/ifconfig", &[chip::STATION, "up"]);
        let text = chip::output(chip::IW, &["dev", chip::STATION, "scan"]);
        return text.map(|text| iw_networks(&text));
    }
    let run = |command: &str| Command::new(WL).arg(command).stdin(Stdio::null()).output();
    run("scan").ok().filter(|output| output.status.success())?;
    std::thread::sleep(SCAN);
    run("scanresults")
        .ok()
        .map(|output| networks(&String::from_utf8_lossy(&output.stdout)))
}
/// The access points in the text of `wl scanresults`: a block for each, which
/// starts with its name.
fn networks(text: &str) -> Vec<Found> {
    let mut found = Vec::new();
    for block in format!("\n{text}").split("\nSSID: \"").skip(1) {
        let mut lines = block.lines();
        let name = lines.next().and_then(|line| line.rsplit_once('"'));
        let Some(name) = name.and_then(|(name, _)| unescape(name)) else {
            continue;
        };
        let (mut signal, mut rsn, mut wpa2) = (i32::MIN, false, false);
        let mut channel = String::new();
        for line in lines {
            if let Some((_, rest)) = line.split_once("RSSI: ") {
                signal = rest
                    .split(' ')
                    .next()
                    .and_then(|number| number.parse().ok())
                    .unwrap_or(signal);
            }
            if let Some((_, rest)) = line.split_once("\tChannel: ") {
                channel = format!("channel {}", rest.trim());
            }
            // The fields of a part of the block are indented.
            if !line.starts_with(char::is_whitespace) {
                rsn = line.starts_with("RSN");
            }
            wpa2 |= rsn && line.contains("AKM Suites") && line.contains("WPA2-PSK");
        }
        found.push(Found {
            signal,
            channel,
            name,
            joins: wpa2,
        });
    }
    found
}
/// The access points in the text of `iw scan`: a block for each access point, whose
/// fields are indented.
fn iw_networks(text: &str) -> Vec<Found> {
    let mut found = Vec::new();
    for block in format!("\n{text}").split("\nBSS ").skip(1) {
        let (mut signal, mut name, mut rsn, mut wpa2) = (i32::MIN, None, false, false);
        let mut channel = String::new();
        for line in block.lines().skip(1) {
            if let Some(field) = line
                .strip_prefix('\t')
                .filter(|field| !field.starts_with('\t'))
            {
                rsn = field.starts_with("RSN:");
                if let Some(text) = field.strip_prefix("SSID: ") {
                    name = unescape(text);
                } else if let Some(text) = field.strip_prefix("freq: ") {
                    channel = format!("{} MHz", text.trim());
                } else if let Some(text) = field.strip_prefix("signal: ") {
                    let whole = text.split(['.', ' ']).next();
                    signal = whole.and_then(|text| text.parse().ok()).unwrap_or(signal);
                }
            }
            let suites = line.split_once("Authentication suites:");
            wpa2 |= rsn && suites.is_some_and(|(_, all)| all.split(' ').any(|one| one == "PSK"));
        }
        if let Some(name) = name {
            found.push(Found {
                signal,
                channel,
                name,
                joins: wpa2,
            });
        }
    }
    found
}
fn strongest(mut found: Vec<Found>) -> Vec<String> {
    found.retain(|one| one.joins && (1..=32).contains(&one.name.encode_utf16().count()));
    found.sort_by_key(|one| std::cmp::Reverse(one.signal));
    let mut networks: Vec<String> = Vec::new();
    for Found { name, .. } in found {
        // A network has a block for each of its access points.
        if networks.len() < WIRELESS_NETWORKS && !networks.contains(&name) {
            networks.push(name);
        }
    }
    networks
}
/// `wl` and `iw` write a byte that is not printable ASCII as `\xHH`. `wl` writes a
/// backslash twice. None for a name that is not UTF-8, or that has control characters.
fn unescape(text: &str) -> Option<String> {
    let mut bytes = Vec::new();
    let mut rest = text.as_bytes();
    while let Some((&byte, after)) = rest.split_first() {
        rest = after;
        if byte != b'\\' {
            bytes.push(byte);
        } else if let Some(after) = rest.strip_prefix(b"\\") {
            bytes.push(byte);
            rest = after;
        } else {
            let digits = rest.strip_prefix(b"x")?;
            let hex = std::str::from_utf8(digits.get(..2)?).ok()?;
            bytes.push(u8::from_str_radix(hex, 16).ok()?);
            rest = &digits[2..];
        }
    }
    String::from_utf8(bytes)
        .ok()
        .filter(|name| !name.chars().any(char::is_control))
}

/// The ad-hoc cell of AirDrop, with the address that each Apple device uses, on
/// the only channel of it that the camera can use. No Apple device sends beacons
/// with this address, and an iPhone next to such beacons can lose its Wi-Fi, so
/// the cell sends one only every 10 s, the longest time that Linux takes.
const CELL: &str = "ap_scan=2\nnetwork={\nssid=\"grkit\"\nmode=1\nfrequency=2437\n\
    bssid=00:25:00:ff:94:73\nfixed_freq=1\nbeacon_int=10000\nkey_mgmt=NONE\n}\n";

/// The access point of GR IV in place of the cell, for `hostapd` of the camera.
/// Nobody can join it: its name is hidden, and nobody knows its password.
fn hidden(channel: u8, random: [u8; 16]) -> String {
    let password: String = random.iter().map(|byte| format!("{byte:02x}")).collect();
    let mode = if channel > 14 { 'a' } else { 'g' };
    format!(
        "interface=uap0\ndriver=nl80211\nctrl_interface={JOIN_FOLDER}/hostapd\nssid=grkit\n\
         ignore_broadcast_ssid=1\nhw_mode={mode}\nchannel={channel}\nieee80211n=1\nwmm_enabled=1\n\
         beacon_int=1000\nwpa=2\nwpa_key_mgmt=WPA-PSK\nrsn_pairwise=CCMP\nwpa_passphrase={password}\n"
    )
}
/// Nothing in the RAM of GR IV can run as a program, so the folder gets a file
/// system of its own. `access_point::remove_folder` ends it.
fn programs_run(folder: &Path) -> Result<()> {
    #[cfg(target_os = "linux")]
    {
        use std::os::unix::ffi::OsStrExt;
        let folder = std::ffi::CString::new(folder.as_os_str().as_bytes())?;
        let flags = libc::MS_NOSUID | libc::MS_NODEV;
        let (kind, options) = (c"tmpfs", c"mode=700");
        // SAFETY: each text ends with a NUL.
        let result = unsafe {
            libc::mount(
                kind.as_ptr(),
                folder.as_ptr(),
                kind.as_ptr(),
                flags,
                options.as_ptr().cast(),
            )
        };
        ensure!(
            result == 0,
            "no folder: {}",
            std::io::Error::last_os_error()
        );
    }
    let _ = folder;
    Ok(())
}

/// The configuration of the supplicant. The name goes as hexadecimal digits.
/// A password stays in quotes: the supplicant reads it up to the last quote.
fn configuration(settings: &Settings) -> Result<String> {
    let name: String = settings
        .network
        .bytes()
        .map(|byte| format!("{byte:02x}"))
        .collect();
    let password = &settings.password;
    ensure!(
        (8..=63).contains(&password.len()) && password.bytes().all(|b| (32..127).contains(&b)),
        End::Failed(WIRELESS_DETAIL_PASSWORD)
    );
    Ok(format!(
        "update_config=0\nnetwork={{\nssid={name}\npsk=\"{password}\"\nkey_mgmt=WPA-PSK WPA-PSK-SHA256\n\
         proto=RSN\nieee80211w=1\nscan_ssid=1\n}}\n"
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_list_has_the_networks_that_the_camera_can_join() {
        let block = |name: &str, signal: i32, capability: &str, security: &str| {
            format!(
                "SSID: \"{name}\"\nMode: Managed\tRSSI: {signal} dBm\tSNR: 0 dB\tnoise: -92 dBm\tChannel: 6\nBSSID: 00:11:22:33:44:55\tCapability: ESS {capability}\n{security}\n"
            )
        };
        let wpa2 = "RSN (WPA2):\n\tAKM Suites(1): WPA2-PSK \nVHT Capable:";
        let text = [
            block("far", -80, "WEP RRM", wpa2),
            block("\\xE5\\xAE\\xB6 \"a\\\\", -50, "WEP", wpa2),
            block("cafe", -60, "ShortPre", ""),
            block("far", -40, "WEP", wpa2),
            block("old", -30, "WEP", "WPA:\n\tAKM Suites(1): WPA-PSK"),
            block("office", -30, "WEP", "RSN (WPA2):\n\tAKM Suites(1): WPA2"),
            block("", -30, "WEP", wpa2),
        ]
        .concat();
        let found = networks(&text);
        assert_eq!((found.len(), &*found[0].channel), (7, "channel 6"));
        assert_eq!(strongest(found), ["far", "家 \"a\\"]);
    }

    #[test]
    fn the_list_of_iw_has_the_same_networks() {
        let block = |name: &str, signal: i32, security: &str| {
            format!(
                "BSS 00:11:22:33:44:55(on mlan0)\n\tfreq: 5745\n\tsignal: {signal}.00 dBm\n\tSSID: {name}\n{security}"
            )
        };
        let suites = |suites: &str| {
            format!("\tRSN:\t * Version: 1\n\t\t * Pairwise ciphers: CCMP\n\t\t * Authentication suites: {suites}\n\tHT capabilities:\n")
        };
        let text = [
            block("far", -80, &suites("PSK")),
            block("\\xe5\\xae\\xb6 a\\x5c", -50, &suites("PSK SAE")),
            block("cafe", -20, ""),
            block("far", -40, &suites("PSK")),
            block("new", -30, &suites("SAE")),
            block(
                "old",
                -30,
                "\tWPA:\t * Version: 1\n\t\t * Authentication suites: PSK\n",
            ),
            block("", -30, &suites("PSK")),
        ]
        .concat();
        let found = iw_networks(&text);
        assert_eq!((found.len(), &*found[0].channel), (7, "5745 MHz"));
        assert_eq!(strongest(found), ["far", "家 a\\"]);
    }

    #[test]
    fn a_configuration_holds_any_name_and_password() {
        let mut settings = Settings {
            network: "A家\"".into(),
            password: "pass \"word".into(),
            ..Settings::default()
        };
        let text = configuration(&settings).unwrap();
        assert!(text.contains("ssid=41e5aeb622\n") && text.contains("psk=\"pass \"word\"\n"));
        for bad in ["", "short", "with\nline break"] {
            settings.password = bad.into();
            assert!(configuration(&settings).is_err());
        }
    }
}
