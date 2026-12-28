//! A device with LocalSend on the network: the camera finds it, and
//! sends the photos to it over protocol version 2. The connection is
//! encrypted. The fingerprint of its certificate names a device, so that the
//! photos only go to the one that the person chose.

use crate::{
    card::{Card, Photo},
    page::{percent, Devices, Dialog, End, Settings, Step, CHOOSE},
    tls::{self, fingerprint, Identity, Peer},
};
use anyhow::{bail, ensure, Context, Result};
use grkit_core::abi::*;
use serde_json::{json, Value};
use std::{
    fs,
    io::{ErrorKind, Read, Write},
    net::{Ipv4Addr, SocketAddr, SocketAddrV4, TcpListener, TcpStream, UdpSocket},
    time::{Duration, Instant},
};

const GROUP: SocketAddrV4 = SocketAddrV4::new(Ipv4Addr::new(224, 0, 0, 167), 53317);
/// The name of a device without one.
const ALIAS_EMPTY: &str = "LocalSend";
const BLOCK: usize = 256 * 1024;
const TICK: Duration = Duration::from_millis(500);
const CONNECT: Duration = Duration::from_secs(5);
const ANSWER: Duration = Duration::from_secs(30);
/// How long the person has to accept the photos on the device.
const ACCEPT: Duration = Duration::from_secs(120);
/// How long the camera looks for devices.
const FIND: Duration = Duration::from_secs(10);
/// The largest message of a device.
const MESSAGE: usize = 256 * 1024;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Device {
    pub fingerprint: String,
    pub address: SocketAddr,
    pub name: String,
}

impl Identity {
    fn of(card: &Card) -> Result<Self> {
        if let Some((certificate, key)) = card.identity() {
            return Ok(Self { certificate, key });
        }
        let key = rcgen::KeyPair::generate()?;
        let mut params = rcgen::CertificateParams::default();
        params.distinguished_name = rcgen::DistinguishedName::new();
        params
            .distinguished_name
            .push(rcgen::DnType::CommonName, "LocalSend User");
        let certificate = params.self_signed(&key)?.der().to_vec();
        let key = key.serialize_der();
        card.save_identity(&certificate, &key)
            .context("write the card")?;
        Ok(Self { certificate, key })
    }
    /// What the camera tells of itself. It takes no photos, so `port` only
    /// answers during a search.
    fn info(&self, camera: &str, port: u16, protocol: &str) -> Value {
        json!({
            "alias": camera, "version": "2.0", "deviceModel": "RICOH GR", "deviceType": "headless",
            "fingerprint": fingerprint(&self.certificate), "port": port, "protocol": protocol,
            "download": false,
        })
    }
}

struct Connection {
    stream: tls::Stream,
    host: SocketAddr,
}
impl Connection {
    fn open(device: &Device, identity: &Identity) -> Result<Self> {
        let peer = Peer::Pinned(&device.fingerprint, identity);
        let stream = tls::open(device.address, peer, CONNECT)?;
        stream.sock.set_write_timeout(Some(ANSWER))?;
        // From here each read ends soon, so that the person can stop.
        stream.sock.set_read_timeout(Some(TICK))?;
        Ok(Self {
            stream,
            host: device.address,
        })
    }
    fn head(&mut self, path: &str, kind: &str, length: u64) -> Result<()> {
        write!(
            self.stream,
            "POST /api/localsend/v2/{path} HTTP/1.1\r\nHost: {}\r\nContent-Type: {kind}\r\nContent-Length: {length}\r\n\r\n",
            self.host
        )?;
        Ok(())
    }
    /// The status and the body of the answer. `wait` runs while none comes.
    fn answer(
        &mut self,
        limit: Duration,
        wait: &mut dyn FnMut() -> Result<(), End>,
    ) -> Result<(u16, Vec<u8>)> {
        self.stream.flush()?;
        let end = Instant::now() + limit;
        let (mut bytes, mut block) = (Vec::new(), [0; 4096]);
        loop {
            if let Some(answer) = parse_answer(&bytes)? {
                return Ok(answer);
            }
            match self.stream.read(&mut block) {
                Ok(0) => bail!("the device closed the connection"),
                Ok(count) => bytes.extend_from_slice(&block[..count]),
                Err(error)
                    if matches!(error.kind(), ErrorKind::WouldBlock | ErrorKind::TimedOut) =>
                {
                    ensure!(Instant::now() < end, "the device does not answer");
                    wait()?;
                }
                Err(error) if error.kind() == ErrorKind::Interrupted => {}
                Err(error) => return Err(error.into()),
            }
            ensure!(bytes.len() <= MESSAGE, "a long answer");
        }
    }
    fn post(
        &mut self,
        path: &str,
        body: &Value,
        limit: Duration,
        wait: &mut dyn FnMut() -> Result<(), End>,
    ) -> Result<(u16, Vec<u8>)> {
        let body = body.to_string();
        self.head(path, "application/json", body.len() as u64)?;
        self.stream.write_all(body.as_bytes())?;
        self.answer(limit, wait)
    }
}

