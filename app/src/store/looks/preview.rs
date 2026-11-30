//! The sample photo with each Look, made once and kept.

use std::{
    cell::RefCell,
    collections::{BTreeMap, BTreeSet},
};

use nsh_core::prelude::*;

use super::{CatalogItem, Source};
use crate::domain::look_media;
use crate::store::AppState;
use crate::store::session::off_thread;

/// The sample photos, kept in the Looks state.
#[derive(Clone, Copy)]
pub(super) struct PreviewState {
    /// The sample photo with each Look, as PNG `data:` URIs, by the digest
    /// of the Look's file; `None` when it cannot be made.
    made: Signal<BTreeMap<String, Option<String>>>,
    /// The previews asked for, so each is made once.
    asked: Stored<RefCell<BTreeSet<String>>>,
}

impl PreviewState {
    pub(super) fn new() -> Self {
        Self {
            made: signal(BTreeMap::new()),
            asked: stored(RefCell::new(BTreeSet::new())),
        }
    }
}

impl AppState {
    /// The sample photo with the Look `id` as a PNG `data:` URI, once made.
    /// The first ask starts it: an official Look takes its preview table
    /// from the site, another Look one made from its file.
    pub fn look_preview(self, id: &str) -> Option<String> {
        let look = self.look(id)?;
        let source = Source::Camera {
            id: look.id.clone(),
        };
        self.preview(look.content_hash.clone(), look.id, source)
    }

    /// The sample photo with a Look that the phone keeps, as
    /// [`Self::look_preview`]; the same file as a camera Look shares its
    /// preview.
    pub fn phone_preview(self, item: &crate::domain::library::Item) -> Option<String> {
        let grf = item.look.as_ref()?.grf.clone();
        let key = grkit_core::packaging::sha256(&grf);
        self.preview(key, item.id.clone(), Source::Phone { grf })
    }

    /// The sample photo with the Look of a share or of a phone item, by the
    /// digest of its file, as [`Self::phone_preview`].
    pub fn shared_preview(self, look: &grkit_core::share::SharedLook) -> Option<String> {
        let key = grkit_core::packaging::sha256(&look.grf);
        self.preview(
            key.clone(),
            key,
            Source::Phone {
                grf: look.grf.clone(),
            },
        )
    }

    /// The sample photo with the Look that Import made, as
    /// [`Self::phone_preview`], once Import is done.
    pub fn import_preview(self) -> Option<String> {
        let grf = self.import_grf()?;
        let key = grkit_core::packaging::sha256(&grf);
        self.preview(key.clone(), key, Source::Phone { grf })
    }

    /// The sample photo with an official Look of the catalog, for the Add
    /// page, as [`Self::look_preview`].
    pub fn catalog_preview(self, item: &CatalogItem) -> Option<String> {
        let source = Source::Catalog {
            look: item.look.clone(),
        };
        self.preview(
            format!("catalog:{}", item.look.id),
            item.look.id.clone(),
            source,
        )
    }

    /// The preview kept under `key`, or `None` while it is made: the first
    /// ask starts it.
    fn preview(self, key: String, id: String, source: Source) -> Option<String> {
        if let Some(made) = self.looks.preview.made.with(|p| p.get(&key).cloned()) {
            return made;
        }
        let first = self
            .looks
            .preview
            .asked
            .with(|r| r.borrow_mut().insert(key.clone()));
        if first {
            self.spawn_task(async move {
                let made = self.make_preview(&id, source).await;
                self.looks.preview.made.update(|p| {
                    p.insert(key, made);
                });
            });
        }
        None
    }

    /// The sample photo as the camera's Standard renders it, without a
    /// Look: the site's table for the camera's firmware.
    pub fn standard_preview(self) -> Option<String> {
        const KEY: &str = "standard";
        if let Some(made) = self.looks.preview.made.with(|p| p.get(KEY).cloned()) {
            return made;
        }
        let first = self
            .looks
            .preview
            .asked
            .with(|r| r.borrow_mut().insert(KEY.to_owned()));
        if first {
            self.spawn_task(async move {
                self.ensure_catalog().await;
                let made = match self.catalog_target() {
                    Some(target) => match self.api().standard_table(&target).await {
                        Ok(table) => off_thread(move || {
                            crate::domain::look_preview::sample_preview_png(&table).ok()
                        })
                        .await
                        .flatten()
                        .map(|png| crate::domain::images::data_uri("image/png", &png)),
                        Err(_) => None,
                    },
                    None => None,
                };
                self.looks.preview.made.update(|p| {
                    p.insert(KEY.to_owned(), made);
                });
            });
        }
        None
    }

    /// The sample photo with the Look `id`: the site's table of an official
    /// Look, else a table made from the Look's file in `source`.
    async fn make_preview(self, id: &str, source: Source) -> Option<String> {
        let table = match self.catalog_table(id).await {
            Some(table) => table,
            // The site has the tables of its Looks: an official Look is not
            // downloaded whole for a preview.
            None if matches!(source, Source::Catalog { .. }) => return None,
            None => {
                let base_gamma = self.base_gamma().await?;
                let grf = self.source_bytes(&source).await?;
                off_thread(move || look_media::preview_table(&grf, &base_gamma).ok())
                    .await
                    .flatten()?
            }
        };
        let png = off_thread(move || crate::domain::look_preview::sample_preview_png(&table).ok())
            .await
            .flatten()?;
        Some(crate::domain::images::data_uri("image/png", &png))
    }

    /// The site's preview table of the official Look `id`, which shows the
    /// camera's own tone of a Look made from a native one.
    async fn catalog_table(self, id: &str) -> Option<Vec<u8>> {
        self.ensure_catalog().await;
        let target = self.catalog_target()?;
        let look = self.catalog_look(|other| other == id)?;
        self.api().preview_table(&target, &look).await.ok()
    }
}
