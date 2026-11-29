//! The official Look catalog of the camera's firmware, and the Looks added
//! from it.

use grkit_core::cover::{Cover, Variant};

use super::{LookAction, LookKey, Source};
use crate::camera_api::CatalogProblem;
use crate::domain::{
    CameraModel, CatalogLook, Look, LookError, LookGroup, LookSource, LooksSnapshot, look_media,
    looks::LookChange,
};
use crate::store::native_looks::Firmware;
use crate::store::{Alert, AppState, Route};
use crate::strings::tr;

/// An official Look of the catalog.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CatalogItem {
    pub look: CatalogLook,
    pub group: LookGroup,
}

/// A Film Look named by its ID (in a recipe, a preset, a share): what the
/// pages show of it, and how the camera gets it.
#[derive(Clone, Debug, PartialEq)]
pub struct LookRef {
    /// The camera's name of it, else the catalog's, else the firmware's,
    /// else words made from its ID.
    pub name: String,
    /// Its cover on the camera, else in the catalog.
    pub cover: Option<Cover>,
    pub availability: Availability,
}

/// How the connected camera gets a Film Look.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Availability {
    /// The camera has it.
    OnCamera,
    /// From the official catalog.
    Catalog,
    /// Made on the phone from the firmware of another camera.
    Unlock(Firmware),
    /// None of these: an imported Look, or one this app does not know.
    Unknown,
}

/// The firmware Look (GR IV's, GR II Positive) whose effect ID `matches`:
/// its name and the firmware that gives it.
fn firmware_look(matches: impl Fn(&str) -> bool) -> Option<(String, Firmware)> {
    use grkit_core::{gr2_looks, gr4_looks};
    if [gr2_looks::EFFECT_ID, gr2_looks::GR4_EFFECT_ID]
        .into_iter()
        .any(&matches)
    {
        return Some((gr2_looks::NAME.to_owned(), Firmware::Gr2));
    }
    gr4_looks::LOOKS
        .iter()
        .find(|look| matches(look.effect_id))
        .map(|look| (look.name.to_owned(), Firmware::Gr4))
}

/// Words for a Look ID, while nothing else names it.
fn id_words(id: &str) -> String {
    id.trim_end_matches("-v1")
        .split('-')
        .map(|word| {
            let mut chars = word.chars();
            chars
                .next()
                .map_or_else(String::new, |c| c.to_uppercase().chain(chars).collect())
        })
        .collect::<Vec<_>>()
        .join(" ")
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
            LookSource::Official => self.catalog_look(|id| id == look.id).map(|item| item.name),
            LookSource::Native => firmware_look(|id| id == look.id).map(|(name, _)| name),
            LookSource::Custom | LookSource::Unknown => None,
        }
    }

    /// The catalog Look whose ID `matches`, once the catalog is read.
    fn catalog_look(self, matches: impl Fn(&str) -> bool) -> Option<CatalogLook> {
        self.looks.catalog.with(|catalog| {
            catalog
                .as_ref()?
                .iter()
                .find(|item| matches(&item.look.id))
                .map(|item| item.look.clone())
        })
    }

    /// The name of the built-in Look whose ID `matches`: the catalog's, else
    /// the firmware's.
    pub(crate) fn builtin_look_name(self, matches: impl Fn(&str) -> bool) -> Option<String> {
        self.catalog_look(&matches)
            .map(|look| look.name)
            .or_else(|| firmware_look(matches).map(|(name, _)| name))
    }

    /// The Film Look `id` as the pages show it, wherever it comes from.
    pub fn look_ref(self, id: &str) -> LookRef {
        let on_camera = self.look(id);
        let catalog = self.catalog_look(|other| other == id);
        let firmware = firmware_look(|other| other == id);
        let availability = match (&on_camera, &catalog, &firmware) {
            (Some(_), _, _) => Availability::OnCamera,
            (None, Some(_), _) => Availability::Catalog,
            (None, None, Some((_, firmware))) => Availability::Unlock(*firmware),
            (None, None, None) => Availability::Unknown,
        };
        LookRef {
            name: on_camera
                .as_ref()
                .map(|look| look.name.clone())
                .or_else(|| catalog.as_ref().map(|look| look.name.clone()))
                .or_else(|| firmware.map(|(name, _)| name))
                .unwrap_or_else(|| id_words(id)),
            cover: on_camera
                .map(|look| look.shown_cover())
                .or_else(|| catalog.map(|look| look.shown_cover())),
            availability,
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
        let catalog = self.api().look_catalog(camera.0, camera.1.as_deref()).await;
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
                            group: look.group(),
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
    pub(crate) fn keep_catalog_for(self, model: CameraModel, firmware: Option<&str>) {
        let other = self.looks.catalog_for.with(|key| {
            key.as_ref()
                .is_some_and(|(m, f)| *m != model || f.as_deref() != firmware)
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
        self.spawn_task(async move { self.ensure_catalog().await });
    }

    /// Add an official Look from the catalog.
    pub fn add_catalog_look(self, id: String) {
        if let Some(problem) = self
            .looks
            .snapshot
            .live()
            .and_then(|snapshot| snapshot.room_problem())
        {
            self.alert(Alert::Look(problem));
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
        let work = (LookKey::Look(id.clone()), LookAction::Add);
        if !self.looks.slot.claim(work.clone()) {
            return;
        }
        self.looks.adding.update(|adding| {
            adding.insert(id.clone());
        });
        self.run(async move {
            let (grf, cover) = match self.official_grf(&item).await {
                Ok(parts) => parts,
                Err(error) => {
                    self.looks.slot.release_if(&work);
                    self.looks.adding.update(|a| {
                        a.remove(&id);
                    });
                    self.change_failed(Alert::Look(error));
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
            .live()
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
        if self.looks.snapshot.live().is_none() {
            return Err(LookError::Changed);
        }
        // The slot covers the download too.
        let work = (LookKey::Look(id.to_owned()), LookAction::Add);
        if !self.looks.slot.claim(work.clone()) {
            return Err(LookError::Busy);
        }
        let (grf, cover) = match self.official_grf(&item).await {
            Ok(parts) => parts,
            Err(error) => {
                self.looks.slot.release_if(&work);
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
