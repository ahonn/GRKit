//! The photos of the card taken with each camera Look, for the grid on the
//! Look's page. The service reads a bounded number of photos for each
//! answer, so the grid fills a page at a time, the next one when the person
//! scrolls near its end.

use std::{
    cell::{Cell, RefCell},
    collections::{BTreeMap, BTreeSet},
};

use grkit_protocol::photos::Photo;
use nsh_core::prelude::*;

use crate::store::AppState;
use crate::store::session::off_thread;

/// The photos of one read: four rows of three.
pub const PHOTO_PAGE: usize = 12;
/// The answers that one page waits for at most. Each reads up to
/// `grkit_serve::photos::READS` photos of the card, so a Look last used
/// long ago does not keep the camera reading its card.
const ANSWERS_MAX: usize = 5;

/// The photos of one Look, as read so far.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LookPhotos {
    /// Newest first.
    pub photos: Vec<Photo>,
    /// Whether the card may hold older photos with the Look.
    pub more: bool,
    /// Whether a read runs.
    pub loading: bool,
    /// Whether the last read failed: the next one waits for the person.
    pub failed: bool,
}

/// The camera start, and the path of the newest photo of its card.
type Newest = (String, Option<String>);

/// The photos, kept in the Looks state.
#[derive(Clone, Copy)]
pub(super) struct PhotoState {
    /// The photos of each Look, by the camera start and the Look's ID.
    /// Without an entry, none was asked for; `None`, the camera's GRKit
    /// does not list photos.
    lists: Signal<BTreeMap<String, Option<LookPhotos>>>,
    /// Where the next read of each Look goes on.
    next: Stored<RefCell<BTreeMap<String, String>>>,
    /// The preview of each photo, a JPEG `data:` URI turned upright, by the
    /// camera start and the photo's path; `None` when it cannot be read.
    previews: Signal<BTreeMap<String, Option<String>>>,
    /// The previews asked for, so each is read once for each camera start.
    asked: Stored<RefCell<BTreeSet<String>>>,
    /// The newest photo of the card at the last check: a newer one makes
    /// the lists read again.
    newest: Stored<RefCell<Option<Newest>>>,
    /// Whether a check runs.
    checking: Stored<Cell<bool>>,
}

impl PhotoState {
    pub(super) fn new() -> Self {
        Self {
            lists: signal(BTreeMap::new()),
            next: stored(RefCell::new(BTreeMap::new())),
            previews: signal(BTreeMap::new()),
            asked: stored(RefCell::new(BTreeSet::new())),
            newest: stored(RefCell::new(None)),
            checking: stored(Cell::new(false)),
        }
    }
}

impl AppState {
    /// The photos of the card taken with the camera Look `id`; `None`
    /// without a camera, or when its GRKit does not list photos. The first
    /// ask for each camera start reads the first page.
    pub fn look_photos(self, id: &str) -> Option<LookPhotos> {
        let key = self.photo_key(id)?;
        match self.looks.photo.lists.with(|l| l.get(&key).cloned()) {
            Some(list) => list,
            None => {
                self.read_look_photos(key, id.to_owned());
                Some(LookPhotos {
                    loading: true,
                    ..LookPhotos::default()
                })
            }
        }
    }

    /// Read the next page of the photos of the camera Look `id`, unless
    /// the last read failed.
    pub fn more_look_photos(self, id: &str) {
        self.next_look_photos(id, false);
    }

    /// Read the next page of the photos of the camera Look `id` again
    /// after a read failed.
    pub fn retry_look_photos(self, id: &str) {
        self.next_look_photos(id, true);
    }

    fn next_look_photos(self, id: &str, retry: bool) {
        let Some(key) = self.photo_key(id) else {
            return;
        };
        let ready = self.looks.photo.lists.with(|l| {
            l.get(&key)
                .and_then(|list| list.as_ref())
                .is_some_and(|list| list.more && !list.loading && (retry || !list.failed))
        });
        if ready {
            self.read_look_photos(key, id.to_owned());
        }
    }

    /// Read the photos of the Looks again when the card has a newer photo
    /// than at the last check, as the camera does not tell when it takes
    /// one; and a first read that failed. Each check reads one photo.
    pub(crate) fn refresh_look_photos(self) {
        let Some(boot_id) = self.photo_boot() else {
            return;
        };
        let photo = self.looks.photo;
        if photo.checking.with(|c| c.replace(true)) {
            return;
        }
        self.spawn_task(async move {
            let reads = self.looks.camera_reads.with(|r| r.clone());
            let answer = {
                let _one_at_a_time = reads.lock().await;
                self.api().newest_photo().await
            };
            photo.checking.with(|c| c.set(false));
            let newest = match answer {
                Ok(Some(answer)) => answer.photos.first().map(|photo| photo.path.clone()),
                // Without a listing nothing is read again; after a failure,
                // the next check tries again.
                Ok(None) | Err(_) => return,
            };
            let seen = (boot_id.clone(), newest);
            let newer = photo
                .newest
                .with(|n| n.borrow_mut().replace(seen.clone()))
                .is_none_or(|last| last != seen);
            let prefix = format!("{boot_id}/");
            // A list that is being read stays: its read goes on.
            let stale = photo.lists.with(|l| {
                l.iter()
                    .filter(|(key, list)| {
                        key.starts_with(&prefix)
                            && list.as_ref().is_some_and(|list| {
                                !list.loading && (newer || list.failed && list.photos.is_empty())
                            })
                    })
                    .map(|(key, _)| key.clone())
                    .collect::<Vec<_>>()
            });
            if stale.is_empty() {
                return;
            }
            photo.next.with(|n| {
                let mut n = n.borrow_mut();
                for key in &stale {
                    n.remove(key);
                }
            });
            photo.lists.update(|l| {
                for key in &stale {
                    l.remove(key);
                }
            });
        });
    }