/// The header fields of an HTTP message, and where its body starts.
fn header(bytes: &[u8]) -> Option<(String, usize)> {
    let end = bytes.windows(4).position(|four| four == b"\r\n\r\n")?;
    Some((
        String::from_utf8_lossy(&bytes[..end]).to_ascii_lowercase(),
        end + 4,
    ))
}
/// The body of a complete HTTP message.
fn body(bytes: &[u8], header: &str, start: usize) -> Result<Option<Vec<u8>>> {
    let field = |name| header.lines().find_map(|line| line.strip_prefix(name));
    // LocalSend before 1.18 gives its answers in chunks.
    if field("transfer-encoding:").is_some_and(|text| text.trim() == "chunked") {
        return chunks(&bytes[start..]);
    }
    let length: usize = field("content-length:").map_or(Ok(0), |text| text.trim().parse())?;
    ensure!(length <= MESSAGE, "a long message");
    Ok(bytes.get(start..start + length).map(<[u8]>::to_vec))
}
/// The body in the chunks of `rest`, once its last chunk is there. The end of
/// that chunk counts: the next answer comes on the same connection.
fn chunks(mut rest: &[u8]) -> Result<Option<Vec<u8>>> {
    let mut body = Vec::new();
    while let Some(end) = rest.windows(2).position(|two| two == b"\r\n") {
        let size = std::str::from_utf8(&rest[..end])?;
        let size = size.split(';').next().unwrap_or_default().trim();
        let size = usize::from_str_radix(size, 16)?;
        if size == 0 {
            // The fields after the last chunk, mostly none, end with an empty line.
            let ended = rest[end..].windows(4).any(|four| four == b"\r\n\r\n");
            return Ok(ended.then_some(body));
        }
        ensure!(size <= MESSAGE - body.len(), "a long message");
        let Some(chunk) = rest.get(end + 2..end + 2 + size + 2) else {
            return Ok(None);
        };
        ensure!(chunk.ends_with(b"\r\n"), "a chunk without its end");
        body.extend_from_slice(&chunk[..size]);
        rest = &rest[end + 2 + size + 2..];
    }
    Ok(None)
}
fn parse_answer(bytes: &[u8]) -> Result<Option<(u16, Vec<u8>)>> {
    let Some((header, start)) = header(bytes) else {
        return Ok(None);
    };
    let status = header.split(' ').nth(1).context("no status")?.parse()?;
    Ok(body(bytes, &header, start)?.map(|body| (status, body)))
}

