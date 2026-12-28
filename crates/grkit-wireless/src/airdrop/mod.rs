//! An Apple device that takes photos with AirDrop. There is no network: the
//! camera finds the device over the air (`link`), after a Bluetooth
//! advertisement woke its receiver (`wake`). Everyone near the camera can
//! answer with any name, so the photos go only to the name that the person
//! chose, and the person accepts them there.

mod archive;
#[cfg(target_os = "linux")]
mod link;
#[cfg(target_os = "linux")]
mod radio;
#[cfg(any(target_os = "linux", test))]
mod relay;
#[cfg(target_os = "linux")]
mod sys;
#[cfg(any(target_os = "linux", test))]
mod tcp;
#[cfg(any(target_os = "linux", test))]
mod tune;
#[cfg(target_os = "linux")]
mod tunnel;
#[cfg(target_os = "linux")]
mod wake;
/// The program runs on the camera only.
#[cfg(not(target_os = "linux"))]
mod link {
    pub struct Link;
    impl Link {
        pub fn open(_: &str) -> anyhow::Result<Self> {
            anyhow::bail!("no radio")
        }
        pub fn index(&self) -> u32 {
            0
        }
        pub fn peers(&self) -> anyhow::Result<Vec<owly_awdl::MacAddr>> {
            Ok(Vec::new())
        }
        pub fn keep_awake(&self, _: owly_awdl::MacAddr) {}
        pub fn close(self) -> String {
            String::new()
        }
    }
}
#[cfg(not(target_os = "linux"))]
mod wake {
    pub struct Wake;
    impl Wake {
        pub fn start() -> Self {
            Self
        }
        pub fn hold(&self) {}
    }
}

use crate::{
    card::Card,
    page::{percent, Devices, Dialog, End, Step, CHOOSE},
    send::{name, numbered, Batch},
    tls::{self, Peer, Stream},
};
use anyhow::{bail, ensure, Context, Result};
use grkit_core::abi::*;
use link::Link;
use owly_airdrop::proto::{
    archive::compress::Compressor,
    messages::{AskFile, Offer},
    sender::{
        discover_request, parse_discover_response, uti, Action, Config, Outcome, ResponseReader,
        Transfer,
    },
};
use owly_awdl::MacAddr;
use std::{
    collections::HashSet,
    io::{ErrorKind, Read, Write},
    net::{SocketAddr, SocketAddrV6},
    sync::mpsc,
    time::{Duration, Instant},
};
use wake::Wake;

/// The name of a device without one.
const NAME_EMPTY: &str = "AirDrop";
const PORT: u16 = 8770;
const TICK: Duration = Duration::from_millis(200);
/// A device is on the channel of the camera for a small part of each second:
/// a step of a connection takes long. A Mac got a request 11.5 s after the
/// GR III sent it.
const CONNECT: Duration = Duration::from_secs(20);
const CONNECT_TRIES: u32 = 3;
/// How long the camera looks for devices at most, and at least for others after
/// the first. Between the two, it waits for the name of each device it heard: a
/// Mac takes about 10 s, an iPhone on a 5 GHz network took 44 s.
const FIND: Duration = Duration::from_secs(75);
const FIND_OTHERS: Duration = Duration::from_secs(10);
/// The shortest time from one question to a device to the next.
const AGAIN: Duration = Duration::from_secs(1);
/// How long the person has to accept the photos on the device.
const ACCEPT: Duration = Duration::from_secs(120);
/// How long a device can take nothing of the photos.
const STALL: Duration = Duration::from_secs(30);

struct Found {
    device: MacAddr,
    name: String,
}

fn address(link: &Link, device: MacAddr) -> SocketAddr {
    SocketAddrV6::new(device.link_local(), PORT, 0, link.index()).into()
}

/// The name of the device at `address`.
fn discover(address: SocketAddr) -> Result<String> {
    let mut stream = tls::open(address, Peer::Any, CONNECT)?;
    stream.write_all(&discover_request())?;
    stream.flush()?;
    let (mut reader, mut block) = (ResponseReader::new(), [0; 4096]);
    let answer = loop {
        let count = stream.read(&mut block)?;
        if count == 0 {
            break reader.receive_eof()?;
        }
        if let Some(answer) = reader.receive(&block[..count])? {
            break answer;
        }
    };
    let receiver = parse_discover_response(&answer).context("no name")?;
    Ok(name(&receiver.computer_name, "", NAME_EMPTY))
}

