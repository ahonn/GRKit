//! The official Look catalog of the camera's firmware, and the Looks added
//! from it.

use grkit_core::cover::{Cover, Variant};
use nsh_core::prelude::*;

use super::{LookAction, Source};
use crate::camera_api::CatalogProblem;
use crate::domain::{
    CameraModel, CatalogLook, Look, LookError, LookGroup, LookSource, LooksSnapshot, group_of,
    look_media, looks::LookChange,
};
use crate::store::{AppState, Route};
use crate::strings::tr;

/// An official Look of the catalog.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CatalogItem {
    pub look: CatalogLook,
    pub group: LookGroup,
}

impl AppState {
    /// Open the page of the official Looks that the camera does not have.
    pub fn open_add(self) {
        self.load_catalog();
        self.push(Route::LookAdd);
    }

    pub fn catalog_items(self) -> Option<Vec<CatalogItem>> {
        self.looks.catalog.get()
    }

    /// `snapshot` with the catalog cover of each Look that came without a
    /// cover (`LooksSnapshot::with_catalog_covers`).
    pub(super) fn with_catalog_covers(self, snapshot: LooksSnapshot) -> LooksSnapshot {
        self.looks.catalog.with(|catalog| match catalog {
            Some(items) => snapshot.with_catalog_covers(|id| {
                items
                    .iter()
                    .find(|item| item.look.id == id)
                    .and_then(|item| item.look.film_cover())
            }),
            None => snapshot,
        })
    }

    /// The name that a built-in Look comes with: the catalog's for an
    /// official Look, the firmware's for an unlocked one. None for an
    /// import, or while the catalog is not read.
    pub fn default_look_name(self, look: &Look) -> Option<String> {
        match look.source {
            LookSource::Official => self.looks.catalog.with(|catalog| {
                catalog
                    .as_ref()?
                    .iter()
                    .find(|item| item.look.id == look.id)
                    .map(|item| item.look.name.clone())
            }),
            LookSource::Native => {
                if look.id == grkit_core::gr2_looks::EFFECT_ID
                    || look.id == grkit_core::gr2_looks::GR4_EFFECT_ID
                {
                    return Some(grkit_core::gr2_looks::NAME.to_owned());
                }
                grkit_core::gr4_looks::LOOKS
                    .iter()
                    .find(|native| native.effect_id == look.id)
                    .map(|native| native.name.to_owned())
            }
            LookSource::Custom | LookSource::Unknown => None,
        }
    }

    pub fn catalog_error(self) -> Option<String> {
        self.looks.catalog_error.get()
    }

    pub fn catalog_adding(self, id: &str) -> bool {
        self.looks.adding.get().contains(id)
    }

    /// Load the official catalog for the camera firmware.
    /// The base gamma of imports and previews: the connected camera's, from
    /// its catalog; without a camera, the built-in one (the same on each
    /// camera so far). `None` while a connected camera's catalog is missing.
    pub(super) async fn base_gamma(self) -> Option<Vec<u16>> {
        if !self.camera_online() {
            return Some(
                self.looks
                    .base_gamma
                    .with(|b| b.borrow().clone())
                    .unwrap_or_else(crate::domain::look_media::builtin_base_gamma),
            );
        }
        if self.looks.base_gamma.with(|b| b.borrow().is_none()) {
            self.ensure_catalog().await;
        }
        self.looks.base_gamma.with(|b| b.borrow().clone())
    }

    pub(super) async fn ensure_catalog(self) {
        if self.looks.catalog.get().is_some() {
            return;
        }
        let Some(status) = self.status.get() else {
            return;
        };
        let camera = (status.camera.model, status.camera.firmware);
        let catalog = self.api().look_catalog(camera.0, &camera.1).await;
        // Another camera connected during the read.
        if self
            .status
            .get()
            .is_none_or(|s| (s.camera.model, s.camera.firmware) != camera)
        {
            return;
        }
        self.looks.catalog_for.with(|key| *key = Some(camera));
        match catalog {
            Err(CatalogProblem::Unsupported) => {
                self.looks
                    .catalog_error
                    .set(Some(tr("looks.catalog_unsupported", &[])));
            }
            Ok((target, catalog)) => {
                self.looks
                    .base_gamma
                    .with(|b| *b.borrow_mut() = Some(catalog.base_gamma.clone()));
                self.looks.catalog_target.set(Some(target));
                self.looks.catalog_error.set(None);
                self.looks.catalog.set(Some(
                    catalog
                        .looks
                        .into_iter()
                        .map(|look| CatalogItem {
                            group: group_of(&look.id, look.monochrome),
                            look,
                        })
                        .collect(),
                ));
            }
            Err(CatalogProblem::Offline(error)) => {
                log::warn!("Could not load the Look catalog: {error}");
                self.looks
                    .catalog_error
                    .set(Some(tr("looks.catalog_offline", &[])));
            }
        }
    }

