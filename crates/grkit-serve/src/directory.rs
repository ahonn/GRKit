//! Folder listings of the card, as the installer lists them
//! (runtime/directory.h).
//!
//! The camera's exFAT driver returns an empty name for a name longer than 12
//! characters, such as the `._` file that macOS writes next to a copied file.
//! The Linux of GR IV answers that entry with an error at each read from the
//! same offset; the driver has already moved past it, so a read from the next
//! offset continues after it. The older Linux of GR III passes the empty name.
//! `std::fs::read_dir` ends at the error, so a card with such a file looked
//! unreadable to the service. A shorter `._` name, such as `._SCAN.SH`, or
//! `.DS_Store`, is listed, but its lookup fails with "No such file" (GR III
//! 2.10, emulator). GRKit writes only 8.3 names, so a listing leaves out each
//! name that starts with a dot.
//!
//! The camera also keeps one listing position for all of Linux: after a
//! listing that stopped early, the next listing of any folder first returns
//! entries of the old one. A listing here therefore always reads to the end,
//! two times, and keeps the entries of the second pass.

use std::ffi::OsString;
use std::fs::Metadata;
use std::io;
use std::path::{Path, PathBuf};

/// The most failed reads that one listing skips.
const SKIPS: u32 = 256;
/// A `linux_dirent64` record: inode (8 bytes), offset (8), record size (2),
/// type (1), then the NUL-terminated name.
const NAME: usize = 19;
const TYPE_DIRECTORY: u8 = 4;
const TYPE_FILE: u8 = 8;
const TYPE_LINK: u8 = 10;

/// One entry of a folder.
#[derive(Clone, Debug)]
pub struct Entry {
    path: PathBuf,
    kind: Kind,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    File,
    Directory,
    Link,
    Other,
}

impl Entry {
    pub fn file_name(&self) -> OsString {
        self.path.file_name().unwrap_or_default().to_owned()
    }

    pub fn path(&self) -> PathBuf {
        self.path.clone()
    }

    pub fn is_file(&self) -> bool {
        self.kind == Kind::File
    }

    pub fn is_dir(&self) -> bool {
        self.kind == Kind::Directory
    }

    /// The metadata of the entry itself, not of what a link names.
    pub fn metadata(&self) -> io::Result<Metadata> {
        std::fs::symlink_metadata(&self.path)
    }
}

/// One listing at a time in the service: a request and the discovery of the
/// mailbox list folders on threads of their own, and with the one listing
/// position of the camera, two listings at once mix their entries.
static LISTING: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// The entries of the folder `folder`, without the ones that the card
/// cannot name or look up: an empty name, and each name that starts with a
/// dot.
pub fn read(folder: &Path) -> io::Result<Vec<Entry>> {
    let listed = {
        let _listing = crate::sync::lock(&LISTING);
        names(folder)?
    };
    let mut entries = Vec::new();
    for (name, kind) in listed {
        if name.is_empty() || name.as_encoded_bytes().starts_with(b".") {
            continue;
        }
        let path = folder.join(&name);
        let kind = match kind {
            Some(kind) => kind,
            None => kind_of(&path)?,
        };
        entries.push(Entry { path, kind });
    }
    Ok(entries)
}

fn kind_of(path: &Path) -> io::Result<Kind> {
    let kind = std::fs::symlink_metadata(path)?.file_type();
    Ok(if kind.is_file() {
        Kind::File
    } else if kind.is_dir() {
        Kind::Directory
    } else if kind.is_symlink() {
        Kind::Link
    } else {
        Kind::Other
    })
}

/// The names of `folder` and their kinds; `None` when the record does not
/// give the kind.
#[cfg(target_os = "linux")]
fn names(folder: &Path) -> io::Result<Vec<(OsString, Option<Kind>)>> {
    use std::os::fd::AsRawFd;
    use std::os::unix::ffi::OsStringExt;

    struct Folder(std::fs::File);
    impl Calls for Folder {
        fn read(&mut self, buffer: &mut [u8]) -> isize {
            // SAFETY: the buffer is valid for its length, and the folder
            // stays open for the call.
            unsafe {
                libc::syscall(
                    libc::SYS_getdents64,
                    self.0.as_raw_fd(),
                    buffer.as_mut_ptr(),
                    buffer.len(),
                ) as isize
            }
        }
        fn seek(&mut self, offset: i64, whence: i32) -> i64 {
            // SAFETY: lseek on the open folder. musl's off_t has 64 bits.
            unsafe { libc::lseek(self.0.as_raw_fd(), offset, whence) }
        }
    }

    let mut folder = Folder(std::fs::File::open(folder)?);
    let mut names = Vec::new();
    list(&mut folder, &mut [0; 4096], |name, kind| {
        names.push((OsString::from_vec(name.to_vec()), kind));
    })?;
    Ok(names)
}

/// Other hosts (tests): their own listing, which has none of the camera's
/// faults.
#[cfg(not(target_os = "linux"))]
#[allow(clippy::disallowed_methods)]
fn names(folder: &Path) -> io::Result<Vec<(OsString, Option<Kind>)>> {
    std::fs::read_dir(folder)?
        .map(|entry| Ok((entry?.file_name(), None)))
        .collect()
}

