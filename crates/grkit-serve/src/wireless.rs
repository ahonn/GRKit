//! The program of the Wireless Transfer module (`crates/grkit-wireless`). The service
//! starts it when the person changes the Wireless Transfer page or asks for something
//! there (`runtime/wireless.h`), so that a card without the module has no
//! part of it, and none of it stays in memory. The program has no access to
//! the mailbox: it sends each command to the service over its standard output
//! and gets the answer on its standard input.

use crate::{api::Service, codec::word, runtime_backend::RuntimeBackend};
use anyhow::{Context, Result};
use grkit_core::abi::*;
use std::{
    cell::RefCell,
    fs,
    io::{self, Read, Write},
    os::{fd::AsRawFd, unix::process::CommandExt},
    path::Path,
    process::{Command, Stdio},
    sync::{
        atomic::{AtomicBool, Ordering},
        Mutex, TryLockError,
    },
    time::Duration,
};

#[cfg(target_os = "linux")]
use std::os::fd::FromRawFd;

/// The program (`grkit_core::card::WIRELESS_FILE`), next to `SERVE.BIN`.
pub const PROGRAM: &str = "WIRELESS.BIN";
/// How often the service looks for a change. It reads one word of memory and
/// sends no command.
const POLL: Duration = Duration::from_secs(1);
/// The pause after a program that failed, as before the card is ready, and how
/// often it fails before the page shows it.
const RETRY: Duration = Duration::from_secs(5);
const TRIES: u32 = 6;

/// The frames of the program that are no command of the mailbox: the count of
/// changes, and that the camera leaves its access point (1) or is back (0).
const CHANGES: u32 = 0x8000_0000;
const AWAY: u32 = 0x8000_0001;
const MESSAGE: usize = 64 * 1024;

/// A frame: a command or a result code, the length of the payload, and the
/// payload.
fn put(to: &mut impl Write, code: u32, payload: &[u8]) -> io::Result<()> {
    let mut frame = code.to_le_bytes().to_vec();
    frame.extend((payload.len() as u32).to_le_bytes());
    frame.extend(payload);
    to.write_all(&frame)?;
    to.flush()
}
fn get(from: &mut impl Read) -> io::Result<(u32, Vec<u8>)> {
    let mut head = [0; 8];
    from.read_exact(&mut head)?;
    let [code, length] = [0, 4].map(|at| word(&head, at).unwrap_or_default());
    if length as usize > MESSAGE {
        return Err(io::ErrorKind::InvalidData.into());
    }
    let mut payload = vec![0; length as usize];
    from.read_exact(&mut payload)?;
    Ok((code, payload))
}

/// The answer to `CONTROL_WIRELESS_READ`, before the settings.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Header {
    /// The count of changes of the page. A page that nobody opened has 0.
    pub edits: u32,
    /// The `WIRELESS_START` and after that waits, or 0.
    pub request: u32,
    /// It has the saved settings.
    pub loaded: bool,
}
impl Header {
    pub fn parse(bytes: &[u8]) -> Option<Self> {
        Some(Self {
            edits: word(bytes, 0)?,
            request: word(bytes, 4)?,
            loaded: word(bytes, 8)? != 0,
        })
    }
}

/// The payload of `CONTROL_WIRELESS_STATE`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct State {
    /// `WIRELESS_IDLE` and after.
    pub state: u32,
    pub done: u32,
    pub total: u32,
    /// The request that this state ends, or 0.
    pub taken: u32,
    /// A `WIRELESS_DETAIL_*`.
    pub detail: u32,
    /// The time that a send takes, or `WIRELESS_NOT_COUNTED`.
    pub seconds: u32,
    /// How much of the bytes went.
    pub percent: u32,
}
impl State {
    pub fn new(state: u32) -> Self {
        Self {
            state,
            done: 0,
            total: 0,
            taken: 0,
            detail: WIRELESS_DETAIL_NONE,
            seconds: WIRELESS_NOT_COUNTED,
            percent: 0,
        }
    }
    pub fn payload(&self) -> Vec<u8> {
        let words = [
            self.state,
            self.done,
            self.total,
            self.taken,
            self.detail,
            self.seconds,
            self.percent,
        ];
        words.map(u32::to_le_bytes).concat()
    }
}