    /// A camera connected: forget the catalog and the base gamma of another
    /// model or firmware. The same camera keeps them, and so does the phone
    /// without a camera (`base_gamma`).
    pub(crate) fn keep_catalog_for(self, model: CameraModel, firmware: &str) {
        let other = self.looks.catalog_for.with(|key| {
            key.as_ref()
                .is_some_and(|(m, f)| *m != model || f != firmware)
        });
        if other {
            self.looks.catalog_for.with(|key| *key = None);
            self.looks.catalog.set(None);
            self.looks.catalog_error.set(None);
            self.looks.catalog_target.set(None);
            self.looks.base_gamma.with(|b| *b.borrow_mut() = None);
        }
    }

    /// Read the catalog again after a failed read: the error goes while the
    /// read runs.
    pub fn retry_catalog(self) {
        self.looks.catalog_error.set(None);
        self.load_catalog();
    }

    /// Show the All Looks list: load the catalog.
    pub fn load_catalog(self) {
        if self.looks.catalog.get().is_some() {
            return;
        }
        self.root.run(|| {
            spawn(async move {
                self.ensure_catalog().await;
            });
        });
    }

    /// Add an official Look from the catalog.
    pub fn add_catalog_look(self, id: String) {
        if self
            .looks
            .snapshot
            .get()
            .and_then(|snapshot| snapshot.room_problem())
            .map(|problem| self.alert_look_error(problem))
            .is_some()
        {
            return;
        }
        let Some(item) = self
            .looks
            .catalog
            .get()
            .and_then(|items| items.into_iter().find(|item| item.look.id == id))
        else {
            return;
        };
        // The slot covers the download too: a second add waits its turn
        // instead of losing the slot after its download.
        if !self.claim_look(&id, LookAction::Add) {
            return;
        }
        let work = (id.clone(), LookAction::Add);
        self.looks.adding.update(|adding| {
            adding.insert(id.clone());
        });
        self.run(async move {
            let (grf, cover) = match self.official_grf(&item).await {
                Ok(parts) => parts,
                Err(error) => {
                    self.release_look(&work);
                    self.looks.adding.update(|a| {
                        a.remove(&id);
                    });
                    self.alert_look_error(error);
                    return;
                }
            };
            let finish = move |app: AppState, _ok: bool| {
                app.looks.adding.update(|a| {
                    a.remove(&item.look.id);
                });
            };
            self.run_change(work, LookChange::Content { id, grf, cover }, finish);
        });
    }

    /// The file of an official Look as the camera gets it, with the cover of
    /// the scheme of the card, and the cover it sends.
    async fn official_grf(self, item: &CatalogItem) -> Result<(Vec<u8>, Option<Cover>), LookError> {
        let source = Source::Catalog {
            look: item.look.clone(),
        };
        let grf = self
            .source_bytes(&source)
            .await
            .ok_or_else(|| LookError::Service(tr("looks.catalog_offline", &[])))?;
        // The Look gets the cover of the scheme of the card. Its file has the
        // gray cover, which the camera knows.
        let scheme = self
            .looks
            .snapshot
            .get()
            .map(|snapshot| snapshot.official_covers)
            .unwrap_or_default();
        let film_box = scheme.variant(item.look.monochrome) == Variant::FilmBox;
        let cover = item
            .look
            .film_cover()
            .filter(|_| film_box)
            .map(|statement| statement.film_box());
        let grf = match &cover {
            Some(cover) => look_media::with_cover(&grf, cover)
                .map_err(|error| LookError::Service(error.to_string()))?,
            None => grf,
        };
        Ok((grf, cover))
    }

    /// Add the official Look `id` that a recipe needs, unless the camera has
    /// it. The camera lists a new Look after it starts again. The add holds
    /// the Looks slot, as on the Add page, and is refused with `Busy` while
    /// another Looks change runs.
    pub(crate) async fn ensure_official_look(self, id: &str) -> Result<(), LookError> {
        if self.look(id).is_some() {
            return Ok(());
        }
        self.ensure_catalog().await;
        let item = self
            .looks
            .catalog
            .get()
            .and_then(|items| items.into_iter().find(|item| item.look.id == id))
            .ok_or_else(|| LookError::Service(tr("looks.catalog_offline", &[])))?;
        if self.looks.snapshot.with(Option::is_none) {
            return Err(LookError::Changed);
        }
        // The slot covers the download too.
        if !self.claim_look(id, LookAction::Add) {
            return Err(LookError::Busy);
        }
        let work = (id.to_owned(), LookAction::Add);
        let (grf, cover) = match self.official_grf(&item).await {
            Ok(parts) => parts,
            Err(error) => {
                self.release_look(&work);
                return Err(error);
            }
        };
        let change = LookChange::Content {
            id: id.to_owned(),
            grf,
            cover,
        };
        self.send_change(work, change, |_, _| {})
            .await
            .unwrap_or(Err(LookError::ConnectionLost))
    }
}

/// Demo screens (`dev::screens`).
#[cfg(demo)]
impl AppState {
    /// A catalog Look being added.
    pub(crate) fn seed_adding(self, id: &str) {
        self.looks.adding.update(|a| {
            a.insert(id.to_owned());
        });
    }
}