/// The two calls that a listing makes: `getdents64` and `lseek`.
trait Calls {
    /// A byte count, 0 at the end, or a negative error.
    fn read(&mut self, buffer: &mut [u8]) -> isize;
    /// The new offset or a negative error. whence 0 sets the offset, and
    /// whence 1 adds to the current offset.
    fn seek(&mut self, offset: i64, whence: i32) -> i64;
}

/// Calls `visit` with the name and the kind of each record, in the second
/// of two passes to the end of the folder.
#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
fn list(
    calls: &mut impl Calls,
    buffer: &mut [u8],
    mut visit: impl FnMut(&[u8], Option<Kind>),
) -> io::Result<()> {
    let unreadable = || io::Error::other("The card cannot list the folder");
    let bad_record = || io::Error::new(io::ErrorKind::InvalidData, "Bad folder record");
    let mut skips = 0;
    for pass in 0..2 {
        if calls.seek(0, 0) < 0 {
            return Err(unreadable());
        }
        loop {
            let got = calls.read(buffer);
            if got == 0 {
                break;
            }
            if got < 0 {
                let position = calls.seek(0, 1);
                skips += 1;
                if position < 0 || skips > SKIPS || calls.seek(position + 1, 0) < 0 {
                    return Err(unreadable());
                }
                continue;
            }
            let records = &buffer[..got as usize];
            let mut offset = 0;
            while offset < records.len() {
                let entry = &records[offset..];
                if entry.len() < NAME + 1 {
                    return Err(bad_record());
                }
                let size = usize::from(u16::from_le_bytes([entry[16], entry[17]]));
                if size < NAME + 1 || size > entry.len() {
                    return Err(bad_record());
                }
                let name = &entry[NAME..size];
                let Some(end) = name.iter().position(|&byte| byte == 0) else {
                    return Err(bad_record());
                };
                if pass == 1 {
                    let kind = match entry[18] {
                        TYPE_FILE => Some(Kind::File),
                        TYPE_DIRECTORY => Some(Kind::Directory),
                        TYPE_LINK => Some(Kind::Link),
                        _ => None,
                    };
                    visit(&name[..end], kind);
                }
                offset += size;
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A folder whose listing fails while the position is at `fails`, as
    /// the camera's exFAT driver does at a `._` file; each read returns one
    /// record.
    struct Folder {
        records: Vec<Vec<u8>>,
        fails: Option<i64>,
        position: i64,
    }

    impl Calls for Folder {
        fn read(&mut self, buffer: &mut [u8]) -> isize {
            if Some(self.position) == self.fails {
                return -5;
            }
            let Some(record) = self.records.get(self.position as usize) else {
                return 0;
            };
            buffer[..record.len()].copy_from_slice(record);
            self.position += 1;
            record.len() as isize
        }
        fn seek(&mut self, offset: i64, whence: i32) -> i64 {
            self.position = if whence == 0 {
                offset
            } else {
                self.position + offset
            };
            self.position
        }
    }

    fn record(name: &str, kind: u8) -> Vec<u8> {
        let size = (NAME + name.len() + 1).next_multiple_of(8);
        let mut record = vec![0; size];
        record[16..18].copy_from_slice(&(size as u16).to_le_bytes());
        record[18] = kind;
        record[NAME..NAME + name.len()].copy_from_slice(name.as_bytes());
        record
    }

    fn names(folder: &mut Folder) -> io::Result<Vec<String>> {
        let mut names = Vec::new();
        list(folder, &mut [0; 256], |name, _| {
            names.push(String::from_utf8(name.to_vec()).unwrap());
        })?;
        Ok(names)
    }

    #[test]
    fn a_listing_skips_the_entry_that_the_card_cannot_name() {
        let mut folder = Folder {
            records: ["CORE1.BIN", "", "PACKAGE.TXT"]
                .map(|name| record(name, TYPE_FILE))
                .to_vec(),
            fails: Some(1),
            position: 0,
        };
        assert_eq!(names(&mut folder).unwrap(), ["CORE1.BIN", "PACKAGE.TXT"]);
    }

    #[test]
    fn a_listing_leaves_out_the_files_that_macos_adds() {
        let folder = tempfile::tempdir().unwrap();
        for name in ["SCAN.SH", "._SCAN.SH", "._PACKAGE.TXT", ".DS_Store"] {
            std::fs::write(folder.path().join(name), b"").unwrap();
        }
        let entries = read(folder.path()).unwrap();
        let names: Vec<_> = entries.iter().map(Entry::file_name).collect();
        assert_eq!(names, ["SCAN.SH"]);
    }

    #[test]
    fn a_folder_that_fails_at_every_offset_is_unreadable() {
        struct Broken(i64);
        impl Calls for Broken {
            fn read(&mut self, _: &mut [u8]) -> isize {
                -5
            }
            fn seek(&mut self, offset: i64, whence: i32) -> i64 {
                self.0 = if whence == 0 { offset } else { self.0 + offset };
                self.0
            }
        }
        assert!(list(&mut Broken(0), &mut [0; 64], |_, _| {}).is_err());
    }
}
