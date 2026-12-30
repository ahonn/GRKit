//! The Wireless Transfer page of the camera (`runtime/wireless.h`). The person sets it
//! up and starts a send there. This side does what the page asks for, and
//! gives the camera the state and the lists that it shows.

use crate::{
    airdrop,
    card::{Card, Photo, Shot},
    network, send,
};
use grkit_core::abi::*;
use grkit_serve::{
    camera_api,
    wireless::{Client, Header, State},
};
use std::{
    io::{self, Read, Write},
    path::PathBuf,
    time::{Duration, Instant},
};

/// The name of a camera that does not tell its own.
const CAMERA: &str = "RICOH GR";
/// How long the camera shows that a send is done.
const DONE_SHOWN: Duration = Duration::from_secs(10);
/// How often a send looks for a stop.
const LOOK: Duration = Duration::from_millis(500);
/// What the estimate of a send uses: bytes for each second, and the seconds
/// until the first photo goes, with LocalSend and with AirDrop. Measured on a
/// GR III.
const SPEED: [u64; 2] = [1_300_000, 200_000];
const JOIN: [u64; 2] = [15, 45];
/// How long a send waits for the choice of a device after its search. The page
/// ends it earlier: this is for a page that does not.
pub const CHOOSE: Duration = Duration::from_secs(300);
/// How often a list goes to a page that does not answer.
const LIST_TRIES: u32 = 3;
/// How often the camera gets the end of the reservations that failed before.
const MARK_TRIES: u32 = 5;

/// The text of `WIRELESS_METHOD` for AirDrop.
pub const AIRDROP: &str = "AirDrop";

/// What the person set on the camera.
#[derive(Clone, Default, PartialEq, Eq)]
pub struct Settings {
    pub network: String,
    pub password: String,
    /// The name of the device of the last send, or empty.
    pub receiver: String,
    /// AirDrop, or else LocalSend.
    pub airdrop: bool,
}
impl Settings {
    pub fn method(&self) -> &str {
        if self.airdrop {
            AIRDROP
        } else {
            ""
        }
    }
    /// What the card keeps of these settings: a network replaces the one of
    /// `saved` only after the camera joined it.
    fn kept(&self, saved: &Settings) -> Settings {
        let mut kept = self.clone();
        if !self.network.is_empty() {
            kept.network.clone_from(&saved.network);
            kept.password.clone_from(&saved.password);
        }
        kept
    }
    /// The payload of `CONTROL_WIRELESS_SETTINGS`. A setting that the page
    /// cannot hold is empty.
    fn payload(&self) -> Vec<u8> {
        let mut payload = Vec::new();
        let texts = [&self.network, &self.password, &self.receiver];
        for text in texts.map(String::as_str).into_iter().chain([self.method()]) {
            payload.extend(row(text).unwrap_or([0; WIRELESS_TEXT_BYTES]));
        }
        payload
    }
}
/// A text of the mailbox, which ends before the last word. None if it is too
/// long.
fn row(text: &str) -> Option<[u8; WIRELESS_TEXT_BYTES]> {
    let mut row = [0; WIRELESS_TEXT_BYTES];
    let bytes: Vec<u8> = text.encode_utf16().flat_map(u16::to_le_bytes).collect();
    row[..WIRELESS_TEXT_BYTES - 4]
        .get_mut(..bytes.len())?
        .copy_from_slice(&bytes);
    Some(row)
}

