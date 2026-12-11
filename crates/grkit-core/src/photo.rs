//! What a photo file of the camera, a JPEG or a DNG, records that GRKit
//! reads back: the ImageTone code of its look, its orientation, and the place
//! of its preview.
//!
//! The code is in the camera's maker note, a TIFF directory after the header
//! `RICOH\0II`. A JPEG has the maker note in its Exif segment; a DNG has it
//! as its DNGPrivateData (IFD0 tag 0xc634). For a GRKit Look the code is
//! `0x8000 | recipes::effect_code(id)`, as the installer gives it to the
//! record of the Look (runtime/installer.c); a native look has its own code.
//!
//! The preview is a JPEG picture in the file: 720x480 in the camera's APP7
//! segment of a JPEG, and a reduced picture of a DNG's SubIFDs. It is stored
//! as the sensor sees it: the orientation of the photo (IFD0 tag 0x0112)
//! turns it upright.
//!
//! Both read only the parts of the file that they need, from `read(offset,
//! length)`, which can give fewer bytes at the end of the file: on the
//! camera each read of the card is a request to its other system.

use std::io;

/// The bytes that the first read takes: a JPEG has its maker note in them.
pub const HEAD: usize = 4096;
/// The fewest bytes that a later read takes: a DNG's maker note, with its
/// header and about 90 entries, in one read.
const READ_MIN: usize = 2048;
/// The largest preview that `preview` gives.
pub const PREVIEW_MAX: u32 = 512 * 1024;
/// The ImageTone tag of the maker note.
const IMAGE_TONE: u16 = 0x004f;
const MAKER_NOTE: &[u8] = b"RICOH\0";
/// The most entries that one directory can have here.
const ENTRIES_MAX: usize = 512;
/// The most JPEG segments before the picture.
const SEGMENTS_MAX: usize = 32;

/// A read of `length` bytes at `offset`.
pub type Read<'a> = dyn FnMut(u64, usize) -> io::Result<Vec<u8>> + 'a;

/// What `info` reads from a photo.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Info {
    /// The ImageTone code, or `None` when the file has none.
    pub tone: Option<u16>,
    /// The EXIF orientation of the picture and of its preview, 1 to 8;
    /// `None` for 1, upright, and without one.
    pub orientation: Option<u16>,
}

/// The ImageTone code and the orientation of the photo.
pub fn info(read: &mut Read<'_>) -> io::Result<Info> {
    let mut file = File::open(read)?;
    let tiff = match file.kind {
        Kind::Jpeg => match file.exif()? {
            Some(tiff) => tiff,
            None => return Ok(Info::default()),
        },
        Kind::Tiff => Tiff::at(&mut file, 0)?,
    };
    let ifd0 = tiff.ifd0(&mut file)?;
    let entries = tiff.entries(&mut file, ifd0)?;
    let entry = |tag| {
        entries
            .iter()
            .find_map(|(t, entry)| (*t == tag).then_some(entry))
    };
    let orientation = entry(0x0112)
        .and_then(|entry| entry.number(&tiff))
        .filter(|o| (2..=8).contains(o))
        .map(|o| o as u16);
    let maker_note = match file.kind {
        Kind::Jpeg => match entry(0x8769) {
            Some(exif) => {
                let exif = exif.offset(&tiff);
                tiff.entry(&mut file, exif, 0x927c)?
                    .map(|note| tiff.base + note.offset(&tiff))
            }
            None => None,
        },
        Kind::Tiff => entry(0xc634).map(|private| private.offset(&tiff)),
    };
    let tone = match maker_note {
        Some(at) => maker_note_tone(&mut file, at)?,
        None => None,
    };
    Ok(Info { tone, orientation })
}

/// The preview of the photo, as the offset and the length of its JPEG
/// bytes, or `None` when the file has none of at most `PREVIEW_MAX` bytes.
pub fn preview(read: &mut Read<'_>) -> io::Result<Option<(u64, u32)>> {
    let mut file = File::open(read)?;
    let found = match file.kind {
        Kind::Jpeg => jpeg_preview(&mut file)?,
        Kind::Tiff => dng_preview(&mut file)?,
    };
    Ok(found.filter(|&(_, length)| length > 0 && length <= PREVIEW_MAX))
}

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Jpeg,
    Tiff,
}

/// The file, with its first `HEAD` bytes and the bytes of the last later
/// read kept.
struct File<'r, 'a> {
    read: &'r mut Read<'a>,
    head: Vec<u8>,
    last: (u64, Vec<u8>),
    kind: Kind,
}

