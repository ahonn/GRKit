//! The app's log lines, kept in files on the phone so that a person can
//! export them with the details of a failed connect (Export Diagnostic
//! Logs). The platform logger keeps the same lines in logcat or stderr,
//! which a person cannot reach. The lines stay on the phone until the
//! person exports them.
//!
//! The files are `logs/grkit-<UTC date>.log` in the app's data directory.
//! A day's file that reaches [`FILE_LIMIT`] moves to
//! `grkit-<date>.0.log`, which replaces an earlier one. Files older than
//! [`KEPT_DAYS`] go when the log opens. Lines from before the log opens
//! wait in memory.

use std::fs::{self, File, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

/// Days of lines kept, today included.
const KEPT_DAYS: u64 = 7;
/// The largest log file, in bytes.
const FILE_LIMIT: u64 = 2 * 1024 * 1024;
/// The longest line kept, in characters.
const LINE_CHARS: usize = 400;
/// Lines kept in memory before the log opens.
const EARLY_LINES: usize = 300;
const PREFIX: &str = "grkit-";
/// The folder of the exported file, emptied at each export and open: a
/// share target may still read the last one.
const EXPORTS: &str = "exports";

static LOG: Mutex<Log> = Mutex::new(Log::new());

/// Write the log to `logs` in `data_dir` from now on.
pub fn open(data_dir: &Path) {
    lock().open(data_dir.join("logs"), now_secs());
}

/// Keep `line`, stamped with the UTC time.
pub fn record(line: &str) {
    lock().record(now_secs(), line);
}

/// A file of `header` and then the kept lines, oldest first, to share.
pub fn export(header: &str) -> io::Result<PathBuf> {
    lock().export(now_secs(), header)
}

fn lock() -> std::sync::MutexGuard<'static, Log> {
    LOG.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}

fn now_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |since| since.as_secs())
}

struct Log {
    dir: Option<PathBuf>,
    /// The day's open file, its day and its size.
    file: Option<(u64, File, u64)>,
    early: Vec<String>,
}

impl Log {
    const fn new() -> Self {
        Self {
            dir: None,
            file: None,
            early: Vec::new(),
        }
    }

    fn open(&mut self, dir: PathBuf, now: u64) {
        if fs::create_dir_all(&dir).is_err() {
            return;
        }
        prune(&dir, now / 86_400);
        let _ = fs::remove_dir_all(dir.join(EXPORTS));
        self.dir = Some(dir);
        self.file = None;
        for line in std::mem::take(&mut self.early) {
            self.write(now, &line);
        }
    }

    fn record(&mut self, now: u64, line: &str) {
        let mut text = format!("{} {line}", stamp(now));
        if let Some((cut, _)) = text.char_indices().nth(LINE_CHARS) {
            text.truncate(cut);
        }
        if self.dir.is_some() {
            self.write(now, &text);
        } else if self.early.len() < EARLY_LINES {
            self.early.push(text);
        }
    }

    /// Append `text` to the day's file. A line that cannot be written is
    /// lost: the log has no place to say so.
    fn write(&mut self, now: u64, text: &str) {
        let Some(dir) = &self.dir else { return };
        let day = now / 86_400;
        let bytes = text.len() as u64 + 1;
        let full = |size: u64| size + bytes > FILE_LIMIT;
        if self
            .file
            .as_ref()
            .is_none_or(|(open, _, size)| *open != day || full(*size))
        {
            self.file = None;
            let path = dir.join(file_name(day, ""));
            if full(fs::metadata(&path).map_or(0, |meta| meta.len())) {
                let _ = fs::rename(&path, dir.join(file_name(day, ".0")));
            }
            let Ok(file) = OpenOptions::new().create(true).append(true).open(&path) else {
                return;
            };
            let size = file.metadata().map_or(0, |meta| meta.len());
            self.file = Some((day, file, size));
        }
        if let Some((_, file, size)) = &mut self.file
            && writeln!(file, "{text}").is_ok()
        {
            *size += bytes;
        }
    }