/// The answer to `CONTROL_WIRELESS_READ`.
#[derive(Default)]
struct Page {
    header: Header,
    settings: Settings,
    shot: Shot,
}
impl Page {
    fn parse(bytes: &[u8]) -> Option<Self> {
        if bytes.len() != CONTROL_WIRELESS_HEADER + CONTROL_WIRELESS_SETTINGS_BYTES {
            return None;
        }
        let text = |field: u32| {
            let at = CONTROL_WIRELESS_HEADER + field as usize * WIRELESS_TEXT_BYTES;
            let units: Vec<u16> = bytes[at..at + WIRELESS_TEXT_BYTES]
                .as_chunks::<2>()
                .0
                .iter()
                .map(|unit| u16::from_le_bytes(*unit))
                .take_while(|unit| *unit != 0)
                .collect();
            String::from_utf16(&units).ok()
        };
        let (photo, camera) = bytes[16..CONTROL_WIRELESS_HEADER].split_at(WIRELESS_PHOTO_BYTES);
        let ascii = |bytes: &[u8]| {
            let end = bytes.iter().position(|byte| *byte == 0);
            String::from_utf8(bytes[..end.unwrap_or(bytes.len())].to_vec()).ok()
        };
        Some(Self {
            header: Header::parse(bytes)?,
            shot: Shot {
                path: ascii(photo)?,
                formats: u32::from_le_bytes(bytes[12..16].try_into().ok()?),
                camera: ascii(camera).unwrap_or_default().trim().into(),
            },
            settings: Settings {
                network: text(WIRELESS_NETWORK)?,
                password: text(WIRELESS_PASSWORD)?,
                receiver: text(WIRELESS_RECEIVER)?,
                airdrop: text(WIRELESS_METHOD)? == AIRDROP,
            },
        })
    }
}

/// A step of a send that the camera shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    /// The camera joins the network and looks for devices, with the number of
    /// the photos that wait.
    Searching(u32),
    /// The person chose a device.
    Connecting,
    /// The person has to accept the photos on the device.
    Accept,
    Sending {
        done: u32,
        total: u32,
        /// How much of the bytes went.
        percent: u32,
    },
}
/// How many percent `sent` is of `total`. The last one waits for the answer
/// of the device.
pub fn percent(sent: u64, total: u64) -> u32 {
    (sent * 100 / total.max(1)).min(99) as u32
}

/// The devices of a search. A name keeps its place until the search ends, and
/// no two are the same.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Devices {
    pub names: Vec<String>,
    /// The first one is the device of the last send, and did not answer yet.
    pub away: bool,
    pub ended: bool,
}

/// The page of the camera during a send.
pub trait Dialog {
    /// Shows a step. The error ends the send.
    fn report(&mut self, step: Step) -> Result<(), End>;
    /// Shows the devices so far.
    fn show(&mut self, devices: Devices);
    /// The name of the device that the person chose.
    fn chosen(&self) -> Option<&str>;
}

/// The person stopped the send, or it failed.
#[derive(Debug, PartialEq, Eq)]
pub enum End {
    Stopped,
    /// With the `WIRELESS_DETAIL_*` that the camera shows.
    Failed(u32),
}
impl std::fmt::Display for End {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            End::Stopped => f.write_str("stopped"),
            End::Failed(detail) => write!(f, "failed: {detail}"),
        }
    }
}
impl std::error::Error for End {}

/// What carries the photos.
pub trait Sender {
    /// Looks for devices, and sends the photos of `shot`, or those with a
    /// transfer reservation without one, to the one that the person chooses, on the same connection. It ends with the error that a report
    /// returns, after it restored the access point of the camera.
    fn send(&mut self, settings: &Settings, shot: &Shot, page: &mut dyn Dialog) -> Result<(), End>;
    /// The names of the networks around the camera.
    fn networks(&mut self) -> Vec<String>;
}

/// The mailbox, as the program uses it.
pub trait Camera {
    fn changes(&self) -> Option<u32>;
    fn exchange(&self, command: u32, payload: &[u8]) -> Option<Vec<u8>>;
    /// The photos with a transfer reservation, or None when the camera does
    /// not tell.
    fn reserved(&self) -> Option<Vec<(String, String)>>;
}

