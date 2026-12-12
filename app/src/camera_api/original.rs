//! The original file of a photo of the card, from the camera's own photo
//! service (`/v1/photos/<folder>/<file>` on port 80), not from the GRKit
//! service: the camera's service sends a file without the turns of GRKit's,
//! and a photo is 10 to 40 MB. The download runs on a thread of its own and
//! writes the file as it comes, so the phone never holds it in memory.

use std::{
    fs::{self, File},
    io::{self, BufRead, BufReader, Read, Write},
    net::ToSocketAddrs,
    path::{Path, PathBuf},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    time::{Duration, Instant},
};

use crate::domain::changes;

const CONNECT_TIMEOUT: Duration = Duration::from_secs(10);
/// How long the camera may send nothing before the download fails.
const SILENCE_LIMIT: Duration = Duration::from_secs(30);
/// How often the thread looks at the stop flag while it waits for data.
const READ_POLL: Duration = Duration::from_millis(500);
/// The longest status line and headers.
const MAX_HEAD: usize = 16 * 1024;
/// The bytes between two progress reports.
const REPORT_STEP: u64 = 256 * 1024;

/// What the download thread tells the app.
pub(crate) enum Event {
    /// The bytes received, of the length the camera announced.
    Received(u64, Option<u64>),
    Done(io::Result<()>),
}

/// The camera's own photo service: the host of the GRKit service, on the
/// default port. In a development build, `GRKIT_CAMERA_PHOTOS_URL`
/// overrides it.
pub(crate) fn photos_base() -> String {
    if cfg!(demo)
        && let Some(url) = crate::platform::config_value("GRKIT_CAMERA_PHOTOS_URL")
    {
        return url.trim().trim_end_matches('/').to_owned();
    }
    let base = super::camera_http_base();
    let authority = base
        .strip_prefix("http://")
        .and_then(|rest| rest.split('/').next())
        .unwrap_or_default();
    // `[::1]` has no port; `host:port` drops it.
    let host = if authority.ends_with(']') {
        authority
    } else {
        authority
            .rsplit_once(':')
            .map_or(authority, |(host, _)| host)
    };
    format!("http://{host}/v1/photos")
}

/// Download `url` to `dest` on a thread. The thread ends with one
/// [`Event::Done`]; a set `stop` ends it with `Interrupted`. A failed
/// download leaves no file.
pub(crate) fn start(
    url: String,
    dest: PathBuf,
    stop: Arc<AtomicBool>,
) -> async_channel::Receiver<Event> {
    let (tx, rx) = async_channel::unbounded();
    let thread_tx = tx.clone();
    let spawned = std::thread::Builder::new()
        .name("grkit-original".into())
        .spawn(move || {
            let result = download(&url, &dest, &stop, &|received, length| {
                let _ = thread_tx.try_send(Event::Received(received, length));
            })
            .map_err(|error| {
                if stop.load(Ordering::Relaxed) {
                    io::ErrorKind::Interrupted.into()
                } else {
                    error
                }
            });
            if result.is_err() {
                let _ = fs::remove_file(&dest);
            }
            let _ = thread_tx.try_send(Event::Done(result));
        });
    if let Err(error) = spawned {
        let _ = tx.try_send(Event::Done(Err(error)));
    }
    rx
}

fn invalid(message: impl Into<String>) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message.into())
}

fn download(
    url: &str,
    dest: &Path,
    stop: &AtomicBool,
    report: &dyn Fn(u64, Option<u64>),
) -> io::Result<()> {
    let authority =
        changes::authority(url).ok_or_else(|| invalid(format!("Not an HTTP URL: {url}")))?;
    let path = url
        .strip_prefix("http://")
        .and_then(|rest| rest.find('/').map(|at| &rest[at..]))
        .unwrap_or("/");
    let address = authority
        .to_socket_addrs()?
        .next()
        .ok_or_else(|| invalid(format!("No address for {authority}")))?;
    let mut socket = crate::platform::connect_socket(address, CONNECT_TIMEOUT)?;
    socket.set_write_timeout(Some(CONNECT_TIMEOUT))?;
    socket.set_read_timeout(Some(READ_POLL))?;
    // HTTP/1.0: the camera's service (Crow) answers with Content-Length,
    // without chunks, and closes.
    write!(
        socket,
        "GET {path} HTTP/1.0\r\nHost: {authority}\r\nConnection: close\r\n\r\n"
    )?;
    let reader = Patient {
        inner: socket,
        stop,
        heard: Instant::now(),
    };
    let mut file = File::create(dest)?;
    read_response(reader, &mut file, report)?;
    file.sync_all()
}

