//! The GRKit service on the camera's Linux: a small HTTP server that a phone
//! reaches over the camera's Wi-Fi. The resident loader starts it with
//! `SCAN.SH serve` when the camera's access point comes up, and stops it
//! when the access point goes down.
//!
//! The service answers one request on each connection and then closes it. It
//! admits a bounded number of connections and waits in `accept` between
//! them. Every path starts with `/v<PROTOCOL>/`. The port has no other
//! service, so the paths do not name GRKit. `connection` answers one
//! connection, `route` maps each path to its route, `api` admits and answers
//! the requests, `resources` has the Looks, recipes, modules, and settings,
//! and `changes` has the one connection that stays open.
//!
//! Soon after power-on the card may not be readable yet. Then a resource
//! that reads the card answers 503 and the client can retry.

pub mod access_point;
pub mod api;
pub mod camera_api;
pub mod camera_looks;
pub mod changes;
pub(crate) mod codec;
pub mod connection;
pub mod control;
pub(crate) mod directory;
pub mod identity;
pub mod looks;
pub mod photos;
pub mod protocol;
pub mod resources;
pub mod route;
pub mod runtime_backend;
pub mod sync;
pub mod transport;
pub mod trust;
pub mod update;
pub mod wireless;

use grkit_core::{
    card::LINUX_DATA_DIRECTORY,
    runtime::{BOOT_LOG, BOOT_MARK},
};
use serde_json::{json, Map, Value};
use std::io::{self, Read};

/// The TCP port of the service. The camera's own HTTP API uses port 80.
pub const PORT: u16 = 8080;
/// The version of the protocol, which every path names.
pub const PROTOCOL: u32 = 1;
/// The largest request head that the service reads.
pub const MAX_HEAD: usize = 8 * 1024;
/// The most bytes of one file that a response holds.
pub const MAX_FILE: usize = 64 * 1024;
/// The most boot log lines of this start that the diagnostics give.
const MAX_BOOT_LINES: usize = 50;

/// The kernel files that `diag` gives: the mounts, the interfaces,
/// addresses, routes, sockets, and neighbors of the network, and the load and
/// the memory of the system and of the service.
pub const DIAG_FILES: [&str; 13] = [
    "/proc/version",
    "/proc/mounts",
    "/proc/uptime",
    "/proc/loadavg",
    "/proc/meminfo",
    "/proc/self/stat",
    "/proc/self/status",
    "/proc/net/dev",
    "/proc/net/route",
    "/proc/net/fib_trie",
    "/proc/net/tcp",
    "/proc/net/udp",
    "/proc/net/arp",
];

/// The system files that the diagnostics read (`DIAG_FILES`). The camera
/// reads the real files; the tests give their own.
pub trait SystemFiles {
    /// The text of the file at `path`, at most `MAX_FILE` bytes, or `None`
    /// if the file cannot be read.
    fn read(&self, path: &str) -> Option<String>;
}

/// The files of the running system.
pub struct System;

impl SystemFiles for System {
    fn read(&self, path: &str) -> Option<String> {
        let file = std::fs::File::open(path).ok()?;
        let mut bytes = Vec::new();
        file.take(MAX_FILE as u64).read_to_end(&mut bytes).ok()?;
        Some(String::from_utf8_lossy(&bytes).into_owned())
    }
}

/// The two ends of a connection, as the service saw them.
pub struct Connection {
    pub local: String,
    pub peer: String,
}

/// A request that the service accepts: the method, the path without the
/// query, its query and headers, and the length of its body.
#[derive(Debug, PartialEq, Eq)]
pub struct Request {
    pub method: String,
    pub path: String,
    pub length: usize,
    pub query: Option<String>,
    pub headers: std::collections::BTreeMap<String, String>,
}

/// What a request can change and read besides the files: the card and the
/// camera (`update::Device`), which the camera's own HTTP API describes.
pub struct Env<'a> {
    pub files: &'a dyn SystemFiles,
    pub connection: &'a Connection,
    pub card: &'a update::Card,
    pub device: &'a dyn Fn() -> anyhow::Result<update::Device>,
}