/// The device that the person chooses from those that answer an announcement of
/// the camera. Each sends an HTTP request to the port that the announcement
/// names. `known` is the device of the last send.
fn choose(
    identity: &Identity,
    camera: &str,
    known: Option<&Device>,
    waiting: Step,
    page: &mut dyn Dialog,
) -> Result<(Device, Vec<Device>)> {
    let listener = TcpListener::bind((Ipv4Addr::UNSPECIFIED, 0))?;
    listener.set_nonblocking(true)?;
    let socket = UdpSocket::bind((Ipv4Addr::UNSPECIFIED, 0))?;
    let mut info = identity.info(camera, listener.local_addr()?.port(), "http");
    let answer = info.to_string();
    info["announce"] = true.into();
    let announcement = info.to_string();
    let start = Instant::now();
    let (mut announced, mut shown) = (0, None);
    // When the search ends. A device that the person chose before its answer has
    // the whole time from then on.
    let (mut end, mut waits) = (FIND, false);
    let mut found: Vec<Device> = Vec::new();
    loop {
        let ended = start.elapsed() >= end;
        let (devices, away) = named(known, &found);
        let list = Devices {
            names: devices.iter().map(|device| device.name.clone()).collect(),
            away,
            ended,
        };
        if shown.as_ref() != Some(&list) {
            page.show(list.clone());
            shown = Some(list);
        }
        page.report(waiting)?;
        if let Some(name) = page.chosen() {
            let there = devices.iter().skip(usize::from(away));
            if let Some(device) = there.clone().find(|device| device.name == name) {
                return Ok((device.clone(), devices));
            }
            ensure!(!waits || !ended, End::Failed(WIRELESS_DETAIL_NO_RECEIVER));
            if !waits {
                (end, waits) = (start.elapsed() + FIND, true);
                continue;
            }
        }
        ensure!(
            start.elapsed() < end + CHOOSE,
            End::Failed(WIRELESS_DETAIL_CHOOSE)
        );
        // The first announcement can be lost, right after the join.
        if !ended && start.elapsed().as_secs() >= announced {
            socket
                .send_to(announcement.as_bytes(), GROUP)
                .context("search for a device")?;
            announced = start.elapsed().as_secs() + 1;
        }
        let Ok((stream, from)) = listener.accept() else {
            std::thread::sleep(Duration::from_millis(50));
            continue;
        };
        if let Some(device) = registered(stream, from, &answer) {
            if !found
                .iter()
                .any(|known| known.fingerprint == device.fingerprint)
            {
                found.push(device);
            }
        }
    }
}
/// Read the request of a device that answers, and answer it.
fn registered(mut stream: TcpStream, from: SocketAddr, answer: &str) -> Option<Device> {
    stream.set_nonblocking(false).ok()?;
    stream.set_read_timeout(Some(TICK)).ok()?;
    stream.set_write_timeout(Some(TICK)).ok()?;
    let (mut bytes, mut block) = (Vec::new(), [0; 4096]);
    let device = loop {
        if let Some((header, start)) = header(&bytes) {
            if let Some(body) = body(&bytes, &header, start).ok()? {
                break device(&body, from);
            }
        }
        let count = stream.read(&mut block).ok()?;
        if count == 0 || bytes.len() > 16 * 1024 {
            return None;
        }
        bytes.extend_from_slice(&block[..count]);
    };
    let _ = write!(
        stream,
        "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{answer}",
        answer.len()
    );
    device
}
/// The device of a register request. One without encryption cannot prove
/// who it is, so the camera does not use it.
fn device(body: &[u8], from: SocketAddr) -> Option<Device> {
    let value: Value = serde_json::from_slice(body).ok()?;
    let fingerprint = value["fingerprint"].as_str()?.to_ascii_uppercase();
    if value["protocol"] != "https"
        || fingerprint.len() != 64
        || !fingerprint.bytes().all(|byte| byte.is_ascii_hexdigit())
    {
        return None;
    }
    Some(Device {
        fingerprint,
        address: SocketAddr::new(from.ip(), value["port"].as_u64()?.try_into().ok()?),
        name: name(value["alias"].as_str().unwrap_or_default(), "", ALIAS_EMPTY),
    })
}
/// A name that fits a row of the camera, with `end` after it. `empty` stands
/// for a name without characters.
pub fn name(alias: &str, end: &str, empty: &str) -> String {
    let room = WIRELESS_TEXT_BYTES / 2 - 2 - end.len();
    let mut units = 0;
    let mut name: String = alias
        .chars()
        .filter(|c| !c.is_control())
        .take_while(|c| {
            units += c.len_utf16();
            units <= room
        })
        .collect();
    name.truncate(name.trim_end().len());
    if name.is_empty() {
        name = empty.into();
    }
    name + end
}