/// The service, over the pipe. Without it nobody can stop a send or bring the
/// access point back: the program ends, and with it the input of `JOIN.SH`,
/// which then brings the access point back.
pub struct Service<R, W>(pub Client<R, W>);
fn or_end<T>(answer: io::Result<T>) -> T {
    answer.unwrap_or_else(|_| std::process::exit(1))
}
impl<R: Read, W: Write> Camera for Service<R, W> {
    fn changes(&self) -> Option<u32> {
        or_end(self.0.changes())
    }
    fn exchange(&self, command: u32, payload: &[u8]) -> Option<Vec<u8>> {
        or_end(self.0.exchange(command, payload))
    }
    fn reserved(&self) -> Option<Vec<(String, String)>> {
        camera_api::reserved().ok()
    }
}

fn read(camera: &impl Camera) -> Option<Page> {
    Page::parse(&camera.exchange(CONTROL_WIRELESS_READ, &[])?)
}
/// Show a state. The camera shows an old state at worst: the send goes on.
fn show(camera: &impl Camera, state: State) {
    let _ = camera.exchange(CONTROL_WIRELESS_STATE, &state.payload());
}
/// Give the rows of a list, with its `WIRELESS_LIST_AWAY` and
/// `WIRELESS_LIST_ENDED`.
fn list(camera: &impl Camera, list: u32, names: &[String], flags: u32) {
    let mut payload = list.to_le_bytes().to_vec();
    payload.extend(flags.to_le_bytes());
    let rows: Vec<_> = names.iter().filter_map(|name| row(name)).collect();
    payload.extend(rows.as_flattened());
    for _ in 0..LIST_TRIES {
        if camera.exchange(CONTROL_WIRELESS_LIST, &payload).is_some() {
            return;
        }
        std::thread::sleep(LOOK);
    }
}

/// Do what the page asks for, until it asks for nothing more. False when the
/// page or the card does not answer: the service then tries again.
pub fn run(camera: &impl Camera, card: &Card, sender: &mut dyn Sender) -> bool {
    let mut seen = None;
    loop {
        let Some(page) = read(camera) else {
            return false;
        };
        if seen == Some(page.header.edits) {
            return true;
        }
        let Some(saved) = card.settings() else {
            return false;
        };
        // The page gets the settings of the card before the person can change
        // it. Then the card gets each change.
        if !page.header.loaded {
            if camera
                .exchange(CONTROL_WIRELESS_SETTINGS, &saved.payload())
                .is_none()
            {
                return false;
            }
            continue;
        }
        let (settings, shot) = (page.settings, page.shot);
        // A card that cannot be written does not stop the send.
        let kept = settings.kept(&saved);
        if saved != kept {
            let _ = card.save(&kept);
        }
        let Header { edits, request, .. } = page.header;
        seen = Some(edits);
        match request {
            WIRELESS_START | WIRELESS_FIND => {
                send(camera, card, sender, &settings, &shot, (edits, request))
            }
            WIRELESS_STOP | WIRELESS_COUNT => count(camera, card, &settings, &shot, edits, request),
            WIRELESS_SCAN => {
                list(camera, WIRELESS_LIST_NETWORKS, &sender.networks(), 0);
            }
            _ => {}
        }
    }
}

/// Show how many photos wait, and how long their send takes.
fn count(
    camera: &impl Camera,
    card: &Card,
    settings: &Settings,
    shot: &Shot,
    edits: u32,
    taken: u32,
) {
    let photos = match shot.path.is_empty() {
        true => camera.reserved().map(|reserved| card.photos(reserved)),
        false => Some(card.shot(shot)),
    };
    // A setting that changed meanwhile asks for another count.
    if read(camera).is_none_or(|now| now.header.edits != edits) {
        return;
    }
    let (total, seconds) = photos.map_or((0, WIRELESS_NOT_COUNTED), |photos| {
        let bytes: u64 = photos.iter().map(|photo| photo.size).sum();
        let method = usize::from(settings.airdrop);
        let seconds = JOIN[method] + bytes / SPEED[method];
        (photos.len() as u32, seconds as u32)
    });
    show(
        camera,
        State {
            total,
            taken,
            seconds,
            ..State::new(WIRELESS_IDLE)
        },
    );
}

