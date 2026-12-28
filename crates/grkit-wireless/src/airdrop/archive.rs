//! The photos as AirDrop takes them: one cpio archive, in raw stored DVZip
//! chunks (DVZ-1). A photo does not get smaller, so storing each piece directly
//! avoids zlib and Adler-32 overhead while keeping the total length known up
//! front without a copy of the archive.

use crate::card::{Card, Photo};
use anyhow::{ensure, Context, Result};
use owly_airdrop::proto::archive::{
    compress::DVZIP_PIECE,
    cpio::{odc_header, odc_trailer, Entry, MODE_DIR, MODE_FILE},
    extract::collision_name,
};
use std::{fs, io::Read, time::UNIX_EPOCH};

/// DVZ-1: top bit marks an uncompressed stored chunk (no zlib or Adler-32).
const STORED: u32 = 0x8000_0000;
const CHUNK_HEADER: usize = 4;

/// A photo and its name in the archive.
pub struct Item<'a> {
    pub photo: &'a Photo,
    pub name: String,
}
/// Two folders of the card can have a photo with the same name.
pub fn items(photos: &[Photo]) -> Vec<Item<'_>> {
    let mut items: Vec<Item> = Vec::new();
    for photo in photos {
        let mut name = photo.name.clone();
        let mut number = 1;
        while items.iter().any(|item| item.name == name) {
            number += 1;
            name = collision_name(&photo.name, number);
        }
        items.push(Item { photo, name });
    }
    items
}

fn header(name: &str, mode: u32, size: u64, number: usize, time: u64) -> Vec<u8> {
    odc_header(&Entry {
        name: name.into(),
        mode,
        size,
        nlink: 1 + u32::from(mode & MODE_DIR != 0),
        ino: number as u32 + 1,
        uid: 501,
        gid: 20,
        mtime: time,
    })
}
fn root() -> Vec<u8> {
    header(".", MODE_DIR | 0o755, 0, 0, 0)
}
fn file(item: &Item, number: usize, time: u64) -> Vec<u8> {
    let name = format!("./{}", item.name);
    header(&name, MODE_FILE | 0o644, item.photo.size, number + 1, time)
}
/// The number of bytes that `write` gives.
pub fn length(items: &[Item]) -> u64 {
    let mut plain = (root().len() + odc_trailer().len()) as u64;
    for (number, item) in items.iter().enumerate() {
        plain += file(item, number, 0).len() as u64 + item.photo.size;
    }
    plain + plain.div_ceil(DVZIP_PIECE as u64) * CHUNK_HEADER as u64
}

/// Give the archive to `out`, piece by piece, with the number of photos that
/// are complete before the piece.
pub fn write(
    card: &Card,
    items: &[Item],
    out: &mut dyn FnMut(&[u8], u32) -> Result<()>,
) -> Result<()> {
    let mut buf = Vec::with_capacity(CHUNK_HEADER + DVZIP_PIECE);
    buf.resize(CHUNK_HEADER, 0);
    let flush = |buf: &mut Vec<u8>,
                 done: u32,
                 out: &mut dyn FnMut(&[u8], u32) -> Result<()>|
     -> Result<()> {
        let len = buf.len() - CHUNK_HEADER;
        buf[..CHUNK_HEADER].copy_from_slice(&(len as u32 | STORED).to_be_bytes());
        out(buf, done)?;
        buf.truncate(CHUNK_HEADER);
        Ok(())
    };
    let mut fill = |from: &mut dyn Read, done: u32| -> Result<u64> {
        let mut total = 0;
        loop {
            let room = (CHUNK_HEADER + DVZIP_PIECE - buf.len()) as u64;
            let count = Read::take(&mut *from, room)
                .read_to_end(&mut buf)
                .context("read the card")?;
            total += count as u64;
            if buf.len() < CHUNK_HEADER + DVZIP_PIECE {
                return Ok(total);
            }
            flush(&mut buf, done, out)?;
        }
    };
    fill(&mut root().as_slice(), 0)?;
    for (number, item) in items.iter().enumerate() {
        let photo = fs::File::open(card.path(item.photo)).context("read the card")?;
        let data = photo.metadata().context("read the card")?;
        let time = data.modified().ok();
        let time = time.and_then(|time| time.duration_since(UNIX_EPOCH).ok());
        let time = time.map_or(0, |time| time.as_secs());
        fill(&mut file(item, number, time).as_slice(), number as u32)?;
        let size = item.photo.size;
        let same = data.len() == size && fill(&mut photo.take(size), number as u32)? == size;
        ensure!(same, "a photo changed");
    }
    fill(&mut odc_trailer().as_slice(), items.len() as u32)?;
    if buf.len() > CHUNK_HEADER {
        flush(&mut buf, items.len() as u32, out)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use owly_airdrop::proto::archive::compress::{Compressor, Decoder};

    #[test]
    fn the_archive_has_each_photo_and_the_length_that_was_told() {
        let folder = tempfile::tempdir().unwrap();
        let card = Card {
            root: folder.path().into(),
        };
        let mut photos = Vec::new();
        for (at, size) in [(100, 3 * DVZIP_PIECE + 7), (101, 5)] {
            let photo = Photo {
                folder: format!("{at}RICOH"),
                name: "R0000001.JPG".into(),
                size: size as u64,
            };
            fs::create_dir_all(card.path(&photo).parent().unwrap()).unwrap();
            let bytes: Vec<u8> = (0..size).map(|i| (i * i / 7 + at) as u8).collect();
            fs::write(card.path(&photo), bytes).unwrap();
            photos.push(photo);
        }
        let items = items(&photos);
        assert_eq!(items[1].name, "R0000001 (2).JPG");
        let (mut archive, mut steps) = (Vec::new(), Vec::new());
        write(&card, &items, &mut |piece, done| {
            archive.extend_from_slice(piece);
            steps.push(done);
            Ok(())
        })
        .unwrap();
        assert_eq!(archive.len() as u64, length(&items));
        assert_eq!(steps, [0, 0, 0, 2]);
        let mut plain = Vec::new();
        let mut decoder = Decoder::new(Compressor::DvZip, 1 << 20);
        let (mut input, mut block) = (archive.as_slice(), [0; 4096]);
        loop {
            let step = decoder.decode(input, &mut block).unwrap();
            if step.consumed == 0 && step.produced == 0 {
                break;
            }
            plain.extend_from_slice(&block[..step.produced]);
            input = &input[step.consumed..];
        }
        assert!(decoder.at_boundary() && plain.starts_with(&root()));
        for photo in &photos {
            let bytes = fs::read(card.path(photo)).unwrap();
            assert!(plain.windows(bytes.len()).any(|part| part == bytes));
        }
        // A photo that the camera still writes ends the send.
        fs::write(card.path(&photos[1]), "abcdef").unwrap();
        assert!(write(&card, &items, &mut |_, _| Ok(())).is_err());
    }
}