pub(crate) fn reason(status: u16) -> &'static str {
    match status {
        200 => "OK",
        201 => "Created",
        202 => "Accepted",
        204 => "No Content",
        304 => "Not Modified",
        400 => "Bad Request",
        403 => "Forbidden",
        404 => "Not Found",
        405 => "Method Not Allowed",
        409 => "Conflict",
        412 => "Precondition Failed",
        413 => "Content Too Large",
        415 => "Unsupported Media Type",
        417 => "Expectation Failed",
        422 => "Unprocessable Content",
        428 => "Precondition Required",
        500 => "Internal Server Error",
        503 => "Service Unavailable",
        507 => "Insufficient Storage",
        _ => "Error",
    }
}
pub(crate) fn error_code(status: u16) -> protocol::ProblemCode {
    use protocol::ProblemCode;
    match status {
        400 => ProblemCode::InvalidRequest,
        403 => ProblemCode::AccessDenied,
        404 => ProblemCode::NotFound,
        405 => ProblemCode::MethodNotAllowed,
        409 => ProblemCode::Conflict,
        413 => ProblemCode::BodyTooLarge,
        417 => ProblemCode::UnsupportedExpectation,
        503 => ProblemCode::Unavailable,
        _ => ProblemCode::RequestFailed,
    }
}

/// Reads the request head from `stream`: the bytes up to and with the empty
/// line, at most `MAX_HEAD` bytes. Preserve any body prefix read with the head.
pub fn read_head(stream: &mut impl Read) -> io::Result<Vec<u8>> {
    let mut head = Vec::new();
    let mut buffer = [0; 1024];
    while !head.windows(4).any(|window| window == b"\r\n\r\n") {
        if head.len() >= MAX_HEAD {
            return Err(io::Error::new(io::ErrorKind::InvalidData, "head too long"));
        }
        let count = stream.read(&mut buffer[..(MAX_HEAD - head.len()).min(1024)])?;
        if count == 0 {
            return Err(io::ErrorKind::UnexpectedEof.into());
        }
        head.extend_from_slice(&buffer[..count]);
    }
    Ok(head)
}

/// The end of the head in `bytes`, after its empty line.
pub fn head_end(bytes: &[u8]) -> Option<usize> {
    bytes
        .windows(4)
        .position(|window| window == b"\r\n\r\n")
        .map(|at| at + 4)
}

/// The request of a request head, or `None` if the request line is not
/// `<method> <path> HTTP/1.x` or its `Content-Length` is not a number.
pub fn parse(head: &[u8]) -> Option<Request> {
    let text = std::str::from_utf8(&head[..head_end(head).unwrap_or(head.len())]).ok()?;
    let mut lines = text.split("\r\n");
    let mut parts = lines.next()?.split(' ');
    let (method, target, version) = (parts.next()?, parts.next()?, parts.next()?);
    if parts.next().is_some() || !version.starts_with("HTTP/1.") || !target.starts_with('/') {
        return None;
    }
    if !matches!(version, "HTTP/1.0" | "HTTP/1.1")
        || target.contains('#')
        || target.bytes().any(|c| c <= 32 || c == 127)
        || !method.bytes().all(|c| c.is_ascii_uppercase())
    {
        return None;
    }
    let mut headers = std::collections::BTreeMap::new();
    for line in lines.take_while(|line| !line.is_empty()) {
        let (name, value) = line.split_once(':')?;
        if name.is_empty()
            || !name
                .bytes()
                .all(|c| c.is_ascii_alphanumeric() || b"!#$%&'*+-.^_`|~".contains(&c))
            || value.bytes().any(|c| (c < 32 && c != b'\t') || c == 127)
        {
            return None;
        }
        // Reject ambiguous framing and duplicated admission headers.
        if headers
            .insert(name.to_ascii_lowercase(), value.trim().to_owned())
            .is_some()
        {
            return None;
        }
    }
    if headers.contains_key("transfer-encoding") {
        return None;
    }
    let length = match headers.get("content-length") {
        Some(value) if !value.is_empty() && value.bytes().all(|c| c.is_ascii_digit()) => {
            value.parse().ok()?
        }
        Some(_) => return None,
        None => 0,
    };
    let (path, query) = target
        .split_once('?')
        .map_or((target, None), |(p, q)| (p, Some(q.to_owned())));
    Some(Request {
        method: method.to_owned(),
        path: path.to_owned(),
        length,
        query,
        headers,
    })
}