/// The device that the person chooses from those that give their name. All are
/// asked at the same time, as each answer takes seconds.
fn choose(
    link: &Link,
    waiting: Step,
    page: &mut dyn Dialog,
    log: &mut dyn FnMut(&str),
) -> Result<MacAddr> {
    let start = Instant::now();
    let (answer, answers) = mpsc::channel();
    let mut asked: HashSet<MacAddr> = HashSet::new();
    let mut found: Vec<Found> = Vec::new();
    let (mut first, mut failures, mut ended) = (None, 0, false);
    let show = |found: &[Found], ended| Devices {
        names: found.iter().map(|found| found.name.clone()).collect(),
        away: false,
        ended,
    };
    page.show(show(&found, ended));
    loop {
        page.report(waiting)?;
        if let Some(name) = page.chosen() {
            if let Some(chosen) = found.iter().find(|found| found.name == name) {
                return Ok(chosen.device);
            }
            // The choice is older than this search, which can still find it.
            ensure!(!ended, End::Failed(WIRELESS_DETAIL_NO_RECEIVER));
        }
        if !ended {
            for device in link.peers()? {
                if !asked.insert(device) {
                    continue;
                }
                let (address, answer) = (address(link, device), answer.clone());
                std::thread::spawn(move || {
                    let start = Instant::now();
                    let name = discover(address);
                    let time = start.elapsed();
                    // A device that refuses does so at once.
                    if name.is_err() {
                        std::thread::sleep(AGAIN.saturating_sub(time));
                    }
                    let _ = answer.send((device, name, time));
                });
            }
            let all = asked.len() == found.len()
                && first.is_some_and(|first: Instant| first.elapsed() >= FIND_OTHERS);
            if all || start.elapsed() >= FIND {
                ended = true;
                log(&format!(
                    "{} devices, {} without a name, {failures} failures",
                    found.len(),
                    asked.len() - found.len()
                ));
                page.show(show(&found, ended));
            }
        }
        ensure!(
            start.elapsed() < FIND + CHOOSE,
            End::Failed(WIRELESS_DETAIL_CHOOSE)
        );
        match answers.recv_timeout(TICK) {
            Ok((device, Ok(name), _)) => {
                log(&format!("{device} answers"));
                first.get_or_insert_with(Instant::now);
                if found.len() < WIRELESS_RECEIVERS {
                    let name = numbered(&name, NAME_EMPTY, |name| {
                        found.iter().any(|other| other.name == name)
                    });
                    found.push(Found { device, name });
                    page.show(show(&found, ended));
                }
            }
            // It is asked again while it is there.
            Ok((device, Err(error), time)) => {
                log(&format!(
                    "{device} fails after {:.1} s: {error:#}",
                    time.as_secs_f32()
                ));
                asked.remove(&device);
                failures += 1;
            }
            Err(_) => {}
        }
    }
}

/// Send the photos of `batch` to the device that the person chooses. It takes
/// all or none.
pub fn send(
    card: &Card,
    batch: Batch,
    page: &mut dyn Dialog,
    log: &mut dyn FnMut(&str),
) -> Result<()> {
    let link = Link::open(batch.camera)?;
    let wake = Wake::start();
    let waiting = Step::Searching(batch.photos.len() as u32);
    let result = choose(&link, waiting, page, log).and_then(|device| {
        // Another advertisement could disturb the question on the device.
        wake.hold();
        // The person can take long to accept.
        link.keep_awake(device);
        transfer(address(&link, device), card, batch, page, log)
    });
    log(&link.close());
    result
}

fn connect(address: SocketAddr, page: &mut dyn Dialog) -> Result<Stream> {
    let mut tries = 1;
    loop {
        page.report(Step::Connecting)?;
        match tls::open(address, Peer::Any, CONNECT) {
            Err(_) if tries < CONNECT_TRIES => tries += 1,
            result => return result,
        }
    }
}

