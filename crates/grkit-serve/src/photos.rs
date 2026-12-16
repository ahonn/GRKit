//! The photos of the card (`/v1/photos`): the files of `DCIM`, newest first,
//! with the ImageTone code and the orientation of each
//! (`grkit_core::photo`), and their previews.
//!
//! A folder of `DCIM` is a DCF folder, `100RICOH`; a photo is a JPEG or a
//! DNG in it, `R0000001.JPG`, and a photo taken as both is one photo, read
//! from its JPEG. A higher folder or file number is newer.
//!
//! Each read of the card is a request to the camera's other system, and an
//! answer holds the card while it reads: other requests wait for it. So an
//! answer reads at most `READS` photos that the service has not read, and
//! keeps what it read of each photo. It keeps the listing of each folder
//! too. The camera adds photos only to the newest folder, with higher
//! numbers, so only the first answer of a list (without `before`) lists the
//! newest folder again; a later answer reads older photos only.

use std::{
    collections::{BTreeMap, HashMap},
    fs::File,
    io,
    os::unix::fs::FileExt,
    path::Path,
    sync::Mutex,
};

use grkit_core::photo::Info;
use grkit_protocol::photos::{Photo, PhotosResponse, LIMIT_MAX};

use crate::directory;

/// The most photos that one answer reads: few enough that the other
/// requests of the phone do not wait too long for the card.
pub const READS: usize = 50;

/// One photo of a folder: the stem of its name, and the file to read.
#[derive(Clone)]
struct Shot {
    stem: String,
    file: String,
}

/// What a photo list takes from its query.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Query {
    /// Only the photos with this ImageTone code.
    pub tone: Option<u16>,
    pub limit: usize,
    /// The photos after this `folder/stem`.
    pub before: Option<(String, String)>,
}

#[derive(Default)]
pub struct Photos {
    /// What each photo read has, by its path.
    infos: Mutex<HashMap<String, Info>>,
    /// The listing of each folder.
    folders: Mutex<HashMap<String, Listing>>,
}

/// The photos of a folder, oldest first.
struct Listing {
    shots: Vec<Shot>,
    /// Whether a newer folder existed when it was listed: the camera then
    /// adds no more photos to it.
    complete: bool,
}

impl Photos {
    /// The photos of the card that `query` asks for, newest first.
    pub fn list(&self, root: &Path, query: &Query) -> io::Result<PhotosResponse> {
        let dcim = root.join("DCIM");
        let mut folders: Vec<String> = match directory::read(&dcim) {
            Ok(entries) => entries
                .iter()
                .filter(|entry| entry.is_dir())
                .filter_map(|entry| entry.file_name().into_string().ok())
                .filter(|name| folder_name(name))
                .collect(),
            Err(error) if error.kind() == io::ErrorKind::NotFound => Vec::new(),
            Err(error) => return Err(error),
        };
        folders.sort_unstable_by(|a, b| b.cmp(a));
        let mut answer = PhotosResponse::default();
        let mut reads = 0;
        let mut last: Option<String> = None;
        for (index, folder) in folders.iter().enumerate() {
            if let Some((before, _)) = &query.before {
                if folder > before {
                    continue;
                }
            }
            let newest = index == 0;
            let shots = self.shots(&dcim, folder, newest, newest && query.before.is_none())?;
            for shot in shots.iter().rev() {
                if let Some((before, stem)) = &query.before {
                    if folder == before && shot.stem >= *stem {
                        continue;
                    }
                }
                let path = format!("{folder}/{}", shot.file);
                let known = self.infos.lock().unwrap().get(&path).copied();
                let info = match known {
                    Some(info) => info,
                    None if reads == READS => {
                        answer.next = last;
                        return Ok(answer);
                    }
                    None => {
                        reads += 1;
                        // A file that cannot be read has no code.
                        let info =
                            read_info(&dcim.join(folder).join(&shot.file)).unwrap_or_default();
                        self.infos.lock().unwrap().insert(path.clone(), info);
                        info
                    }
                };
                last = Some(format!("{folder}/{}", shot.stem));
                if query.tone.is_none() || query.tone == info.tone {
                    answer.photos.push(Photo {
                        path,
                        tone: info.tone,
                        orientation: info.orientation,
                    });
                    if answer.photos.len() == query.limit {
                        answer.next = last;
                        return Ok(answer);
                    }
                }
            }
        }
        Ok(answer)
    }