/// The device of the last send, as the card knows it.
fn known(settings: &Settings, card: &Card) -> Option<Device> {
    card.devices()
        .into_iter()
        .find(|device| !settings.receiver.is_empty() && device.name == settings.receiver)
}
/// The devices for the list of the camera: `known` first, also while it is away,
/// then the others in the order of their answers. No two have the same name.
fn named(known: Option<&Device>, found: &[Device]) -> (Vec<Device>, bool) {
    let mut devices: Vec<Device> = Vec::new();
    let mut away = false;
    if let Some(known) = known {
        let address = found
            .iter()
            .find(|device| device.fingerprint == known.fingerprint);
        away = address.is_none();
        devices.push(Device {
            address: address.map_or(known.address, |device| device.address),
            ..known.clone()
        });
    }
    for device in found {
        let same = |other: &Device| other.fingerprint == device.fingerprint;
        if devices.len() < WIRELESS_RECEIVERS && !devices.iter().any(same) {
            let name = numbered(&device.name, ALIAS_EMPTY, |name| {
                devices.iter().any(|other| other.name == name)
            });
            devices.push(Device {
                name,
                ..device.clone()
            });
        }
    }
    (devices, away)
}
/// `alias`, with a number after it if another device has the name.
pub fn numbered(alias: &str, empty: &str, taken: impl Fn(&str) -> bool) -> String {
    let mut text = name(alias, "", empty);
    let mut number = 1;
    while taken(&text) {
        number += 1;
        text = name(alias, &format!(" ({number})"), empty);
    }
    text
}

/// The photos of a send.
pub struct Batch<'a> {
    /// The name that the device shows for the camera.
    pub camera: &'a str,
    pub photos: &'a [Photo],
    /// Takes each photo that the device has.
    pub sent: &'a mut dyn FnMut(&Photo),
}