/// The side of the program.
pub struct Client<R, W>(RefCell<(R, W)>);
impl<R: Read, W: Write> Client<R, W> {
    pub fn new(from: R, to: W) -> Self {
        Self(RefCell::new((from, to)))
    }
    fn ask(&self, code: u32, payload: &[u8]) -> io::Result<Option<Vec<u8>>> {
        let (from, to) = &mut *self.0.borrow_mut();
        put(to, code, payload)?;
        let (result, answer) = get(from)?;
        Ok((result == 0).then_some(answer))
    }
    /// The answer to a command, or None without one. An error is the end of
    /// the service.
    pub fn exchange(&self, command: u32, payload: &[u8]) -> io::Result<Option<Vec<u8>>> {
        self.ask(command, payload)
    }
    pub fn changes(&self) -> io::Result<Option<u32>> {
        Ok(self.ask(CHANGES, &[])?.and_then(|bytes| word(&bytes, 0)))
    }
    /// Whether the camera can leave its access point: not while the phone
    /// changes the camera.
    pub fn leave(&self) -> io::Result<bool> {
        Ok(self.ask(AWAY, &1u32.to_le_bytes())?.is_some())
    }
    pub fn back(&self) -> io::Result<()> {
        self.ask(AWAY, &0u32.to_le_bytes()).map(|_| ())
    }
}

/// The mailbox, as the program uses it.
trait Mailbox {
    fn changes(&self) -> Option<u32>;
    /// The result code and the response, or None without an answer.
    fn exchange(&self, command: u32, payload: &[u8]) -> Option<(u32, Vec<u8>)>;
}
impl Mailbox for Service {
    fn changes(&self) -> Option<u32> {
        self.setting_changes()
    }
    fn exchange(&self, command: u32, payload: &[u8]) -> Option<(u32, Vec<u8>)> {
        self.with_backend(|backend: &mut dyn RuntimeBackend| {
            backend.exchange(command, payload).ok()
        })
    }
}

/// What the program can change in the service.
pub struct Host<'a> {
    /// Set while the camera is on another network. The service then takes no
    /// connection: it has no login, and anyone on that network could reach it.
    pub away: &'a AtomicBool,
    /// Held meanwhile, so that the access point does not end under a change
    /// that the phone sends.
    pub upload: &'a Mutex<()>,
    /// Returns once the camera is on no other network.
    pub access_point: &'a dyn Fn(),
}
impl Host<'_> {
    /// The service takes connections again, once only the access point of the
    /// camera can reach it.
    fn back(&self) {
        if self.away.load(Ordering::SeqCst) {
            (self.access_point)();
            self.away.store(false, Ordering::SeqCst);
        }
    }
}

/// What the program did until it ended.
#[derive(Debug, Default, PartialEq, Eq)]
struct Work {
    /// The count of changes of the page that it read last.
    read: Option<u32>,
    /// The page shows a send that runs.
    sending: bool,
}