    /// The photos of a folder, oldest first. `again` lists the folder again.
    /// A listing made while the folder was the newest misses the photos taken
    /// after it, which are newer than each photo in it: it serves the newest
    /// folder, and an older one is listed once more.
    fn shots(&self, dcim: &Path, folder: &str, newest: bool, again: bool) -> io::Result<Vec<Shot>> {
        if !again {
            if let Some(listing) = self.folders.lock().unwrap().get(folder) {
                if listing.complete || newest {
                    return Ok(listing.shots.clone());
                }
            }
        }
        let mut stems = BTreeMap::new();
        for entry in directory::read(&dcim.join(folder))? {
            let Ok(name) = entry.file_name().into_string() else {
                continue;
            };
            let Some((stem, extension)) = photo_name(&name) else {
                continue;
            };
            // The JPEG of a photo taken as both.
            let kept = stems.entry(stem.to_owned()).or_insert_with(|| name.clone());
            if extension == "JPG" {
                *kept = name;
            }
        }
        let shots: Vec<Shot> = stems
            .into_iter()
            .map(|(stem, file)| Shot { stem, file })
            .collect();
        self.folders.lock().unwrap().insert(
            folder.to_owned(),
            Listing {
                shots: shots.clone(),
                complete: !newest,
            },
        );
        Ok(shots)
    }

    /// The preview of the photo `folder/file`, or `None` when it has none.
    pub fn preview(&self, root: &Path, folder: &str, file: &str) -> io::Result<Option<Vec<u8>>> {
        let file = File::open(root.join("DCIM").join(folder).join(file))?;
        let Some((start, length)) = grkit_core::photo::preview(&mut reader(&file))? else {
            return Ok(None);
        };
        let mut bytes = vec![0; length as usize];
        file.read_exact_at(&mut bytes, start)?;
        Ok(Some(bytes))
    }
}

fn read_info(path: &Path) -> io::Result<Info> {
    let file = File::open(path)?;
    let info = grkit_core::photo::info(&mut reader(&file));
    info
}

fn reader(file: &File) -> impl FnMut(u64, usize) -> io::Result<Vec<u8>> + '_ {
    move |offset, length| {
        let mut bytes = vec![0; length];
        let mut read = 0;
        while read < length {
            match file.read_at(&mut bytes[read..], offset + read as u64)? {
                0 => break,
                n => read += n,
            }
        }
        bytes.truncate(read);
        Ok(bytes)
    }
}

/// A DCF folder name: a number from 100 to 999, then five capitals,
/// digits, or underscores.
pub fn folder_name(name: &str) -> bool {
    let bytes = name.as_bytes();
    bytes.len() == 8
        && (b'1'..=b'9').contains(&bytes[0])
        && bytes[1..3].iter().all(u8::is_ascii_digit)
        && bytes[3..]
            .iter()
            .all(|&b| b.is_ascii_uppercase() || b.is_ascii_digit() || b == b'_')
}

/// The stem and extension of a photo's file name: four capitals, digits, or
/// underscores, four digits, then `.JPG` or `.DNG`.
pub fn photo_name(name: &str) -> Option<(&str, &str)> {
    let (stem, extension) = name.split_once('.')?;
    let bytes = stem.as_bytes();
    (bytes.len() == 8
        && bytes[..4]
            .iter()
            .all(|&b| b.is_ascii_uppercase() || b.is_ascii_digit() || b == b'_')
        && bytes[4..].iter().all(u8::is_ascii_digit)
        && matches!(extension, "JPG" | "DNG"))
    .then_some((stem, extension))
}