/// `GET debug/diagnostics`: the service version, the Linux uptime, how this
/// start installed GRKit and the boot log lines of this start, the addresses
/// of the connection, the kernel's network, memory, and process files as
/// text, and the effect files of the card.
pub fn diagnostics(env: &Env<'_>) -> api::Reply {
    let files = env.files;
    let mut body = diag(files, env.connection);
    body["version"] = json!(env!("CARGO_PKG_VERSION"));
    body["uptime"] = json!(files.read("/proc/uptime").and_then(|text| text
        .split_whitespace()
        .next()?
        .parse::<f64>()
        .ok()));
    let log = files.read(&format!("{LINUX_DATA_DIRECTORY}/{BOOT_LOG}"));
    let linux = files.read(BOOT_MARK).is_some();
    let boot = log.as_deref().map(|log| this_start(log, linux));
    body["start"] = start(linux, boot.as_deref());
    body["slots"] = env.card.slots();
    body["boot"] =
        json!(boot.map(|lines| lines[lines.len().saturating_sub(MAX_BOOT_LINES)..].to_vec()));
    let trusted =
        trust::installed_release(env.card.root(), env.card.slot(), env.card.release_keys())
            .map(|release| release.official_looks.into_values().collect())
            .unwrap_or_default();
    body["lookLibrary"] = match looks::inventory(env.card.root(), &trusted) {
        Ok(inventory) => inventory,
        Err(error) => json!({"available": false, "detail": format!("{error:#}")}),
    };
    api::Reply::json(200, body)
}

/// How this start installed GRKit: `fast` through the fast-boot files, or
/// `linux` with the `fast-boot` line of the loader that tells why the start
/// did not use them, or null when the loader wrote none.
fn start(linux: bool, boot: Option<&[&str]>) -> Value {
    if !linux {
        return json!({ "path": "fast" });
    }
    let reason = boot
        .unwrap_or_default()
        .iter()
        .rev()
        .find_map(|line| line.strip_prefix(FAST_BOOT_PREFIX));
    json!({ "path": "linux", "fastBoot": reason })
}

/// The `fast-boot` lines of the loader start with this word.
const FAST_BOOT_PREFIX: &str = "fast-boot ";

/// The boot log lines of this start. A start through Linux begins at the
/// last `load` line, which the first `SCAN.SH` of a power-on writes, with
/// the `fast-boot` lines that the loader wrote just before it. A start
/// through the fast-boot files writes no line, so it has none.
fn this_start(log: &str, linux: bool) -> Vec<&str> {
    if !linux {
        return Vec::new();
    }
    let lines: Vec<&str> = log.lines().collect();
    let load = lines
        .iter()
        .rposition(|line| line.split_whitespace().nth(1) == Some("load"))
        .unwrap_or(0);
    let first = lines[..load]
        .iter()
        .rposition(|line| !line.starts_with(FAST_BOOT_PREFIX))
        .map_or(0, |last_other| last_other + 1);
    lines[first..].to_vec()
}