/// Answers the program until it ends.
fn answer(from: &mut impl Read, to: &mut impl Write, mailbox: &dyn Mailbox, host: &Host) -> Work {
    const FAILED: u32 = 1;
    let (mut held, mut work) = (None, Work::default());
    while let Ok((command, payload)) = get(from) {
        let (code, bytes) = match command {
            CHANGES => match mailbox.changes() {
                Some(changes) => (0, changes.to_le_bytes().to_vec()),
                None => (FAILED, Vec::new()),
            },
            AWAY if word(&payload, 0) == Some(1) => {
                held = match host.upload.try_lock() {
                    Ok(guard) => Some(guard),
                    Err(TryLockError::Poisoned(guard)) => Some(guard.into_inner()),
                    Err(TryLockError::WouldBlock) => None,
                };
                host.away.store(held.is_some(), Ordering::SeqCst);
                (u32::from(held.is_none()), Vec::new())
            }
            AWAY => {
                host.back();
                held = None;
                (0, Vec::new())
            }
            // The program gets the commands of its page only.
            CONTROL_WIRELESS_READ..=CONTROL_WIRELESS_LIST => {
                let answer = mailbox.exchange(command, &payload);
                match (command, &answer) {
                    (CONTROL_WIRELESS_READ, Some((0, bytes))) => work.read = word(bytes, 0),
                    (CONTROL_WIRELESS_STATE, Some((0, _))) => {
                        let state = word(&payload, 0);
                        work.sending = matches!(state, Some(WIRELESS_SEARCHING..=WIRELESS_SENDING));
                    }
                    _ => {}
                }
                answer.unwrap_or((FAILED, Vec::new()))
            }
            _ => (FAILED, Vec::new()),
        };
        if put(to, code, &bytes).is_err() {
            break;
        }
    }
    host.back();
    drop(held);
    work
}

/// The program in a file that is only in RAM, so that no file of the card stays
/// open. A file in `/tmp` of GR IV cannot run.
#[cfg(target_os = "linux")]
fn in_ram(program: &[u8]) -> io::Result<fs::File> {
    // SAFETY: the name is a NUL-terminated string, and the flags are valid.
    let fd = unsafe { libc::memfd_create(c"grkit-wireless".as_ptr(), libc::MFD_CLOEXEC) };
    if fd < 0 {
        return Err(io::Error::last_os_error());
    }
    // SAFETY: `fd` is a new descriptor that nothing else owns.
    let mut file = unsafe { fs::File::from_raw_fd(fd) };
    file.write_all(program)?;
    Ok(file)
}
#[cfg(not(target_os = "linux"))]
fn in_ram(_: &[u8]) -> io::Result<fs::File> {
    Err(io::ErrorKind::Unsupported.into())
}
/// Runs the program of `package`: what it did, and whether it succeeded.
fn run(package: &Path, mailbox: &dyn Mailbox, host: &Host) -> Result<(Work, bool)> {
    let program = fs::read(package.join(PROGRAM)).context("no program")?;
    let copy = in_ram(&program)?;
    drop(program);
    let mut child = Command::new(format!("/proc/self/fd/{}", copy.as_raw_fd()))
        .arg0("grkit-wireless")
        .arg(package)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()?;
    // The program that runs keeps the file.
    drop(copy);
    let mut to = child.stdin.take().context("no input")?;
    let mut from = child.stdout.take().context("no output")?;
    let work = answer(&mut from, &mut to, mailbox, host);
    // The end of its input ends a program that still runs.
    drop((from, to));
    Ok((work, child.wait().is_ok_and(|status| status.success())))
}

/// Shows `state` on the page. The page shows an old state without an answer.
fn show(service: &Service, state: State) {
    let _ = Mailbox::exchange(service, CONTROL_WIRELESS_STATE, &state.payload());
}