fn transfer(
    address: SocketAddr,
    card: &Card,
    Batch {
        camera,
        photos,
        sent,
    }: Batch,
    page: &mut dyn Dialog,
    log: &mut dyn FnMut(&str),
) -> Result<()> {
    let total = photos.len() as u32;
    let items = archive::items(photos);
    let offer = Offer::Files(
        items
            .iter()
            .map(|item| AskFile {
                name: item.name.clone(),
                file_type: uti(&item.name, false).into(),
                size: Some(item.photo.size),
                bom_path: format!("./{}", item.name),
                is_directory: false,
            })
            .collect(),
    );
    let mut stream = connect(address, page)?;
    #[cfg(target_os = "linux")]
    {
        use std::os::fd::AsRawFd;
        sys::set_send_buffer(stream.sock.as_raw_fd(), 512 * 1024);
    }
    // From here each read ends soon, so that the person can stop.
    stream.sock.set_read_timeout(Some(TICK))?;
    stream.sock.set_write_timeout(Some(STALL))?;
    let id = random::<16>()?;
    let mut config = Config::new(camera, hex(&random::<6>()?));
    config.model_name = camera.into();
    config.ask_timeout = ACCEPT;
    let length = archive::length(&items);
    let upload = Some((Compressor::DvZip, length));
    let mut transfer = Transfer::new(&config, &uuid(id), &offer, upload);
    let (mut accepted, mut end) = (false, None);
    let mut block = [0; 4096];
    loop {
        while let Some(action) = transfer.poll() {
            match action {
                Action::Transmit(bytes) => {
                    stream.write_all(&bytes)?;
                    stream.flush()?;
                    log("asked");
                }
                Action::SetTimer(after) => end = after.map(|after| Instant::now() + after),
                Action::Accepted => {
                    accepted = true;
                    log("accepted");
                }
                Action::SendUpload(head) => {
                    let start = Instant::now();
                    stream.write_all(&head)?;
                    let mut left = length;
                    archive::write(card, &items, &mut |piece, done| {
                        let gone = (length - left).saturating_sub(tls::unsent(&stream.sock));
                        page.report(Step::Sending {
                            done,
                            total,
                            percent: percent(gone, length),
                        })?;
                        left = left.checked_sub(piece.len() as u64).context("length")?;
                        stream.write_all(piece)?;
                        Ok(())
                    })?;
                    ensure!(left == 0, "length");
                    stream.flush()?;
                    log(&format!(
                        "{length} bytes, {:.1} s",
                        start.elapsed().as_secs_f32()
                    ));
                    transfer.upload_sent();
                }
                Action::Done(Outcome::Delivered) => {
                    photos.iter().for_each(sent);
                    page.report(Step::Sending {
                        done: total,
                        total,
                        percent: percent(length, length),
                    })?;
                    return Ok(());
                }
                Action::Done(Outcome::Declined) => bail!(End::Failed(WIRELESS_DETAIL_DECLINED)),
                Action::Done(Outcome::Failed(why)) => bail!("the device answers: {why}"),
            }
        }
        page.report(if accepted {
            Step::Sending {
                done: 0,
                total,
                percent: percent(length, length),
            }
        } else {
            Step::Accept
        })?;
        ensure!(
            end.is_none_or(|end| Instant::now() < end),
            "the device does not answer"
        );
        match stream.read(&mut block) {
            Ok(0) => transfer.receive_eof(),
            Ok(count) => transfer.receive(&block[..count]),
            Err(error) => match error.kind() {
                ErrorKind::WouldBlock | ErrorKind::TimedOut | ErrorKind::Interrupted => {}
                // A device can leave out the end of the encryption.
                ErrorKind::UnexpectedEof => transfer.receive_eof(),
                _ => return Err(error.into()),
            },
        }
    }
}

pub fn random<const N: usize>() -> Result<[u8; N]> {
    let mut bytes = [0; N];
    ring::rand::SecureRandom::fill(&ring::rand::SystemRandom::new(), &mut bytes)
        .ok()
        .context("no random numbers")?;
    Ok(bytes)
}
fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}
/// A random UUID, of version 4.
fn uuid(mut bytes: [u8; 16]) -> String {
    bytes[6] = bytes[6] & 0x0f | 0x40;
    bytes[8] = bytes[8] & 0x3f | 0x80;
    let digits = hex(&bytes).to_uppercase();
    [
        &digits[..8],
        &digits[8..12],
        &digits[12..16],
        &digits[16..20],
        &digits[20..],
    ]
    .join("-")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_uuid_tells_its_version() {
        assert_eq!(uuid([0xff; 16]), "FFFFFFFF-FFFF-4FFF-BFFF-FFFFFFFFFFFF");
    }
}
