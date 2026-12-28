//! The Wi-Fi chips of the cameras, and what differs between them outside
//! AirDrop.

use std::{
    path::Path,
    process::{Command, Stdio},
};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Chip {
    /// GR III and GR IIIx: one interface, and the tool `wl`.
    Broadcom,
    /// GR IV: an interface for the access point, another for a network of the
    /// person, and the tool `iw`.
    Nxp,
}
impl Chip {
    pub fn of_camera() -> Self {
        if Path::new("/sys/class/net/uap0").exists() {
            Self::Nxp
        } else {
            Self::Broadcom
        }
    }
}

/// The interface of GR IV that joins a network.
pub const STATION: &str = "mlan0";

/// The text of a program of the camera, or none when it failed.
pub fn output(program: &str, arguments: &[&str]) -> Option<String> {
    let mut command = Command::new(program);
    let output = command.args(arguments).stdin(Stdio::null()).output().ok()?;
    let text = String::from_utf8_lossy(&output.stdout).into_owned();
    output.status.success().then_some(text)
}
pub const IW: &str = "/usr/sbin/iw";

/// The channel of AWDL for the hidden access point of GR IV. Apple devices use
/// channel 6, and one of 44 and 149, by their region.
pub fn cell_channel() -> u8 {
    let region = output(IW, &["reg", "get"]).unwrap_or_default();
    let channels = output(IW, &["phy"]).unwrap_or_default();
    choose_channel(&region, &channels)
}
fn choose_channel(region: &str, channels: &str) -> u8 {
    let allowed = |channel: u8| {
        let mark = format!(" MHz [{channel}] ");
        channels.lines().any(|line| {
            line.contains(&mark) && !line.contains("disabled") && !line.contains("no IR")
        })
    };
    let order = if ["country GB", "country JP"]
        .iter()
        .any(|country| region.contains(country))
    {
        [44, 149]
    } else {
        [149, 44]
    };
    order
        .into_iter()
        .find(|channel| allowed(*channel))
        .unwrap_or(6)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_channel_follows_the_region() {
        let all = "\t* 2437 MHz [6] (20.0 dBm)\n\t* 5220 MHz [44] (23.0 dBm)\n\t* 5745 MHz [149] (23.0 dBm)\n";
        assert_eq!(choose_channel("country US: DFS-FCC", all), 149);
        assert_eq!(choose_channel("country GB: DFS-ETSI", all), 44);
        let off = all.replace("[149] (23.0 dBm)", "[149] (disabled)");
        assert_eq!(choose_channel("country CN: DFS-FCC", &off), 44);
        let none = off.replace("[44] (23.0 dBm)", "[44] (23.0 dBm) (no IR)");
        assert_eq!(choose_channel("country ID: DFS-ETSI", &none), 6);
        assert_eq!(choose_channel("", ""), 6);
    }
}