fn diag(files: &dyn SystemFiles, connection: &Connection) -> Value {
    let texts: Map<String, Value> = DIAG_FILES
        .iter()
        .map(|path| ((*path).to_owned(), json!(files.read(path))))
        .collect();
    json!({
        "connection": { "local": connection.local, "peer": connection.peer },
        "files": texts,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;

    struct Fake(BTreeMap<String, String>);

    impl SystemFiles for Fake {
        fn read(&self, path: &str) -> Option<String> {
            self.0.get(path).cloned()
        }
    }

    fn fake(entries: &[(&str, &str)]) -> Fake {
        Fake(
            entries
                .iter()
                .map(|(path, text)| ((*path).to_owned(), (*text).to_owned()))
                .collect(),
        )
    }

    fn connection() -> Connection {
        Connection {
            local: "192.168.0.1:8080".into(),
            peer: "192.168.0.2:50000".into(),
        }
    }

    /// The body of the diagnostics with `files`, on a card with no package
    /// folder and a camera that does not answer.
    fn get(files: &Fake) -> Value {
        let dir = tempfile::tempdir().unwrap();
        let card = update::Card::new(dir.path(), grkit_core::runtime::update::Slot::Base);
        let reply = diagnostics(&Env {
            files,
            connection: &connection(),
            card: &card,
            device: &|| anyhow::bail!("no camera"),
        });
        assert_eq!(reply.status, 200);
        serde_json::from_slice(&reply.body).unwrap()
    }

    #[test]
    fn a_head_ends_at_the_empty_line() {
        let mut input: &[u8] = b"GET / HTTP/1.1\r\nHost: x\r\n\r\nbody";
        let head = read_head(&mut input).unwrap();
        assert!(head.starts_with(b"GET / HTTP/1.1\r\n"));
        assert!(head.windows(4).any(|w| w == b"\r\n\r\n"));
    }

    #[test]
    fn a_head_without_its_end_is_an_error() {
        let mut short: &[u8] = b"GET / HTTP/1.1\r\n";
        assert_eq!(
            read_head(&mut short).unwrap_err().kind(),
            io::ErrorKind::UnexpectedEof
        );
        let long = vec![b'a'; MAX_HEAD + 10];
        assert_eq!(
            read_head(&mut long.as_slice()).unwrap_err().kind(),
            io::ErrorKind::InvalidData
        );
    }

    #[test]
    fn the_request_line_gives_the_method_and_the_path() {
        assert_eq!(
            parse(b"GET /v1/status?x=1 HTTP/1.1\r\n\r\n"),
            Some(Request {
                method: "GET".into(),
                path: "/v1/status".into(),
                length: 0,
                query: Some("x=1".into()),
                headers: Default::default(),
            })
        );
        assert_eq!(
            parse(b"PUT /v1/update HTTP/1.1\r\ncontent-length: 12\r\n\r\nabc")
                .unwrap()
                .length,
            12
        );
        assert_eq!(parse(b"PUT /a HTTP/1.1\r\nContent-Length: x\r\n\r\n"), None);
        assert_eq!(parse(b"GET /a HTTP/2\r\n\r\n"), None);
        assert_eq!(parse(b"GET a HTTP/1.1\r\n\r\n"), None);
        assert_eq!(parse(b"GET /a HTTP/1.1 x\r\n\r\n"), None);
        assert_eq!(parse(b"\xff\xfe\r\n\r\n"), None);
    }

    #[test]
    fn diagnostics_give_the_version_the_uptime_and_this_start() {
        let files = fake(&[
            ("/proc/uptime", "12.50 20.00\n"),
            ("/tmp/grkit-boot", ""),
            (
                "/media/storage1/GRKIT/BOOT.TXT",
                "1.0 load\n1.1 scan 0\n2.0 load\n2.1 scan-start\n2.2 scan 0\n",
            ),
        ]);
        let body = get(&files);
        assert_eq!(body["version"], env!("CARGO_PKG_VERSION"));
        assert_eq!(body["uptime"], 12.5);
        assert_eq!(
            body["boot"],
            json!(["2.0 load", "2.1 scan-start", "2.2 scan 0"])
        );
        assert_eq!(body["start"], json!({"path": "linux", "fastBoot": null}));
        let empty = get(&fake(&[]));
        assert!(empty["uptime"].is_null());
        assert!(empty["boot"].is_null());
    }

    /// A start that fell back to Linux keeps the line that tells why.
    #[test]
    fn diagnostics_give_why_a_start_did_not_use_the_fast_boot_files() {
        let files = fake(&[
            ("/tmp/grkit-boot", ""),
            (
                "/media/storage1/GRKIT/BOOT.TXT",
                "fast-boot scan 37, Linux used\n1.0 load\n1.1 scan 0\n\
                 fast-boot install 39, Linux used\n2.0 load\n2.1 scan 0\n",
            ),
        ]);
        let body = get(&files);
        assert_eq!(
            body["boot"],
            json!(["fast-boot install 39, Linux used", "2.0 load", "2.1 scan 0"])
        );
        assert_eq!(
            body["start"],
            json!({"path": "linux", "fastBoot": "install 39, Linux used"})
        );
    }

    /// The reason stays when the lines of the start pass `MAX_BOOT_LINES`.
    #[test]
    fn a_long_start_keeps_its_fast_boot_reason() {
        let log: String = [
            "fast-boot off: official firmware\n".to_owned(),
            "0.0 load\n".to_owned(),
        ]
        .into_iter()
        .chain((1..=80).map(|n| format!("{n}.0 step\n")))
        .collect();
        let files = fake(&[
            ("/tmp/grkit-boot", ""),
            ("/media/storage1/GRKIT/BOOT.TXT", &log),
        ]);
        let body = get(&files);
        assert_eq!(body["boot"].as_array().unwrap().len(), MAX_BOOT_LINES);
        assert_eq!(body["start"]["fastBoot"], "off: official firmware");
    }

    /// A start through the fast-boot files writes no boot line, so the lines
    /// of an earlier start are not this start's.
    #[test]
    fn a_fast_start_has_no_boot_lines() {
        let files = fake(&[(
            "/media/storage1/GRKIT/BOOT.TXT",
            "fast-boot scan 37, Linux used\n1.0 load\n1.1 scan 0\n",
        )]);
        let body = get(&files);
        assert_eq!(body["boot"], json!([]));
        assert_eq!(body["start"], json!({"path": "fast"}));
    }

    #[test]
    fn diagnostics_keep_the_last_boot_lines() {
        let log: String = std::iter::once("0.0 load\n".to_owned())
            .chain((1..=80).map(|n| format!("{n}.0 step\n")))
            .collect();
        let files = fake(&[
            ("/tmp/grkit-boot", ""),
            ("/media/storage1/GRKIT/BOOT.TXT", &log),
        ]);
        let boot = get(&files)["boot"].clone();
        let boot = boot.as_array().unwrap();
        assert_eq!(boot.len(), MAX_BOOT_LINES);
        assert_eq!(boot.last().unwrap(), "80.0 step");
    }

    #[test]
    fn diagnostics_give_the_connection_and_each_file() {
        let files = fake(&[("/proc/net/dev", "lo: 0\n")]);
        let body = get(&files);
        assert_eq!(body["connection"]["local"], "192.168.0.1:8080");
        assert_eq!(body["connection"]["peer"], "192.168.0.2:50000");
        let texts = body["files"].as_object().unwrap();
        assert_eq!(texts.len(), DIAG_FILES.len());
        assert_eq!(texts["/proc/net/dev"], "lo: 0\n");
        assert!(texts["/proc/net/arp"].is_null());
    }

    #[test]
    fn ambiguous_or_unsupported_framing_is_rejected() {
        for headers in [
            "Content-Length: 1\r\nContent-Length: 2\r\n",
            "Transfer-Encoding: chunked\r\n",
            "Content-Length: +1\r\n",
            "Host: one\r\nhost: two\r\n",
            "Host : invalid\r\n",
            " folded: invalid\r\n",
            "Bad header\r\n",
        ] {
            assert!(
                parse(format!("PUT /v1/update HTTP/1.1\r\n{headers}\r\n").as_bytes()).is_none(),
                "{headers}"
            );
        }
        assert!(parse(b"GET /v1/ping#fragment HTTP/1.1\r\n\r\n").is_none());
        assert!(parse(b"GET /v1/ping HTTP/1.9\r\n\r\n").is_none());
    }

    #[test]
    fn a_response_has_its_length_and_closes() {
        let bytes = api::Reply::error(404, "not found").to_bytes();
        let text = String::from_utf8(bytes).unwrap();
        let (head, body) = text.split_once("\r\n\r\n").unwrap();
        assert!(head.starts_with("HTTP/1.1 404 Not Found\r\n"));
        assert!(head.contains(&format!("Content-Length: {}", body.len())));
        assert!(head.contains("Connection: close"));
        assert_eq!(
            serde_json::from_str::<Value>(body).unwrap()["detail"],
            "not found"
        );
    }
}
