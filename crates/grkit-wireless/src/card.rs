//! What the program keeps on the card, in its folder of the GRKit data
//! folder: the settings, the devices that it found, its certificate for them,
//! and the log of the last sends and searches. The settings hold
//! the password as text: the camera has no safe storage.

use crate::{
    page::{Settings, AIRDROP},
    send::Device,
};
use grkit_core::abi::{WIRELESS_FORMAT_JPEG, WIRELESS_FORMAT_RAW};
use grkit_serve::update::write_checked;
use std::{fs, io, path::PathBuf};

const FOLDER: &str = "WIRELESS";
const SETTINGS: &str = "SETTINGS.TXT";
/// A line for each device: fingerprint, address, and name.
const DEVICES: &str = "DEVICES.TXT";
const CERTIFICATE: &str = "CERT.DER";
const KEY: &str = "KEY.DER";
const LOG: &str = "LAST.LOG";
/// How many sends and searches the log keeps.
const LOGS: usize = 10;

/// A file of `DCIM`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Photo {
    pub folder: String,
    pub name: String,
    pub size: u64,
}
impl Photo {
    pub fn is_raw(&self) -> bool {
        self.name.ends_with(".DNG")
    }
}

/// What a send has from the camera: the photo that the person sends from
/// playback, and the name of the camera.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Shot {
    /// One of its files in `DCIM`, or empty for the photos with a transfer
    /// reservation.
    pub path: String,
    /// The `WIRELESS_FORMAT_*` to send, or 0 for each file of the photo.
    pub formats: u32,
    /// The Camera Name in MENU, or empty.
    pub camera: String,
}

