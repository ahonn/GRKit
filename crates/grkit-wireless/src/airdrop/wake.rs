//! The Bluetooth advertisement of a sender, which makes the Apple devices
//! near the camera turn their receiver on. The Bluetooth service of the camera
//! keeps running next to it. It holds the port of the chip, and the chip has
//! one advertisement: that of the camera is gone meanwhile. The service writes
//! its advertisement only when it starts, so this program has to put it back.

use owly_airdrop::proto::ble::Advert;
use std::{
    fs::{self, File, OpenOptions},
    io::{self, Write},
    os::{fd::AsRawFd, unix::fs::OpenOptionsExt},
    path::Path,
    sync::{
        atomic::{AtomicBool, Ordering::SeqCst},
        Arc,
    },
    thread::JoinHandle,
    time::Duration,
};

const PORT: &str = "/dev/ttyUSI1";
/// The commands of the chip.
const PARAMETERS: u16 = 0x2006;
const DATA: u16 = 0x2008;
const ENABLE: u16 = 0x200a;
const STEP: Duration = Duration::from_millis(60);
/// A device can miss an advertisement, and takes each only once: a new one goes
/// out this often. After the first ones there is also a pause, in which a
/// device forgets the last.
const AGAIN: Duration = Duration::from_secs(12);
const PAUSE: Duration = Duration::from_secs(6);
const WITHOUT_PAUSE: u8 = 5;
/// Every 100 ms, on each channel, as an Apple device does.
const SENDER: [u8; 15] = [0xa0, 0, 0xa0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 7, 0];
/// What the service of the camera uses while it waits for a phone: every 211
/// to 319 ms, with its Camera Information service, by which the apps find the
/// camera. The service also gives the power of the chip, which no app needs.
const CAMERA: [u8; 15] = [0x52, 1, 0xfe, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 7, 0];
const CAMERA_SERVICE: [u8; 16] = [
    0xf1, 0xcf, 0x7c, 0x8e, 0xa4, 0x66, 0xb6, 0xb5, 0x50, 0x4c, 0xcc, 0x74, 0xc5, 0xd1, 0x5e, 0x9a,
];

#[derive(Default)]
struct Wanted {
    hold: AtomicBool,
    end: AtomicBool,
}
pub struct Wake {
    wanted: Arc<Wanted>,
    thread: Option<JoinHandle<()>>,
}
impl Wake {
    pub fn start() -> Self {
        let wanted = Arc::new(Wanted::default());
        let shared = Arc::clone(&wanted);
        let thread = std::thread::spawn(move || {
            let ended = || shared.end.load(SeqCst);
            let sleep = |time: Duration| {
                for _ in 0..time.as_millis() / STEP.as_millis() {
                    if ended() {
                        break;
                    }
                    std::thread::sleep(STEP);
                }
            };
            let mut number = 0;
            while !ended() {
                if !shared.hold.load(SeqCst) {
                    let _ = advertise(number, &sleep);
                    number = number.wrapping_add(1);
                }
                sleep(AGAIN);
            }
        });
        Self {
            wanted,
            thread: Some(thread),
        }
    }
    /// Keep the advertisement of now.
    pub fn hold(&self) {
        self.wanted.hold.store(true, SeqCst);
    }
}
impl Drop for Wake {
    fn drop(&mut self) {
        self.wanted.end.store(true, SeqCst);
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
        // Without Bluetooth, the data is there for when it comes on.
        if restore().is_ok() && bluetooth_is_on() {
            let _ = command(ENABLE, &[1]);
        }
    }
}

fn advertise(number: u8, sleep: &dyn Fn(Duration)) -> io::Result<()> {
    command(ENABLE, &[0])?;
    if number >= WITHOUT_PAUSE {
        sleep(PAUSE);
    }
    std::thread::sleep(STEP);
    fill(&SENDER, &sender(number))?;
    command(ENABLE, &[1])
}
fn restore() -> io::Result<()> {
    command(ENABLE, &[0])?;
    std::thread::sleep(STEP);
    fill(&CAMERA, &camera())
}
/// Give the chip an advertisement. It takes one only while it sends none.
fn fill(parameters: &[u8], data: &[u8]) -> io::Result<()> {
    command(PARAMETERS, parameters)?;
    std::thread::sleep(STEP);
    command(DATA, data)?;
    std::thread::sleep(STEP);
    Ok(())
}
/// The service has the port open only while Bluetooth is on. The settings of
/// the port do not tell: they stay when Bluetooth goes off.
fn bluetooth_is_on() -> bool {
    let entries = |path: &Path| fs::read_dir(path).into_iter().flatten().flatten();
    entries(Path::new("/proc"))
        .flat_map(|process| entries(&process.path().join("fd")))
        .any(|file| fs::read_link(file.path()).is_ok_and(|path| path == Path::new(PORT)))
}
/// The data of the maker Apple.
fn sender(number: u8) -> [u8; 32] {
    let advert = Advert::anonymous([0x47, 0x52, number]).manufacturer_data();
    let mut field = vec![advert.len() as u8 + 3, 0xff, 0x4c, 0];
    field.extend(advert);
    data(&field)
}
/// A part of the list of services with 128 bits.
fn camera() -> [u8; 32] {
    let mut field = vec![17, 6];
    field.extend(CAMERA_SERVICE);
    data(&field)
}
/// The length of the advertisement, and its 31 bytes: the flags and `field`.
fn data(field: &[u8]) -> [u8; 32] {
    let mut bytes = vec![2, 1, 6];
    bytes.extend(field);
    let mut data = [0; 32];
    data[0] = bytes.len() as u8;
    data[1..=bytes.len()].copy_from_slice(&bytes);
    data
}
fn command(code: u16, parameters: &[u8]) -> io::Result<()> {
    let mut bytes = vec![1];
    bytes.extend(code.to_le_bytes());
    bytes.push(parameters.len() as u8);
    bytes.extend(parameters);
    port()?.write_all(&bytes)
}
/// Until Bluetooth is on for the first time, the port has the settings of a
/// terminal, which put a byte before each 0x0a: the chip then loses its place
/// in the commands, also in those that turn Bluetooth on later.
fn port() -> io::Result<File> {
    let port = OpenOptions::new()
        .write(true)
        .custom_flags(libc::O_NOCTTY | libc::O_NONBLOCK)
        .open(PORT)?;
    // SAFETY: zero is a value of each field, the first call fills them, and the
    // port is open.
    unsafe {
        let mut settings: libc::termios = std::mem::zeroed();
        if libc::tcgetattr(port.as_raw_fd(), &mut settings) != 0 {
            return Err(io::Error::last_os_error());
        }
        if settings.c_oflag & libc::OPOST != 0 {
            libc::cfmakeraw(&mut settings);
            if libc::tcsetattr(port.as_raw_fd(), libc::TCSANOW, &settings) != 0 {
                return Err(io::Error::last_os_error());
            }
        }
    }
    Ok(port)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_advertisements_fit() {
        let data = sender(3);
        assert_eq!(data[..9], [27, 2, 1, 6, 0x17, 0xff, 0x4c, 0, 5]);
        assert_eq!(data[11..14], [0x47, 0x52, 3]);
        let data = camera();
        assert_eq!(data[..8], [21, 2, 1, 6, 17, 6, 0xf1, 0xcf]);
        assert_eq!(
            data[19..],
            [0xd1, 0x5e, 0x9a, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0][..]
        );
    }
}