impl<'r, 'a> File<'r, 'a> {
    fn open(read: &'r mut Read<'a>) -> io::Result<Self> {
        let head = read(0, HEAD)?;
        let kind = match head.get(..4) {
            Some([0xff, 0xd8, 0xff, _]) => Kind::Jpeg,
            Some(b"II*\0" | b"MM\0*") => Kind::Tiff,
            _ => return Err(invalid("not a JPEG or TIFF file")),
        };
        Ok(Self {
            read,
            head,
            last: (0, Vec::new()),
            kind,
        })
    }

    /// `length` bytes at `offset`; an error at the end of the file.
    fn bytes(&mut self, offset: u64, length: usize) -> io::Result<Vec<u8>> {
        let end = offset
            .checked_add(length as u64)
            .ok_or_else(|| invalid("offset"))?;
        for (start, kept) in [(0, &self.head), (self.last.0, &self.last.1)] {
            if offset >= start && end <= start + kept.len() as u64 {
                return Ok(kept[(offset - start) as usize..(end - start) as usize].to_vec());
            }
        }
        let bytes = (self.read)(offset, length.max(READ_MIN))?;
        if bytes.len() < length {
            return Err(io::Error::from(io::ErrorKind::UnexpectedEof));
        }
        let wanted = bytes[..length].to_vec();
        self.last = (offset, bytes);
        Ok(wanted)
    }

    /// The TIFF structure of the JPEG's Exif segment.
    fn exif(&mut self) -> io::Result<Option<Tiff>> {
        Ok(
            match self.segment(|marker, data| marker == 0xe1 && data.starts_with(b"Exif\0\0"))? {
                Some((data, _)) => Some(Tiff::at(self, data + 6)?),
                None => None,
            },
        )
    }

    /// The offset and length of the data of the first JPEG segment before
    /// the picture that `wanted` takes from its marker and first 8 bytes.
    fn segment(&mut self, wanted: impl Fn(u8, &[u8]) -> bool) -> io::Result<Option<(u64, u64)>> {
        let mut at = 2u64;
        for _ in 0..SEGMENTS_MAX {
            let header = self.bytes(at, 12)?;
            if header[0] != 0xff || header[1] == 0xda || header[1] == 0xd9 {
                return Ok(None);
            }
            let length = u64::from(u16::from_be_bytes([header[2], header[3]]));
            if length < 2 {
                return Err(invalid("segment length"));
            }
            if wanted(header[1], &header[4..]) {
                return Ok(Some((at + 4, length - 2)));
            }
            at += 2 + length;
        }
        Ok(None)
    }
}

/// A TIFF structure: its offsets count from `base`.
struct Tiff {
    base: u64,
    little: bool,
}

/// One entry of a directory.
struct Entry {
    kind: u16,
    count: u32,
    value: [u8; 4],
}

impl Entry {
    /// The value of a one-number entry, or the offset that its value is at.
    fn number(&self, tiff: &Tiff) -> Option<u32> {
        match (self.kind, self.count) {
            (3, 1) => Some(u32::from(tiff.u16(&self.value[..2]))),
            (4 | 13, 1) => Some(tiff.u32(&self.value)),
            _ => None,
        }
    }

    /// The offset that the value is at.
    fn offset(&self, tiff: &Tiff) -> u64 {
        u64::from(tiff.u32(&self.value))
    }
}

impl Tiff {
    fn at(file: &mut File, base: u64) -> io::Result<Self> {
        let little = match &file.bytes(base, 4)?[..] {
            b"II*\0" => true,
            b"MM\0*" => false,
            _ => return Err(invalid("TIFF header")),
        };
        Ok(Self { base, little })
    }

    fn u16(&self, bytes: &[u8]) -> u16 {
        let bytes = [bytes[0], bytes[1]];
        if self.little {
            u16::from_le_bytes(bytes)
        } else {
            u16::from_be_bytes(bytes)
        }
    }

    fn u32(&self, bytes: &[u8]) -> u32 {
        let bytes = [bytes[0], bytes[1], bytes[2], bytes[3]];
        if self.little {
            u32::from_le_bytes(bytes)
        } else {
            u32::from_be_bytes(bytes)
        }
    }

    fn ifd0(&self, file: &mut File) -> io::Result<u64> {
        Ok(u64::from(self.u32(&file.bytes(self.base + 4, 4)?)))
    }

    /// The entries of the directory at `offset`.
    fn entries(&self, file: &mut File, offset: u64) -> io::Result<Vec<(u16, Entry)>> {
        let at = self.base + offset;
        let count = usize::from(self.u16(&file.bytes(at, 2)?));
        if count > ENTRIES_MAX {
            return Err(invalid("directory size"));
        }
        let bytes = file.bytes(at + 2, count * 12)?;
        Ok(bytes
            .as_chunks::<12>()
            .0
            .iter()
            .map(|e| {
                let entry = Entry {
                    kind: self.u16(&e[2..4]),
                    count: self.u32(&e[4..8]),
                    value: [e[8], e[9], e[10], e[11]],
                };
                (self.u16(&e[..2]), entry)
            })
            .collect())
    }