pub struct Card {
    pub root: PathBuf,
}
impl Card {
    fn data(&self, name: &str) -> PathBuf {
        self.root
            .join(grkit_core::card::DATA_FOLDER_PATH)
            .join(FOLDER)
            .join(name)
    }
    /// The folder is there after this, before any other file is written.
    fn write(&self, name: &str, bytes: &[u8]) -> io::Result<()> {
        fs::create_dir_all(self.data(""))?;
        write_checked(&self.data(name), bytes)
    }
    pub fn path(&self, photo: &Photo) -> PathBuf {
        self.root.join("DCIM").join(&photo.folder).join(&photo.name)
    }
    /// The saved settings: a line for each text. None when the card cannot
    /// tell, so that nothing writes over them.
    pub fn settings(&self) -> Option<Settings> {
        let text = match fs::read(self.data(SETTINGS)) {
            // A text that is no UTF-8 has no setting that could be used.
            Ok(bytes) => String::from_utf8(bytes).unwrap_or_default(),
            Err(error) if error.kind() == io::ErrorKind::NotFound => String::new(),
            Err(_) => return None,
        };
        let mut lines = text.lines().map(str::to_owned);
        let mut next = || lines.next().unwrap_or_default();
        Some(Settings {
            network: next(),
            password: next(),
            receiver: next(),
            airdrop: next() == AIRDROP,
        })
    }
    pub fn save(&self, settings: &Settings) -> io::Result<()> {
        let text = format!(
            "{}\n{}\n{}\n{}\n",
            settings.network,
            settings.password,
            settings.receiver,
            settings.method()
        );
        self.write(SETTINGS, text.as_bytes())
    }
    /// The devices of the last search, or none when the card cannot tell.
    pub fn devices(&self) -> Vec<Device> {
        let text = fs::read_to_string(self.data(DEVICES)).unwrap_or_default();
        text.lines()
            .filter_map(|line| {
                let mut parts = line.splitn(3, ' ');
                Some(Device {
                    fingerprint: parts.next()?.into(),
                    address: parts.next()?.parse().ok()?,
                    name: parts.next()?.into(),
                })
            })
            .collect()
    }
    pub fn save_devices(&self, devices: &[Device]) -> io::Result<()> {
        let text: String = devices
            .iter()
            .map(|device| {
                format!(
                    "{} {} {}\n",
                    device.fingerprint, device.address, device.name
                )
            })
            .collect();
        self.write(DEVICES, text.as_bytes())
    }
    pub fn identity(&self) -> Option<(Vec<u8>, Vec<u8>)> {
        Some((
            fs::read(self.data(CERTIFICATE)).ok()?,
            fs::read(self.data(KEY)).ok()?,
        ))
    }
    pub fn save_identity(&self, certificate: &[u8], key: &[u8]) -> io::Result<()> {
        self.write(CERTIFICATE, certificate)?;
        self.write(KEY, key)
    }
    /// The files of `shot`. A photo with a RAW file and a JPEG file gives those
    /// of its formats, and both without one.
    pub fn shot(&self, shot: &Shot) -> Vec<Photo> {
        let Some((folder, name)) = shot.path.split_once('/') else {
            return Vec::new();
        };
        let stem = name.split('.').next().unwrap_or(name);
        let files = ["JPG", "DNG"].map(|kind| (folder.to_owned(), format!("{stem}.{kind}")));
        let photos = self.photos(files.into());
        let bit = |photo: &Photo| match photo.is_raw() {
            true => WIRELESS_FORMAT_RAW,
            false => WIRELESS_FORMAT_JPEG,
        };
        let chosen = |photo: &&Photo| shot.formats & bit(photo) != 0;
        if photos.len() < 2 || !photos.iter().any(|photo| chosen(&photo)) {
            return photos;
        }
        photos.iter().filter(chosen).cloned().collect()
    }
    /// The photos of `reserved` that the card has, with their sizes.
    pub fn photos(&self, reserved: Vec<(String, String)>) -> Vec<Photo> {
        let photos = reserved.into_iter().filter_map(|(folder, name)| {
            let mut photo = Photo {
                folder,
                name,
                size: 0,
            };
            photo.size = fs::metadata(self.path(&photo)).ok()?.len();
            (photo.size != 0).then_some(photo)
        });
        photos.collect()
    }
    /// Add the log of a send or a search, without the settings. An empty line
    /// is between two.
    pub fn log(&self, text: &str) {
        let _ = fs::create_dir_all(self.data(""));
        let old = fs::read_to_string(self.data(LOG)).unwrap_or_default();
        let mut logs: Vec<&str> = old.split("\n\n").map(str::trim_end).collect();
        logs.push(text.trim_end());
        logs.retain(|log| !log.is_empty());
        let kept = logs[logs.len().saturating_sub(LOGS)..].join("\n\n");
        let _ = fs::write(self.data(LOG), kept + "\n");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_reserved_photo_that_the_card_lost_does_not_wait() {
        let folder = tempfile::tempdir().unwrap();
        let card = Card {
            root: folder.path().into(),
        };
        fs::create_dir_all(folder.path().join("DCIM/100RICOH")).unwrap();
        fs::write(folder.path().join("DCIM/100RICOH/R0000001.JPG"), "aa").unwrap();
        fs::write(folder.path().join("DCIM/100RICOH/R0000002.JPG"), "").unwrap();
        let reserved = ["R0000001.JPG", "R0000002.JPG", "R0000003.JPG"];
        let reserved = reserved.map(|name| ("100RICOH".into(), name.into()));
        let photo = Photo {
            folder: "100RICOH".into(),
            name: "R0000001.JPG".into(),
            size: 2,
        };
        assert_eq!(card.photos(reserved.into()), [photo]);
    }

    #[test]
    fn the_settings_come_back() {
        let folder = tempfile::tempdir().unwrap();
        let card = Card {
            root: folder.path().into(),
        };
        assert!(card.settings().unwrap() == Settings::default());
        let settings = Settings {
            network: "A家".into(),
            password: " s p ".into(),
            receiver: "My Mac".into(),
            airdrop: true,
        };
        card.save(&settings).unwrap();
        assert!(card.settings().unwrap() == settings);
        let devices = [Device {
            fingerprint: "AB".into(),
            address: "10.0.0.2:53317".parse().unwrap(),
            name: "My Mac".into(),
        }];
        card.save_devices(&devices).unwrap();
        assert_eq!(card.devices(), devices);
        (0..=LOGS).for_each(|number| card.log(&format!("{number}\nend\n")));
        let log = fs::read_to_string(card.data(LOG)).unwrap();
        assert!(log.starts_with("1\nend\n\n2\n") && log.ends_with("\n10\nend\n"));
    }
}