/// Send the photos of `batch` to the device that the person chooses.
pub fn send(
    settings: &Settings,
    card: &Card,
    batch: Batch,
    page: &mut dyn Dialog,
    log: &mut dyn FnMut(&str),
) -> Result<()> {
    let identity = Identity::of(card)?;
    let waiting = Step::Searching(batch.photos.len() as u32);
    let (device, devices) = choose(
        &identity,
        batch.camera,
        known(settings, card).as_ref(),
        waiting,
        page,
    )?;
    page.report(Step::Connecting)?;
    // LocalSend closed after its answer to the search, or the device sleeps.
    let mut lost = |error: anyhow::Error| match error.is::<End>() {
        true => error,
        false => {
            log(&format!("no connection: {error:#}"));
            End::Failed(WIRELESS_DETAIL_NO_RECEIVER).into()
        }
    };
    let mut connection = Connection::open(&device, &identity).map_err(&mut lost)?;
    // The next list has this device in its first row.
    card.save_devices(&devices).context("write the card")?;
    card.save(&Settings {
        receiver: device.name.clone(),
        ..settings.clone()
    })
    .context("write the card")?;
    let mut files = serde_json::Map::new();
    for (id, photo) in batch.photos.iter().enumerate() {
        let kind = if photo.is_raw() {
            "image/x-adobe-dng"
        } else {
            "image/jpeg"
        };
        files.insert(
            id.to_string(),
            json!({"id": id.to_string(), "fileName": photo.name, "size": photo.size, "fileType": kind}),
        );
    }
    let request =
        json!({"info": identity.info(batch.camera, GROUP.port(), "https"), "files": files});
    let (status, body) = connection
        .post("prepare-upload", &request, ACCEPT, &mut || {
            page.report(Step::Accept)
        })
        .map_err(&mut lost)?;
    log(&format!("answer {status}"));
    match status {
        200 => {}
        // The device needs none of them.
        204 => return Ok(()),
        403 => bail!(End::Failed(WIRELESS_DETAIL_DECLINED)),
        _ => bail!("the device answers {status}"),
    }
    let accepted: Value = serde_json::from_slice(&body)?;
    let session = token(&accepted["sessionId"]).context("no session")?;
    let result = upload(
        &mut connection,
        card,
        batch,
        session,
        &accepted["files"],
        page,
        log,
    );
    if !matches!(result, Ok(true)) {
        // Without this the device waits for the rest. A new connection, as a
        // photo can be half sent on this one.
        drop(connection);
        let _ = Connection::open(&device, &identity).and_then(|mut connection| {
            let path = format!("cancel?sessionId={session}");
            connection.post(&path, &json!({}), CONNECT, &mut || Ok(()))
        });
    }
    result.map(|_| ())
}
/// A text of the device that goes into a path.
fn token(value: &Value) -> Option<&str> {
    value.as_str().filter(|text| {
        !text.is_empty()
            && text
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || b"-_.~".contains(&byte))
    })
}
/// Whether the device has each photo that it accepted.
fn upload(
    connection: &mut Connection,
    card: &Card,
    Batch { photos, sent, .. }: Batch,
    session: &str,
    tokens: &Value,
    page: &mut dyn Dialog,
    log: &mut dyn FnMut(&str),
) -> Result<bool> {
    let total = photos.len() as u32;
    let (mut done, mut complete) = (0, true);
    let mut block = vec![0; BLOCK];
    let bytes = photos.iter().map(|photo| photo.size).sum();
    let mut gone = 0;
    let mut report = |done, gone| {
        page.report(Step::Sending {
            done,
            total,
            percent: percent(gone, bytes),
        })
    };
    report(done, gone)?;
    for (id, photo) in photos.iter().enumerate() {
        // The person can leave a photo out on the device.
        let Some(token) = token(&tokens[id.to_string()]) else {
            continue;
        };
        let mut file = match fs::File::open(card.path(photo)) {
            Ok(file) => file,
            Err(error) if error.kind() == ErrorKind::NotFound => {
                complete = false;
                continue;
            }
            Err(error) => return Err(error).context("read the card"),
        };
        // The camera still writes it: the next send takes it.
        if file.metadata().context("read the card")?.len() != photo.size {
            complete = false;
            continue;
        }
        connection.head(
            &format!("upload?sessionId={session}&fileId={id}&token={token}"),
            "application/octet-stream",
            photo.size,
        )?;
        let (start, mut card_time, mut net_time) = (Instant::now(), Duration::ZERO, Duration::ZERO);
        let mut left = photo.size;
        while left != 0 {
            let waits = tls::unsent(&connection.stream.sock);
            report(done, gone + (photo.size - left).saturating_sub(waits))?;
            let most = left.min(BLOCK as u64) as usize;
            let read = Instant::now();
            let count = file.read(&mut block[..most]).context("read the card")?;
            ensure!(count != 0, "a photo changed");
            let write = Instant::now();
            connection.stream.write_all(&block[..count])?;
            card_time += write - read;
            net_time += write.elapsed();
            left -= count as u64;
        }
        let (status, _) = connection.answer(ANSWER, &mut || report(done, gone + photo.size))?;
        ensure!(status == 200, "the device answers {status} to a photo");
        log(&format!(
            "{} {} bytes, {:.1} s: card {:.1}, network {:.1}",
            photo.name,
            photo.size,
            start.elapsed().as_secs_f32(),
            card_time.as_secs_f32(),
            net_time.as_secs_f32()
        ));
        sent(photo);
        done += 1;
        gone += photo.size;
        report(done, gone)?;
    }
    Ok(complete)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_message_is_complete_with_its_body() {
        let text = b"HTTP/1.1 403 Forbidden\r\nContent-Length: 2\r\n\r\n{}";
        assert_eq!(parse_answer(text).unwrap(), Some((403, b"{}".to_vec())));
        assert_eq!(parse_answer(&text[..text.len() - 1]).unwrap(), None);
        assert_eq!(parse_answer(b"HTTP/1.1 200").unwrap(), None);
        assert!(parse_answer(b"HTTP/1.1 200 OK\r\nContent-Length: 99999999\r\n\r\n").is_err());
        let text = b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n2\r\n{\"\r\nA;x\r\na\":\"\r\n12\"}\r\n0\r\n\r\n";
        let whole = Some((200, b"{\"a\":\"\r\n12\"}".to_vec()));
        assert_eq!(parse_answer(text).unwrap(), whole);
        for end in 0..text.len() {
            assert_eq!(parse_answer(&text[..end]).unwrap(), None, "{end}");
        }
        let long = b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\nffffffffffffffff\r\n";
        assert!(parse_answer(long).is_err());
    }

    #[test]
    fn a_device_needs_encryption_and_a_name_that_fits() {
        let from = "10.0.0.2:40000".parse().unwrap();
        let body = |protocol: &str, alias: &str| {
            json!({"alias": alias, "fingerprint": "ab".repeat(32), "port": 53317, "protocol": protocol})
                .to_string()
        };
        assert_eq!(device(body("http", "A").as_bytes(), from), None);
        let found = device(body("https", &"家".repeat(40)).as_bytes(), from).unwrap();
        assert_eq!(found.address, "10.0.0.2:53317".parse().unwrap());
        assert_eq!(found.name, "家".repeat(32));
        assert_eq!(found.fingerprint, "AB".repeat(32));
        assert_eq!(name(&"a".repeat(40), " (2)", "").len(), 32);
        assert_eq!(name("\n", "", "LocalSend"), "LocalSend");
    }

    #[test]
    fn a_token_cannot_change_the_path() {
        assert_eq!(token(&json!("a-1")), Some("a-1"));
        for bad in [json!("a&b"), json!("a b"), json!(""), json!(1)] {
            assert_eq!(token(&bad), None);
        }
    }

    #[test]
    fn the_known_device_keeps_the_first_row() {
        let device = |number: u8, name: &str| Device {
            fingerprint: number.to_string(),
            address: SocketAddr::from(([10, 0, 0, number], 53317)),
            name: name.into(),
        };
        let known = device(1, "Mac");
        let names = |known, found: &[Device]| {
            let (devices, away) = named(known, found);
            let names: Vec<_> = devices.into_iter().map(|device| device.name).collect();
            (names.join(","), away)
        };
        assert_eq!(names(None, &[]), (String::new(), false));
        // Another device with the same name does not take its row.
        let other = [device(2, "Mac"), device(3, "PC")];
        assert_eq!(names(Some(&known), &other), ("Mac,Mac (2),PC".into(), true));
        let moved = Device {
            address: SocketAddr::from(([10, 0, 0, 9], 53317)),
            ..device(1, "New name")
        };
        let found = [&other[..], std::slice::from_ref(&moved)].concat();
        assert_eq!(
            names(Some(&known), &found),
            ("Mac,Mac (2),PC".into(), false)
        );
        assert_eq!(named(Some(&known), &found).0[0].address, moved.address);
        let many: Vec<_> = (1..9).map(|number| device(number, "PC")).collect();
        assert_eq!(named(None, &many).0.len(), WIRELESS_RECEIVERS);
    }

    /// Chooses the first device, and ends the send at the block `stop`.
    struct First {
        devices: Devices,
        stop: u32,
        blocks: u32,
        last: Option<Step>,
    }
    impl Dialog for First {
        fn report(&mut self, step: Step) -> Result<(), End> {
            self.last = Some(step);
            self.blocks += u32::from(matches!(step, Step::Sending { .. }));
            if self.blocks == self.stop {
                Err(End::Stopped)
            } else {
                Ok(())
            }
        }
        fn show(&mut self, devices: Devices) {
            self.devices = devices;
        }
        fn chosen(&self) -> Option<&str> {
            let first = self.devices.names.first().filter(|_| !self.devices.away);
            first.map(String::as_str)
        }
    }

    /// Sends the photos of the card folder `GRKIT_SEND_CARD` to the only
    /// device with LocalSend on this network, which accepts them.
    #[test]
    #[ignore = "needs LocalSend"]
    fn photos_go_to_a_device() {
        let card = Card {
            root: std::env::var("GRKIT_SEND_CARD").unwrap().into(),
        };
        let names = std::fs::read_dir(card.root.join("DCIM/100RICOH")).unwrap();
        let names = names.map(|file| file.unwrap().file_name().into_string().unwrap());
        let photos = card.photos(names.map(|name| ("100RICOH".into(), name)).collect());
        let send = |settings: &Settings, stop| {
            let mut page = First {
                devices: Devices::default(),
                stop,
                blocks: 0,
                last: None,
            };
            let mut sent = Vec::new();
            let batch = Batch {
                camera: "RICOH GR III",
                photos: &photos,
                sent: &mut |photo| sent.push(photo.clone()),
            };
            let result = send(settings, &card, batch, &mut page, &mut |line| {
                println!("{line}");
            });
            (result.map_err(|error| error.to_string()), page.last, sent)
        };
        // A stop in the first photo.
        let (result, _, sent) = send(&Settings::default(), 3);
        assert_eq!(result, Err(End::Stopped.to_string()));
        assert!(sent.is_empty());
        // The device has the first row from now on.
        let settings = card.settings().unwrap();
        assert_eq!(settings.receiver, card.devices()[0].name);
        let (result, last, sent) = send(&settings, u32::MAX);
        assert_eq!(result, Ok(()));
        let total = photos.len() as u32;
        let percent = 99;
        assert_eq!(
            last,
            Some(Step::Sending {
                done: total,
                total,
                percent
            })
        );
        assert_eq!(sent, photos);
    }
}