    fn entry(&self, file: &mut File, offset: u64, tag: u16) -> io::Result<Option<Entry>> {
        Ok(self
            .entries(file, offset)?
            .into_iter()
            .find_map(|(t, entry)| (t == tag).then_some(entry)))
    }

    /// The entry `tag` of IFD0.
    fn ifd0_entry(&self, file: &mut File, tag: u16) -> io::Result<Option<Entry>> {
        let ifd0 = self.ifd0(file)?;
        self.entry(file, ifd0, tag)
    }
}

/// The ImageTone code of the maker note at `at`: `RICOH\0`, the byte order,
/// then a directory whose offsets count from `at`.
fn maker_note_tone(file: &mut File, at: u64) -> io::Result<Option<u16>> {
    let header = file.bytes(at, 8)?;
    if &header[..6] != MAKER_NOTE {
        return Ok(None);
    }
    let note = Tiff {
        base: at,
        little: match &header[6..8] {
            b"II" => true,
            b"MM" => false,
            _ => return Ok(None),
        },
    };
    Ok(note
        .entry(file, 8, IMAGE_TONE)?
        .filter(|entry| entry.kind == 3)
        .and_then(|entry| entry.number(&note))
        .map(|code| code as u16))
}

/// The preview of a JPEG: the APP7 segment of the camera has a directory
/// with its length (tag 3) and its offset from the segment data (tag 4).
fn jpeg_preview(file: &mut File) -> io::Result<Option<(u64, u32)>> {
    let Some((data, length)) =
        file.segment(|marker, data| marker == 0xe7 && data.starts_with(MAKER_NOTE))?
    else {
        return Ok(None);
    };
    let note = Tiff {
        base: data,
        little: file.bytes(data + 6, 2)? == b"II",
    };
    let entries = note.entries(file, 8)?;
    let number = |tag| {
        entries
            .iter()
            .find_map(|(t, entry)| (*t == tag).then(|| entry.number(&note)).flatten())
    };
    let (Some(size), Some(start)) = (number(3), number(4)) else {
        return Ok(None);
    };
    if u64::from(start) + u64::from(size) > length {
        return Ok(None);
    }
    Ok(Some((data + u64::from(start), size)))
}

/// The preview of a DNG: the largest JPEG reduced picture (NewSubfileType
/// 1, Compression 7, one strip) of its SubIFDs within `PREVIEW_MAX`.
fn dng_preview(file: &mut File) -> io::Result<Option<(u64, u32)>> {
    let tiff = Tiff::at(file, 0)?;
    let Some(subs) = tiff.ifd0_entry(file, 0x014a)? else {
        return Ok(None);
    };
    let offsets: Vec<u64> = match subs.count {
        0 => Vec::new(),
        1 => vec![subs.offset(&tiff)],
        n if n as usize <= 16 => file
            .bytes(subs.offset(&tiff), n as usize * 4)?
            .as_chunks::<4>()
            .0
            .iter()
            .map(|b| u64::from(tiff.u32(b)))
            .collect(),
        _ => return Err(invalid("SubIFD count")),
    };
    let mut best: Option<(u64, u32)> = None;
    for offset in offsets {
        let entries = tiff.entries(file, offset)?;
        let number = |tag| {
            entries
                .iter()
                .find_map(|(t, entry)| (*t == tag).then(|| entry.number(&tiff)).flatten())
        };
        if number(0x00fe) != Some(1) || number(0x0103) != Some(7) {
            continue;
        }
        if let (Some(start), Some(size)) = (number(0x0111), number(0x0117)) {
            if size <= PREVIEW_MAX && best.is_none_or(|(_, kept)| size > kept) {
                best = Some((u64::from(start), size));
            }
        }
    }
    Ok(best)
}