/// The query of a photo list: `look`, `limit`, and `before`, each at most
/// once. `look` names a Look by its ID.
pub fn query(text: Option<&str>) -> Option<Query> {
    let mut query = Query {
        limit: LIMIT_MAX,
        ..Query::default()
    };
    let (mut look, mut limit, mut before) = (false, false, false);
    for pair in text
        .unwrap_or("")
        .split('&')
        .filter(|pair| !pair.is_empty())
    {
        let (key, value) = pair.split_once('=')?;
        match key {
            "look" if !look && grkit_core::effects::valid_id(value) => {
                look = true;
                query.tone = Some(crate::looks::base_code(value));
            }
            "limit" if !limit => {
                limit = true;
                query.limit = value.parse().ok().filter(|n| (1..=LIMIT_MAX).contains(n))?;
            }
            "before" if !before => {
                before = true;
                let (folder, stem) = value.split_once('/')?;
                if !folder_name(folder) || photo_name(&format!("{stem}.JPG")).is_none() {
                    return None;
                }
                query.before = Some((folder.to_owned(), stem.to_owned()));
            }
            _ => return None,
        }
    }
    Some(query)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A JPEG whose maker note has the ImageTone `code`.
    fn photo(code: u16) -> Vec<u8> {
        let mut exif = b"Exif\0\0II*\0\x08\0\0\0\x01\0".to_vec();
        exif.extend_from_slice(&[0x69, 0x87, 4, 0, 1, 0, 0, 0, 26, 0, 0, 0, 0, 0, 0, 0]);
        exif.extend_from_slice(&[1, 0, 0x7c, 0x92, 7, 0, 1, 0, 0, 0, 44, 0, 0, 0, 0, 0, 0, 0]);
        exif.extend_from_slice(b"RICOH\0II\x01\0\x4f\0\x03\0\x01\0\0\0");
        exif.extend_from_slice(&code.to_le_bytes());
        exif.extend_from_slice(&[0, 0]);
        let mut out = vec![0xff, 0xd8, 0xff, 0xe1];
        out.extend_from_slice(&(exif.len() as u16 + 2).to_be_bytes());
        out.extend_from_slice(&exif);
        out.extend_from_slice(&[0xff, 0xda, 0, 2]);
        out
    }

    fn card(photos: &[(&str, &str, u16)]) -> tempfile::TempDir {
        let root = tempfile::tempdir().unwrap();
        for (folder, file, code) in photos {
            let dir = root.path().join("DCIM").join(folder);
            std::fs::create_dir_all(&dir).unwrap();
            std::fs::write(dir.join(file), photo(*code)).unwrap();
        }
        root
    }

    fn paths(answer: &PhotosResponse) -> Vec<&str> {
        answer.photos.iter().map(|p| p.path.as_str()).collect()
    }

    #[test]
    fn the_photos_of_a_look_newest_first_and_page_by_page() {
        let look = crate::looks::base_code("verita-200d-2383-v1");
        let root = card(&[
            ("100RICOH", "R0000001.JPG", look),
            ("100RICOH", "R0000002.JPG", 256),
            ("101RICOH", "R0000003.DNG", look),
            ("101RICOH", "R0000003.JPG", look),
            ("101RICOH", "R0000004.JPG", 256),
        ]);
        let photos = Photos::default();
        let first = query(Some("look=verita-200d-2383-v1&limit=1")).unwrap();
        let answer = photos.list(root.path(), &first).unwrap();
        // A photo taken as JPEG and DNG is its JPEG.
        assert_eq!(paths(&answer), ["101RICOH/R0000003.JPG"]);
        assert_eq!(answer.next.as_deref(), Some("101RICOH/R0000003"));
        let rest = query(Some("look=verita-200d-2383-v1&before=101RICOH/R0000003")).unwrap();
        let answer = photos.list(root.path(), &rest).unwrap();
        assert_eq!(paths(&answer), ["100RICOH/R0000001.JPG"]);
        assert_eq!(answer.next, None);
        // Without a Look, each photo with its code.
        let all = photos.list(root.path(), &query(None).unwrap()).unwrap();
        assert_eq!(all.photos.len(), 4);
        assert_eq!(all.photos[0].tone, Some(256));
    }

    #[test]
    fn an_answer_reads_a_bounded_number_of_photos() {
        let files: Vec<String> = (1..=READS + 1).map(|n| format!("R{n:07}.JPG")).collect();
        let shots: Vec<_> = files
            .iter()
            .map(|f| ("100RICOH", f.as_str(), 256))
            .collect();
        let root = card(&shots);
        let photos = Photos::default();
        let look = query(Some("look=verita-200d-2383-v1")).unwrap();
        let answer = photos.list(root.path(), &look).unwrap();
        assert!(answer.photos.is_empty());
        assert_eq!(answer.next, Some("100RICOH/R0000002".to_owned()));
        // The codes read are kept: the next answer reads only the rest.
        let answer = photos.list(root.path(), &look).unwrap();
        assert_eq!(answer.next, None);
    }

    #[test]
    fn a_folder_listed_while_newest_is_listed_again_once_a_newer_one_exists() {
        let look = crate::looks::base_code("verita-200d-2383-v1");
        let root = card(&[
            ("100RICOH", "R0000001.JPG", look),
            ("100RICOH", "R0000002.JPG", look),
        ]);
        let photos = Photos::default();
        let first = query(Some("look=verita-200d-2383-v1&limit=1")).unwrap();
        assert_eq!(
            paths(&photos.list(root.path(), &first).unwrap()),
            ["100RICOH/R0000002.JPG"]
        );
        // The camera takes one more photo, then starts a new folder.
        let dir = root.path().join("DCIM");
        std::fs::write(dir.join("100RICOH/R0000003.JPG"), photo(look)).unwrap();
        std::fs::create_dir(dir.join("101RICOH")).unwrap();
        std::fs::write(dir.join("101RICOH/R0000004.JPG"), photo(look)).unwrap();
        let rest = query(Some("look=verita-200d-2383-v1&before=100RICOH/R0000002")).unwrap();
        assert_eq!(
            paths(&photos.list(root.path(), &rest).unwrap()),
            ["100RICOH/R0000001.JPG"]
        );
        let all = query(Some("look=verita-200d-2383-v1")).unwrap();
        assert_eq!(
            paths(&photos.list(root.path(), &all).unwrap()),
            [
                "101RICOH/R0000004.JPG",
                "100RICOH/R0000003.JPG",
                "100RICOH/R0000002.JPG",
                "100RICOH/R0000001.JPG"
            ]
        );
    }

    #[test]
    fn a_query_takes_only_its_keys() {
        for text in [
            "limit=0",
            "limit=25",
            "look=Bad",
            "before=100RICOH",
            "x=1",
            "limit=1&limit=2",
        ] {
            assert_eq!(query(Some(text)), None, "{text}");
        }
        assert_eq!(query(Some("limit=3")).unwrap().limit, 3);
    }
}