/// Runs the program after each change of the Wireless Transfer page, until the process
/// ends.
pub fn watch(service: &Service, package: &Path, host: &Host) -> ! {
    // A service that ended during a send left the camera on the other network.
    host.back();
    // The count of all changes at the last look, and that of the page that the
    // program knows.
    let (mut seen, mut known, mut failures, mut first) = (None, 0, 0, true);
    // The page gets the saved settings before the person opens it. A failure
    // stays silent: the page asks again when it opens.
    let mut early = true;
    loop {
        std::thread::sleep(POLL);
        let changes = Mailbox::changes(service);
        if changes.is_none() || changes == seen {
            continue;
        }
        let Some((code, page)) = Mailbox::exchange(service, CONTROL_WIRELESS_READ, &[]) else {
            continue;
        };
        // Another code means that the camera does not have the module.
        let page = Header::parse(&page).filter(|_| code == 0);
        if std::mem::take(&mut early)
            && page.is_some_and(|page| page.edits == known && !page.loaded)
        {
            let _ = run(package, service, host);
            continue;
        }
        let Some(page) = page.filter(|page| page.edits != known) else {
            seen = changes;
            continue;
        };
        // No program runs yet: a send that the page still shows is over.
        if std::mem::take(&mut first) {
            show(service, State::new(WIRELESS_IDLE));
        }
        failures += 1;
        let (read, detail) = match run(package, service, host) {
            Ok((
                Work {
                    read: Some(read), ..
                },
                true,
            )) => {
                (known, failures) = (read, 0);
                continue;
            }
            Ok((work, _)) if !work.sending && failures < TRIES => {
                std::thread::sleep(RETRY);
                continue;
            }
            Ok((work, _)) => (work.read, WIRELESS_DETAIL_NONE),
            Err(_) => (None, WIRELESS_DETAIL_PROGRAM),
        };
        // It starts again only after another change.
        (known, failures) = (read.unwrap_or(page.edits), 0);
        show(
            service,
            State {
                taken: page.request,
                detail,
                ..State::new(WIRELESS_FAILED)
            },
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{os::unix::net::UnixStream, sync::atomic::AtomicU32};

    struct Camera;
    impl Mailbox for Camera {
        fn changes(&self) -> Option<u32> {
            Some(7)
        }
        fn exchange(&self, command: u32, payload: &[u8]) -> Option<(u32, Vec<u8>)> {
            match command {
                CONTROL_WIRELESS_READ => Some((0, vec![3, 0, 0, 0])),
                CONTROL_WIRELESS_STATE => Some((0, payload.to_vec())),
                CONTROL_WIRELESS_LIST => Some((CONTROL_INVALID, Vec::new())),
                _ => panic!("command {command}"),
            }
        }
    }

    #[test]
    fn the_program_reaches_its_page_only() {
        let (away, upload) = (AtomicBool::new(false), Mutex::new(()));
        let waits = AtomicU32::new(0);
        let (program, service) = UnixStream::pair().unwrap();
        std::thread::scope(|scope| {
            let service = scope.spawn(|| {
                let host = Host {
                    away: &away,
                    upload: &upload,
                    // No connection until this returns.
                    access_point: &|| {
                        assert!(away.load(Ordering::SeqCst) && upload.try_lock().is_err());
                        waits.fetch_add(1, Ordering::SeqCst);
                    },
                };
                answer(&mut &service, &mut &service, &Camera, &host)
            });
            let client = Client::new(&program, &program);
            assert_eq!(client.changes().unwrap(), Some(7));
            let sending = State::new(WIRELESS_SENDING).payload();
            assert_eq!(sending.len(), CONTROL_WIRELESS_STATE_BYTES);
            let state = client.exchange(CONTROL_WIRELESS_STATE, &sending).unwrap();
            assert_eq!(state, Some(sending));
            assert_eq!(client.exchange(CONTROL_WIRELESS_LIST, &[]).unwrap(), None);
            assert_eq!(client.exchange(CONTROL_MODULE_SET, &[]).unwrap(), None);
            assert!(client
                .exchange(CONTROL_WIRELESS_READ, &[])
                .unwrap()
                .is_some());
            // The phone changes the camera.
            let phone = upload.lock().unwrap();
            assert!(!client.leave().unwrap() && !away.load(Ordering::SeqCst));
            drop(phone);
            assert!(client.leave().unwrap() && away.load(Ordering::SeqCst));
            assert!(upload.try_lock().is_err());
            client.back().unwrap();
            assert!(!away.load(Ordering::SeqCst) && client.leave().unwrap());
            // The service takes connections again after a program that ends.
            program.shutdown(std::net::Shutdown::Both).unwrap();
            // It ended while the page showed a send.
            let work = Work {
                read: Some(3),
                sending: true,
            };
            assert_eq!(service.join().unwrap(), work);
            assert_eq!(waits.load(Ordering::SeqCst), 2);
            assert!(!away.load(Ordering::SeqCst) && upload.try_lock().is_ok());
        });
    }
}