fn invalid(what: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, what.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A little-endian directory at `at` with `(tag, kind, count, value)`.
    fn directory(out: &mut Vec<u8>, at: usize, entries: &[(u16, u16, u32, u32)]) {
        out.resize(out.len().max(at + 2 + entries.len() * 12 + 4), 0);
        out[at..at + 2].copy_from_slice(&(entries.len() as u16).to_le_bytes());
        for (i, (tag, kind, count, value)) in entries.iter().enumerate() {
            let e = at + 2 + i * 12;
            out[e..e + 2].copy_from_slice(&tag.to_le_bytes());
            out[e + 2..e + 4].copy_from_slice(&kind.to_le_bytes());
            out[e + 4..e + 8].copy_from_slice(&count.to_le_bytes());
            out[e + 8..e + 12].copy_from_slice(&value.to_le_bytes());
        }
    }

    fn put(out: &mut Vec<u8>, at: usize, bytes: &[u8]) {
        out.resize(out.len().max(at + bytes.len()), 0);
        out[at..at + bytes.len()].copy_from_slice(bytes);
    }

    /// A maker note at `at` with the ImageTone `code`.
    fn maker_note(out: &mut Vec<u8>, at: usize, code: u16) {
        put(out, at, b"RICOH\0II");
        directory(
            out,
            at + 8,
            &[(0x0001, 3, 1, 0), (IMAGE_TONE, 3, 1, u32::from(code))],
        );
    }

    /// Reads `bytes` as a file, counting the reads past the head.
    fn reader<'a>(
        bytes: &'a [u8],
        reads: &'a mut usize,
    ) -> impl FnMut(u64, usize) -> io::Result<Vec<u8>> + 'a {
        move |offset, length| {
            *reads += 1;
            let start = (offset as usize).min(bytes.len());
            Ok(bytes[start..(start + length).min(bytes.len())].to_vec())
        }
    }

    /// The layout of the camera's JPEG: Exif with the maker note, XMP, then
    /// APP7 with the preview past the head.
    fn jpeg(code: u16) -> Vec<u8> {
        let mut out = vec![0xff, 0xd8];
        let mut exif = b"Exif\0\0II*\0\x08\0\0\0".to_vec();
        directory(&mut exif, 6 + 8, &[(0x0112, 3, 1, 6), (0x8769, 4, 1, 64)]);
        directory(&mut exif, 6 + 64, &[(0x927c, 7, 100, 200)]);
        maker_note(&mut exif, 6 + 200, code);
        exif.resize(3000, 0);
        for (marker, data) in [(0xe1, exif), (0xe1, vec![0; 2000])] {
            out.extend_from_slice(&[0xff, marker]);
            out.extend_from_slice(&(data.len() as u16 + 2).to_be_bytes());
            out.extend_from_slice(&data);
        }
        let mut app7 = b"RICOH\0II".to_vec();
        directory(&mut app7, 8, &[(3, 4, 1, 900), (4, 4, 1, 62)]);
        app7.resize(62, 0);
        app7.extend_from_slice(&[0xff, 0xd8]);
        app7.resize(962, 0);
        out.extend_from_slice(&[0xff, 0xe7]);
        out.extend_from_slice(&(app7.len() as u16 + 2).to_be_bytes());
        out.extend_from_slice(&app7);
        out.extend_from_slice(&[0xff, 0xda, 0, 2]);
        out
    }

    /// The layout of the camera's DNG: the maker note as DNGPrivateData past
    /// the head, and two JPEG reduced pictures.
    fn dng(code: u16) -> Vec<u8> {
        let mut out = b"II*\0\x08\0\0\0".to_vec();
        directory(&mut out, 8, &[(0x014a, 4, 2, 100), (0xc634, 1, 300, 15000)]);
        put(&mut out, 100, &[0, 2, 0, 0, 0, 3, 0, 0]);
        let reduced = |size: u32, start: u32| {
            [
                (0x00fe, 4, 1, 1),
                (0x0103, 3, 1, 7),
                (0x0111, 4, 1, start),
                (0x0117, 4, 1, size),
            ]
        };
        directory(&mut out, 0x200, &reduced(54_000, 20_000));
        directory(&mut out, 0x300, &reduced(2_000_000, 80_000));
        maker_note(&mut out, 15000, code);
        out.resize(80_000, 0);
        out
    }

    #[test]
    fn the_code_orientation_and_preview_of_a_jpeg_and_a_dng() {
        let file = jpeg(0xcd36);
        let mut reads = 0;
        assert_eq!(
            info(&mut reader(&file, &mut reads)).unwrap(),
            Info {
                tone: Some(0xcd36),
                orientation: Some(6)
            }
        );
        // The maker note of a JPEG is in its head: one read.
        assert_eq!(reads, 1);
        let (start, size) = preview(&mut reader(&file, &mut reads)).unwrap().unwrap();
        assert_eq!(
            (&file[start as usize..start as usize + 2], size),
            (&[0xff, 0xd8][..], 900)
        );

        let file = dng(0xf741);
        let mut reads = 0;
        assert_eq!(
            info(&mut reader(&file, &mut reads)).unwrap(),
            Info {
                tone: Some(0xf741),
                orientation: None
            }
        );
        // Its maker note is past the head: one more read.
        assert_eq!(reads, 2);
        // The largest preview within the limit.
        assert_eq!(
            preview(&mut reader(&file, &mut 0)).unwrap(),
            Some((20_000, 54_000))
        );
    }

    #[test]
    fn a_file_without_a_maker_note_has_no_code() {
        let mut file = jpeg(1);
        file[2 + 4 + 6 + 200] = b'X';
        assert_eq!(info(&mut reader(&file, &mut 0)).unwrap().tone, None);
        assert!(info(&mut reader(b"GIF89a", &mut 0)).is_err());
    }
}