/// A send, as the page shows it.
struct Session<'a, C> {
    camera: &'a C,
    /// The count of changes of the page that it read last.
    edits: u32,
    looked: Option<Instant>,
    shown: Option<State>,
    /// The request that the next state ends, or 0.
    taken: u32,
    total: u32,
    chosen: Option<String>,
}
impl<C: Camera> Session<'_, C> {
    fn put(&mut self, state: State) {
        // A step comes with each block of a photo: the page gets only news.
        if self.taken != 0 || self.shown != Some(state) {
            let taken = std::mem::take(&mut self.taken);
            show(self.camera, State { taken, ..state });
            self.shown = Some(state);
        }
    }
    /// The state of the end, with the photos that went.
    fn end(&mut self, state: u32, detail: u32) {
        let last = self.shown.unwrap_or(State::new(WIRELESS_IDLE));
        let (done, total) = (last.done, self.total);
        self.put(State {
            done,
            total,
            detail,
            ..State::new(state)
        });
    }
    /// Look for a choice or a stop, at most every `LOOK`.
    fn look(&mut self) -> Result<(), End> {
        if self.looked.is_some_and(|looked| looked.elapsed() < LOOK) {
            return Ok(());
        }
        self.looked = Some(Instant::now());
        if self.camera.changes().is_none() {
            return Ok(());
        }
        let Some(page) = read(self.camera) else {
            return Ok(());
        };
        let Header { edits, request, .. } = page.header;
        if edits == self.edits {
            return Ok(());
        }
        // Another search is another send, and each other request ends this one.
        match request {
            0 => {}
            WIRELESS_START if self.chosen.is_none() => {
                self.chosen = Some(page.settings.receiver);
                self.taken = WIRELESS_START;
            }
            _ => return Err(End::Stopped),
        }
        self.edits = edits;
        Ok(())
    }
}
impl<C: Camera> Dialog for Session<'_, C> {
    fn report(&mut self, step: Step) -> Result<(), End> {
        if let Step::Searching(total) = step {
            self.total = total;
        }
        let total = self.total;
        self.put(match step {
            Step::Searching(_) => State {
                total,
                ..State::new(WIRELESS_SEARCHING)
            },
            Step::Connecting => State {
                total,
                ..State::new(WIRELESS_CONNECTING)
            },
            Step::Accept => State {
                total,
                detail: WIRELESS_DETAIL_ACCEPT,
                ..State::new(WIRELESS_CONNECTING)
            },
            Step::Sending {
                done,
                total,
                percent,
            } => State {
                done,
                total,
                percent,
                ..State::new(WIRELESS_SENDING)
            },
        });
        self.look()
    }
    fn show(&mut self, devices: Devices) {
        let away = if devices.away { WIRELESS_LIST_AWAY } else { 0 };
        let ended = if devices.ended {
            WIRELESS_LIST_ENDED
        } else {
            0
        };
        list(
            self.camera,
            WIRELESS_LIST_RECEIVERS,
            &devices.names,
            away | ended,
        );
    }
    fn chosen(&self) -> Option<&str> {
        self.chosen.as_deref()
    }
}

fn send(
    camera: &impl Camera,
    card: &Card,
    sender: &mut dyn Sender,
    settings: &Settings,
    shot: &Shot,
    (edits, request): (u32, u32),
) {
    let mut page = Session {
        camera,
        edits,
        looked: None,
        shown: None,
        taken: request,
        total: 0,
        // The program ended after the search: the person chose before that.
        chosen: (request == WIRELESS_START).then(|| settings.receiver.clone()),
    };
    match sender.send(settings, shot, &mut page) {
        Ok(()) if page.total == 0 => count(camera, card, settings, shot, page.edits, 0),
        Ok(()) => {
            page.end(WIRELESS_DONE, WIRELESS_DETAIL_NONE);
            let shown = Instant::now();
            while shown.elapsed() < DONE_SHOWN {
                std::thread::sleep(LOOK);
                if read(camera).is_none_or(|now| now.header.edits != page.edits) {
                    return;
                }
            }
            count(camera, card, settings, shot, page.edits, 0);
        }
        // The loop reads the stop, and counts what is left.
        Err(End::Stopped) => {}
        Err(End::Failed(detail)) => page.end(WIRELESS_FAILED, detail),
    }
}