    /// The preview of the photo `photo`, upright, as a JPEG `data:` URI,
    /// once read; `None` before, or when it cannot be read. The first ask
    /// for each camera start reads it.
    pub fn photo_preview(self, photo: &Photo) -> Option<String> {
        if !self.camera_online() {
            return None;
        }
        let key = format!("{}/{}", self.looks_snapshot()?.boot_id, photo.path);
        if let Some(made) = self.looks.photo.previews.with(|p| p.get(&key).cloned()) {
            return made;
        }
        let first = self
            .looks
            .photo
            .asked
            .with(|a| a.borrow_mut().insert(key.clone()));
        if first {
            let path = photo.path.clone();
            let orientation = photo.orientation.unwrap_or(1);
            self.spawn_task(async move {
                let jpeg = self.read_photo_preview(path, orientation).await;
                let made = jpeg.map(|jpeg| crate::domain::images::data_uri("image/jpeg", &jpeg));
                self.looks.photo.previews.update(|p| {
                    p.insert(key, made);
                });
            });
        }
        None
    }

    /// Read the preview of the photo at `path` from the camera, a JPEG
    /// turned upright by `orientation`; `None` when it cannot be read.
    pub(super) async fn read_photo_preview(
        self,
        path: String,
        orientation: u16,
    ) -> Option<Vec<u8>> {
        let reads = self.looks.camera_reads.with(|r| r.clone());
        let jpeg = {
            let _one_at_a_time = reads.lock().await;
            self.api().photo_preview(&path).await
        };
        match jpeg {
            Ok(Some(jpeg)) if orientation <= 1 => Some(jpeg),
            Ok(Some(jpeg)) => off_thread(move || {
                crate::domain::shutdown_picture::upright_jpeg(&jpeg, orientation)
            })
            .await
            .flatten(),
            _ => None,
        }
    }

    /// The key of the photos of the Look `id` for this camera start.
    fn photo_key(self, id: &str) -> Option<String> {
        Some(format!("{}/{id}", self.photo_boot()?))
    }

    /// The camera start that the photos are read for.
    fn photo_boot(self) -> Option<String> {
        if !self.camera_online() {
            return None;
        }
        Some(self.looks_snapshot()?.boot_id)
    }

    /// Read photos of the Look `id` until a page is full, the card has no
    /// more, or [`ANSWERS_MAX`] answers came: the grid shows each answer.
    fn read_look_photos(self, key: String, id: String) {
        let lists = self.looks.photo.lists;
        let list_key = key.clone();
        let set = move |change: &dyn Fn(&mut Option<LookPhotos>)| {
            lists.update(|l| {
                let list = l
                    .entry(list_key.clone())
                    .or_insert_with(|| Some(LookPhotos::default()));
                change(list);
            });
        };
        set(&|list| {
            if let Some(list) = list {
                list.loading = true;
                list.failed = false;
            }
        });
        let next = self.looks.photo.next;
        self.spawn_task(async move {
            let mut found = 0;
            for _ in 0..ANSWERS_MAX {
                let before = next.with(|n| n.borrow().get(&key).cloned());
                let reads = self.looks.camera_reads.with(|r| r.clone());
                let answer = {
                    let _one_at_a_time = reads.lock().await;
                    self.api()
                        .look_photos(&id, PHOTO_PAGE - found, before)
                        .await
                };
                let answer = match answer {
                    Ok(Some(answer)) => answer,
                    // The camera's GRKit does not list photos.
                    Ok(None) => {
                        set(&|list| *list = None);
                        return;
                    }
                    // Keep what was read; the person can ask again.
                    Err(_) => {
                        set(&|list| {
                            if let Some(list) = list {
                                list.more = true;
                                list.failed = true;
                            }
                        });
                        break;
                    }
                };
                found += answer.photos.len();
                next.with(|n| match &answer.next {
                    Some(at) => n.borrow_mut().insert(key.clone(), at.clone()),
                    None => n.borrow_mut().remove(&key),
                });
                let more = answer.next.is_some();
                set(&|list| {
                    if let Some(list) = list {
                        list.photos.extend(answer.photos.iter().cloned());
                        list.more = more;
                    }
                });
                if !more || found >= PHOTO_PAGE {
                    break;
                }
            }
            set(&|list| {
                if let Some(list) = list {
                    list.loading = false;
                }
            });
        });
    }
}