/// A socket read that waits through the poll timeouts until the camera has
/// been silent for [`SILENCE_LIMIT`], and ends when `stop` is set.
struct Patient<'a, R> {
    inner: R,
    stop: &'a AtomicBool,
    heard: Instant,
}

impl<R: Read> Read for Patient<'_, R> {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        loop {
            // Not `Interrupted`, which the std readers retry.
            if self.stop.load(Ordering::Relaxed) {
                return Err(io::ErrorKind::ConnectionAborted.into());
            }
            match self.inner.read(buffer) {
                Ok(read) => {
                    self.heard = Instant::now();
                    return Ok(read);
                }
                Err(error)
                    if matches!(
                        error.kind(),
                        io::ErrorKind::WouldBlock | io::ErrorKind::TimedOut
                    ) && self.heard.elapsed() < SILENCE_LIMIT => {}
                Err(error) => return Err(error),
            }
        }
    }
}

/// Write the body of an HTTP response to `out`. The body must be a JPEG or
/// a DNG: the camera answers some failures with a JSON body and status 200.
fn read_response(
    reader: impl Read,
    out: &mut impl Write,
    report: &dyn Fn(u64, Option<u64>),
) -> io::Result<()> {
    let mut reader = BufReader::with_capacity(64 * 1024, reader);
    let mut head = Vec::new();
    while !head.ends_with(b"\r\n\r\n") {
        if head.len() > MAX_HEAD || reader.read_until(b'\n', &mut head)? == 0 {
            return Err(invalid("The camera sent no complete answer"));
        }
    }
    let head = String::from_utf8_lossy(&head);
    let mut lines = head.split("\r\n");
    let status = lines
        .next()
        .and_then(|line| line.split(' ').nth(1))
        .and_then(|code| code.parse::<u16>().ok())
        .ok_or_else(|| invalid("The camera sent no status"))?;
    if status != 200 {
        return Err(invalid(format!("The camera answered HTTP {status}")));
    }
    let length = lines
        .filter_map(|line| line.split_once(':'))
        .find(|(name, _)| name.trim().eq_ignore_ascii_case("content-length"))
        .and_then(|(_, value)| value.trim().parse::<u64>().ok());
    let mut received = 0_u64;
    let mut reported = 0_u64;
    let mut buffer = vec![0; 64 * 1024];
    // The body ends at its announced length, else where the camera closes.
    while length.is_none_or(|length| received < length) {
        let left = length.map_or(buffer.len() as u64, |length| length - received);
        let want = buffer
            .len()
            .min(usize::try_from(left).unwrap_or(usize::MAX));
        let read = reader.read(&mut buffer[..want])?;
        if read == 0 {
            break;
        }
        if received == 0 && !photo_start(&buffer[..read]) {
            let start = String::from_utf8_lossy(&buffer[..read.min(200)]).into_owned();
            return Err(invalid(format!("The camera sent no photo: {start}")));
        }
        out.write_all(&buffer[..read])?;
        received += read as u64;
        if received - reported >= REPORT_STEP {
            reported = received;
            report(received, length);
        }
    }
    if received == 0 || length.is_some_and(|length| received < length) {
        return Err(io::ErrorKind::UnexpectedEof.into());
    }
    report(received, length);
    Ok(())
}

/// Whether `bytes` start as a JPEG or as a DNG (a TIFF).
fn photo_start(bytes: &[u8]) -> bool {
    bytes.starts_with(&[0xFF, 0xD8]) || bytes.starts_with(b"II*\0") || bytes.starts_with(b"MM\0*")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(answer: &[u8]) -> io::Result<Vec<u8>> {
        let mut out = Vec::new();
        read_response(answer, &mut out, &|_, _| {}).map(|()| out)
    }

    #[test]
    fn the_body_of_a_photo_is_written_and_a_json_answer_is_refused() {
        // Bytes past the length are not the photo's.
        let photo = read(b"HTTP/1.1 200 OK\r\nContent-Length: 4\r\n\r\n\xFF\xD8\xFF\xD9++");
        assert_eq!(photo.unwrap(), b"\xFF\xD8\xFF\xD9");
        let short = read(b"HTTP/1.1 200 OK\r\nContent-Length: 9\r\n\r\n\xFF\xD8\xFF\xD9");
        assert_eq!(short.unwrap_err().kind(), io::ErrorKind::UnexpectedEof);
        let error = read(b"HTTP/1.1 200 OK\r\n\r\n{\"errCode\":404}");
        assert_eq!(error.unwrap_err().kind(), io::ErrorKind::InvalidData);
    }
}