/// The send over the Wi-Fi of the camera, which leaves its access point
/// meanwhile (`network`).
pub struct Wireless<'a, R, W> {
    pub card: &'a Card,
    /// The folder of the running package, which has the supplicant.
    pub package: PathBuf,
    pub host: &'a Service<R, W>,
}
impl<R: Read, W: Write> Sender for Wireless<'_, R, W> {
    fn send(&mut self, settings: &Settings, shot: &Shot, page: &mut dyn Dialog) -> Result<(), End> {
        self.logged("send", settings, |this, log| {
            let reserved = camera_api::reserved().map(|reserved| this.card.photos(reserved));
            let (photos, reserved) = match shot.path.is_empty() {
                true => reserved.map(|photos| (photos.clone(), photos))?,
                // A reservation of this photo ends too, and no other one.
                false => (this.card.shot(shot), reserved.unwrap_or_default()),
            };
            page.report(Step::Searching(photos.len() as u32))?;
            log(&format!("{} photos", photos.len()));
            if photos.is_empty() {
                return Ok(());
            }
            // The API is away once the camera leaves its access point.
            let camera = match shot.camera.is_empty() {
                true => camera_api::name().unwrap_or_else(|_| CAMERA.into()),
                false => shot.camera.clone(),
            };
            let mark = |photo: &Photo| camera_api::transferred(&photo.folder, &photo.name);
            let mut unmarked: Vec<Photo> = Vec::new();
            // The API of the camera can be away with the access point. After a
            // first failure, the others wait for its return too.
            let sent = &mut |photo: &Photo| {
                if !reserved.contains(photo) {
                    return;
                }
                if !unmarked.is_empty() || mark(photo).is_err() {
                    unmarked.push(photo.clone());
                }
            };
            let batch = send::Batch {
                camera: &camera,
                photos: &photos,
                sent,
            };
            let result = this.joined(settings, batch, page, log);
            if !unmarked.is_empty() {
                log(&format!("{} photos to mark again", unmarked.len()));
            }
            for _ in 0..MARK_TRIES {
                while unmarked.last().is_some_and(|photo| mark(photo).is_ok()) {
                    unmarked.pop();
                }
                if unmarked.is_empty() {
                    return result;
                }
                std::thread::sleep(LOOK);
            }
            log(&format!("{} photos stay reserved", unmarked.len()));
            result.and(Err(End::Failed(WIRELESS_DETAIL_NONE).into()))
        })
    }
    fn networks(&mut self) -> Vec<String> {
        let start = Instant::now();
        let mut lines = "Wi-Fi search\n".to_owned();
        let found = network::scan(&mut |line| {
            lines += &format!("{:.1} {line}\n", start.elapsed().as_secs_f32());
        });
        self.card.log(&lines);
        found
    }
}
impl<R: Read, W: Write> Wireless<'_, R, W> {
    /// Keeps the log of `act` on the card.
    fn logged<T>(
        &self,
        what: &str,
        settings: &Settings,
        act: impl FnOnce(&Self, &mut dyn FnMut(&str)) -> anyhow::Result<T>,
    ) -> Result<T, End> {
        let start = Instant::now();
        let method = if settings.airdrop {
            AIRDROP
        } else {
            "LocalSend"
        };
        let mut lines = format!("{method} {what}\n");
        let mut log = |line: &str| {
            lines += &format!("{:.1} {line}\n", start.elapsed().as_secs_f32());
        };
        let result = act(self, &mut log);
        log(&match &result {
            Ok(_) => "done".to_owned(),
            Err(error) => format!("{error:#}"),
        });
        self.card.log(&lines);
        result.map_err(|error| match error.downcast_ref::<End>() {
            Some(End::Stopped) => End::Stopped,
            Some(End::Failed(detail)) => End::Failed(*detail),
            None => End::Failed(WIRELESS_DETAIL_NONE),
        })
    }
    /// Sends `batch` on the network of the person, or in the cell of AirDrop.
    fn joined(
        &self,
        settings: &Settings,
        batch: send::Batch,
        page: &mut dyn Dialog,
        log: &mut dyn FnMut(&str),
    ) -> anyhow::Result<()> {
        if !or_end(self.host.0.leave()) {
            return Err(End::Failed(WIRELESS_DETAIL_BUSY).into());
        }
        let step = Step::Searching(batch.photos.len() as u32);
        let result = network::Network::start(settings, &self.package).and_then(|network| {
            let result = network.join(&mut || page.report(step), log).and_then(|()| {
                if settings.airdrop {
                    return airdrop::send(self.card, batch, page, log);
                }
                // The network is good: the card can keep it.
                if self.card.settings().is_some_and(|saved| saved != *settings) {
                    let _ = self.card.save(settings);
                }
                log(&network::quality());
                send::send(settings, self.card, batch, page, log)
            });
            log(if result.is_ok() {
                "finished"
            } else {
                "not finished"
            });
            network.leave(log);
            result
        });
        // The service takes connections again once the access point is back.
        or_end(self.host.0.back());
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    fn settings(network: &str) -> Settings {
        Settings {
            network: network.into(),
            ..Settings::default()
        }
    }
    fn card(folder: &tempfile::TempDir) -> Card {
        let root = folder.path().to_path_buf();
        std::fs::create_dir_all(root.join("DCIM/100RICOH")).unwrap();
        std::fs::write(root.join("DCIM/100RICOH/R0000001.JPG"), "a").unwrap();
        Card { root }
    }

    /// A camera with the page of `runtime/wireless.h`.
    struct Fake(RefCell<Shown>);
    struct Shown {
        page: Page,
        states: Vec<[u32; 7]>,
        lists: Vec<Vec<u8>>,
    }
    impl Fake {
        fn new(request: u32, settings: Settings) -> Self {
            Self(RefCell::new(Shown {
                page: Page {
                    header: Header {
                        edits: 1,
                        request,
                        loaded: true,
                    },
                    settings,
                    shot: Shot::default(),
                },
                states: Vec::new(),
                lists: Vec::new(),
            }))
        }
        fn ask(&self, request: u32) {
            let header = &mut self.0.borrow_mut().page.header;
            (header.edits, header.request) = (header.edits + 1, request);
        }
        fn choose(&self, name: &str) {
            self.0.borrow_mut().page.settings.receiver = name.into();
            self.ask(WIRELESS_START);
        }
    }
    impl Camera for Fake {
        fn changes(&self) -> Option<u32> {
            Some(self.0.borrow().page.header.edits)
        }
        fn exchange(&self, command: u32, payload: &[u8]) -> Option<Vec<u8>> {
            let shown = &mut *self.0.borrow_mut();
            match command {
                CONTROL_WIRELESS_STATE => {
                    let words = payload.as_chunks::<4>().0;
                    let state: [u32; 7] = std::array::from_fn(|i| u32::from_le_bytes(words[i]));
                    if shown.page.header.request == state[3] {
                        shown.page.header.request = 0;
                    }
                    shown.states.push(state);
                }
                CONTROL_WIRELESS_SETTINGS => {
                    let bytes = [&[0; CONTROL_WIRELESS_HEADER], payload].concat();
                    shown.page.settings = Page::parse(&bytes).unwrap().settings;
                    shown.page.header.loaded = true;
                }
                CONTROL_WIRELESS_LIST => {
                    if payload[0] == WIRELESS_LIST_NETWORKS as u8 {
                        shown.page.header.request = 0;
                    }
                    shown.lists.push(payload.to_vec());
                }
                _ => {
                    let Page {
                        header, settings, ..
                    } = &shown.page;
                    let head = [
                        header.edits,
                        header.request,
                        u32::from(header.loaded),
                        shown.page.shot.formats,
                    ];
                    let mut head = head.map(u32::to_le_bytes).concat();
                    head.extend(shown.page.shot.path.bytes());
                    head.resize(16 + WIRELESS_PHOTO_BYTES, 0);
                    head.extend(shown.page.shot.camera.bytes());
                    head.resize(CONTROL_WIRELESS_HEADER, 0);
                    return Some([head, settings.payload()].concat());
                }
            }
            Some(Vec::new())
        }
        fn reserved(&self) -> Option<Vec<(String, String)>> {
            Some(vec![("100RICOH".into(), "R0000001.JPG".into())])
        }
    }
    /// Finds one device, and sends two photos to the one that the person
    /// chooses. `act` gets the number of each look at the page.
    struct Two<F: FnMut(u32)>(F);
    impl<F: FnMut(u32)> Sender for Two<F> {
        fn send(&mut self, _: &Settings, _: &Shot, page: &mut dyn Dialog) -> Result<(), End> {
            let mut looks = 0;
            let mut report = |page: &mut dyn Dialog, step| {
                looks += 1;
                (self.0)(looks);
                std::thread::sleep(LOOK);
                page.report(step)
            };
            page.show(Devices {
                names: vec!["B".into()],
                away: true,
                ended: true,
            });
            report(page, Step::Searching(2))?;
            while page.chosen().is_none() {
                report(page, Step::Searching(2))?;
            }
            assert_eq!(page.chosen(), Some("B"));
            report(page, Step::Connecting)?;
            let (done, total, percent) = (1, 2, 50);
            report(
                page,
                Step::Sending {
                    done,
                    total,
                    percent,
                },
            )?;
            Err(End::Failed(WIRELESS_DETAIL_DECLINED))
        }
        fn networks(&mut self) -> Vec<String> {
            vec!["B".into()]
        }
    }
    const NONE: u32 = WIRELESS_NOT_COUNTED;

    #[test]
    fn a_send_waits_for_the_choice() {
        let folder = tempfile::tempdir().unwrap();
        let camera = Fake::new(WIRELESS_FIND, settings("A家"));
        let act = |look| {
            if look == 3 {
                camera.choose("B");
            }
        };
        assert!(run(&camera, &card(&folder), &mut Two(act)));
        let shown = camera.0.borrow();
        assert_eq!(
            shown.states,
            [
                [WIRELESS_SEARCHING, 0, 2, WIRELESS_FIND, 0, NONE, 0],
                [WIRELESS_CONNECTING, 0, 2, WIRELESS_START, 0, NONE, 0],
                [WIRELESS_SENDING, 1, 2, 0, 0, NONE, 50],
                [WIRELESS_FAILED, 1, 2, 0, WIRELESS_DETAIL_DECLINED, NONE, 0],
            ]
        );
        let mut list = vec![0; CONTROL_WIRELESS_LIST_HEADER + WIRELESS_TEXT_BYTES];
        list[0] = WIRELESS_LIST_RECEIVERS as u8;
        list[4] = (WIRELESS_LIST_AWAY | WIRELESS_LIST_ENDED) as u8;
        list[CONTROL_WIRELESS_LIST_HEADER] = b'B';
        assert_eq!(shown.lists, [list]);
    }

    #[test]
    fn a_stop_ends_the_search_and_counts_the_photos() {
        let folder = tempfile::tempdir().unwrap();
        let camera = Fake::new(WIRELESS_FIND, settings("A家"));
        let act = |look| {
            if look == 2 {
                camera.ask(WIRELESS_STOP);
            }
        };
        assert!(run(&camera, &card(&folder), &mut Two(act)));
        assert_eq!(
            camera.0.borrow().states[1..],
            [[WIRELESS_IDLE, 0, 1, WIRELESS_STOP, 0, JOIN[0] as u32, 0]]
        );
    }

    #[test]
    fn a_photo_from_playback_goes_alone() {
        let folder = tempfile::tempdir().unwrap();
        let card = card(&folder);
        let camera = Fake::new(WIRELESS_COUNT, settings("A家"));
        let mut shot = Shot {
            path: "100RICOH/R0000002.JPG".into(),
            formats: WIRELESS_FORMAT_RAW,
            camera: "My GR".into(),
        };
        for name in ["R0000002.JPG", "R0000002.DNG"] {
            std::fs::write(card.root.join("DCIM/100RICOH").join(name), "ab").unwrap();
        }
        let names = |shot: &Shot| -> Vec<String> {
            let files = card.shot(shot).into_iter();
            files.map(|photo| photo.name).collect()
        };
        assert_eq!(names(&shot), ["R0000002.DNG"]);
        camera.0.borrow_mut().page.shot = shot.clone();
        assert_eq!(read(&camera).unwrap().shot, shot);
        assert!(run(&camera, &card, &mut Two(|_| ())));
        assert_eq!(camera.0.borrow().states[0][2], 1);
        // Neither format: both files.
        shot.formats = 0;
        assert_eq!(names(&shot), ["R0000002.JPG", "R0000002.DNG"]);
        // A photo of one file.
        shot.path = "100RICOH/R0000001.JPG".into();
        shot.formats = WIRELESS_FORMAT_RAW;
        assert_eq!(names(&shot), ["R0000001.JPG"]);
    }

    #[test]
    fn a_second_search_starts_again() {
        let folder = tempfile::tempdir().unwrap();
        let camera = Fake::new(WIRELESS_FIND, settings("A家"));
        let mut looks = 0;
        let act = |_| {
            looks += 1;
            match looks {
                2 => camera.ask(WIRELESS_FIND),
                4 => camera.ask(WIRELESS_STOP),
                _ => {}
            }
        };
        assert!(run(&camera, &card(&folder), &mut Two(act)));
        let searching = [WIRELESS_SEARCHING, 0, 2, WIRELESS_FIND, 0, NONE, 0];
        assert_eq!(camera.0.borrow().states[..2], [searching; 2]);
        assert_eq!(camera.0.borrow().lists.len(), 2);
    }

    #[test]
    fn the_settings_stay_on_the_card() {
        let folder = tempfile::tempdir().unwrap();
        let card = card(&folder);
        let old = settings("old");
        card.save(&old).unwrap();
        // No send joined the new network yet.
        let set = Settings {
            airdrop: true,
            ..settings("A家")
        };
        run(&Fake::new(0, set.clone()), &card, &mut Two(|_| ()));
        let kept = Settings {
            airdrop: true,
            ..old
        };
        assert!(card.settings().unwrap() == kept);
        run(&Fake::new(0, settings("")), &card, &mut Two(|_| ()));
        assert!(card.settings().unwrap() == settings(""));
        card.save(&set).unwrap();
        // The next start of the camera has an empty page.
        let camera = Fake::new(WIRELESS_COUNT, Settings::default());
        camera.0.borrow_mut().page.header.loaded = false;
        assert!(run(&camera, &card, &mut Two(|_| ())));
        assert!(camera.0.borrow().page.settings == set);
        assert!(card.settings().unwrap() == set);
        // Without the card, the page gets nothing.
        camera.0.borrow_mut().page.header.loaded = false;
        let none = Card {
            root: folder.path().join("DCIM/100RICOH/R0000001.JPG"),
        };
        assert!(!run(&camera, &none, &mut Two(|_| ())));
        assert!(!camera.0.borrow().page.header.loaded);
    }

    #[test]
    fn the_page_gets_the_networks() {
        let folder = tempfile::tempdir().unwrap();
        let camera = Fake::new(WIRELESS_SCAN, settings("A家"));
        run(&camera, &card(&folder), &mut Two(|_| ()));
        let mut list = vec![0; CONTROL_WIRELESS_LIST_HEADER + WIRELESS_TEXT_BYTES];
        list[CONTROL_WIRELESS_LIST_HEADER] = b'B';
        assert_eq!(camera.0.borrow().lists, [list]);
    }
}