    fn export(&mut self, now: u64, header: &str) -> io::Result<PathBuf> {
        let dir = self
            .dir
            .clone()
            .ok_or_else(|| io::Error::other("no log directory"))?;
        let exports = dir.join(EXPORTS);
        let _ = fs::remove_dir_all(&exports);
        fs::create_dir_all(&exports)?;
        let mut out = format!("{header}\n");
        for path in log_files(&dir)? {
            out.push_str(&fs::read_to_string(path)?);
        }
        let (date, time) = civil(now);
        let name = format!("GRKit-diagnostics-{date}-{}.txt", time.replace(':', ""));
        let path = exports.join(name);
        fs::write(&path, out)?;
        Ok(path)
    }
}

fn file_name(day: u64, part: &str) -> String {
    format!("{PREFIX}{}{part}.log", civil(day * 86_400).0)
}

/// The log files, oldest first: by date, and a day's moved part first.
fn log_files(dir: &Path) -> io::Result<Vec<PathBuf>> {
    let mut files: Vec<PathBuf> = fs::read_dir(dir)?
        .filter_map(|entry| entry.ok().map(|entry| entry.path()))
        .filter(|path| {
            path.file_name()
                .and_then(|name| name.to_str())
                .is_some_and(|name| name.starts_with(PREFIX) && name.ends_with(".log"))
        })
        .collect();
    // `.0.log` sorts before `.log`.
    files.sort();
    Ok(files)
}

/// Remove the files of days before the last [`KEPT_DAYS`].
fn prune(dir: &Path, today: u64) {
    let first = file_name(today.saturating_sub(KEPT_DAYS - 1), "");
    // Names sort by date: an older day sorts before the first kept one.
    let first = first.trim_end_matches(".log");
    for path in log_files(dir).unwrap_or_default() {
        if path
            .file_name()
            .and_then(|name| name.to_str())
            .is_some_and(|name| name < first)
        {
            let _ = fs::remove_file(path);
        }
    }
}

/// `2026-12-08T10:11:12Z`.
fn stamp(secs: u64) -> String {
    let (date, time) = civil(secs);
    format!("{date}T{time}Z")
}

/// The UTC date (`2026-12-08`) and time (`10:11:12`) of `secs` since the
/// Unix epoch (the civil-from-days algorithm of Howard Hinnant).
fn civil(secs: u64) -> (String, String) {
    let days = (secs / 86_400) as i64;
    let rest = secs % 86_400;
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    (
        format!("{year:04}-{month:02}-{day:02}"),
        format!("{:02}:{:02}:{:02}", rest / 3600, rest / 60 % 60, rest % 60),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    const DAY: u64 = 86_400;
    /// 2026-12-08T00:00:00Z.
    const DEC_8: u64 = 20_795 * DAY;

    fn temp_dir() -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "grkit-diag-test-{}-{}",
            std::process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn stamps_the_utc_date_and_time() {
        assert_eq!(stamp(DEC_8 + 3661), "2026-12-08T01:01:01Z");
        assert_eq!(stamp(0), "1970-01-01T00:00:00Z");
    }

    #[test]
    fn exports_the_kept_days_oldest_first_after_the_header() {
        let dir = temp_dir();
        let logs = dir.join("logs");
        fs::create_dir_all(&logs).unwrap();
        fs::write(logs.join("grkit-2026-12-01.log"), "too old\n").unwrap();
        fs::write(logs.join("grkit-2026-12-02.log"), "kept\n").unwrap();
        // Today's file has room for less than a line.
        let full = "y".repeat(FILE_LIMIT as usize - 20);
        fs::write(logs.join("grkit-2026-12-08.log"), format!("{full}\n")).unwrap();
        let mut log = Log::new();
        log.record(DEC_8, "before open");
        // The line from before the open moves the full file aside.
        log.open(logs.clone(), DEC_8);
        log.record(DEC_8 + 1, &"x".repeat(LINE_CHARS * 2));
        let path = log.export(DEC_8 + 2, "HEADER").unwrap();
        let text = fs::read_to_string(&path).unwrap();
        let lines: Vec<&str> = text.lines().collect();
        assert_eq!(lines.len(), 5);
        assert_eq!(lines[..2], ["HEADER", "kept"]);
        assert_eq!(lines[2], full);
        assert_eq!(lines[3], "2026-12-08T00:00:00Z before open");
        assert_eq!(lines[4].chars().count(), LINE_CHARS);
        assert!(logs.join("grkit-2026-12-08.0.log").exists());
        assert!(!logs.join("grkit-2026-12-01.log").exists());
        assert!(path.starts_with(logs.join(EXPORTS)));
        let _ = fs::remove_dir_all(dir);
    }
}
