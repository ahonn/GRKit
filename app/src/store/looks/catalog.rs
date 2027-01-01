//! The official Look catalog of the camera's firmware, and the Looks added
//! from it.

use std::cell::RefCell;

use grkit_core::cover::{Cover, Variant};
use nsh_core::prelude::*;

use super::{LookAction, LookKey, LookWork, Source};
use crate::camera_api::CatalogProblem;
use crate::domain::{
    Camera, CameraModel, CatalogLook, Look, LookError, LookGroup, LookSource, LooksSnapshot,
    look_media, looks::LookChange,
};
use crate::store::native_looks::Firmware;
use crate::store::session::Sent;
use crate::store::{Alert, AppState, Route};
use crate::strings::tr;

/// The official catalog, kept in the Looks state.
#[derive(Clone, Copy)]
pub(super) struct CatalogState {
    items: Signal<Option<Vec<CatalogItem>>>,
    error: Signal<Option<String>>,
    /// The site's name of the camera firmware that the catalog is for.
    target: Signal<Option<String>>,
    /// The camera model, whether it is the Monochrome one, and the firmware
    /// that the catalog, its error, and the base gamma are for.
    camera: Stored<Option<(CameraModel, bool, Option<String>)>>,
    /// The camera's base gamma, from the catalog: imports fit to it.
    base_gamma: Stored<RefCell<Option<Vec<u16>>>>,
}

impl CatalogState {
    pub(super) fn new() -> Self {
        Self {
            items: signal(None),
            error: signal(None),
            target: signal(None),
            camera: stored(None),
            base_gamma: stored(RefCell::new(None)),
        }
    }
}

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
        self.looks.catalog.items.get()
    }

    /// `snapshot` with the catalog cover of each Look that came without a
    /// cover (`LooksSnapshot::with_catalog_covers`).
    pub(super) fn with_catalog_covers(self, snapshot: LooksSnapshot) -> LooksSnapshot {
        self.looks.catalog.items.with(|catalog| match catalog {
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
    pub(super) fn catalog_look(self, matches: impl Fn(&str) -> bool) -> Option<CatalogLook> {
        self.looks.catalog.items.with(|catalog| {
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

    /// The site's name of the camera firmware, once the catalog is read:
    /// the files of its official Looks are under it.
    pub(super) fn catalog_target(self) -> Option<String> {
        self.looks.catalog.target.get()
    }

    pub fn catalog_error(self) -> Option<String> {
        self.looks.catalog.error.get()
    }

    /// The official Look `id` is being added, from the Add page or for a
    /// recipe or a share.
    pub fn catalog_adding(self, id: &str) -> bool {
        self.look_working(id, LookAction::Add)
    }

    /// Load the official catalog for the camera firmware.
    /// The base gamma of imports and previews: the connected camera's, from
    /// its catalog; without a camera, the built-in one (the same on each
    /// camera so far). `None` while a connected camera's catalog is missing.
    pub(super) async fn base_gamma(self) -> Option<Vec<u16>> {
        if !self.camera_online() {
            return Some(
                self.looks
                    .catalog
                    .base_gamma
                    .with(|b| b.borrow().clone())
                    .unwrap_or_else(crate::domain::look_media::builtin_base_gamma),
            );
        }
        if self.looks.catalog.base_gamma.with(|b| b.borrow().is_none()) {
            self.ensure_catalog().await;
        }
        self.looks.catalog.base_gamma.with(|b| b.borrow().clone())
    }

    pub(super) async fn ensure_catalog(self) {
        if self.looks.catalog.items.get().is_some() {
            return;
        }
        let Some(status) = self.status.get() else {
            return;
        };
        let key = |c: Camera| (c.model, c.monochrome, c.firmware);
        let camera = key(status.camera);
        let monochrome = camera.1;
        let catalog = self
            .api()
            .look_catalog(camera.0, camera.1, camera.2.as_deref())
            .await;
        // Another camera connected during the read.
        if self.status.get().is_none_or(|s| key(s.camera) != camera) {
            return;
        }
        self.looks.catalog.camera.with(|key| *key = Some(camera));
        match catalog {
            Err(CatalogProblem::Unsupported) => {
                self.looks
                    .catalog
                    .error
                    .set(Some(tr("looks.catalog_unsupported", &[])));
            }
            Ok((target, catalog)) => {
                self.looks
                    .catalog
                    .base_gamma
                    .with(|b| *b.borrow_mut() = Some(catalog.base_gamma.clone()));
                self.looks.catalog.target.set(Some(target));
                self.looks.catalog.error.set(None);
                self.looks.catalog.items.set(Some(
                    catalog
                        .looks
                        .into_iter()
                        // GR IV Monochrome loads no color Look.
                        .filter(|look| look.monochrome || !monochrome)
                        .map(|look| CatalogItem {
                            group: look.group(),
                            look,
                        })
                        .collect(),
                ));
            }
            Err(CatalogProblem::Offline(error)) => {
                app_warn!("Could not load the Look catalog: {error}");
                self.looks
                    .catalog
                    .error
                    .set(Some(tr("looks.catalog_offline", &[])));
            }
        }
    }

    /// A camera connected: forget the catalog and the base gamma of another
    /// model or firmware. The same camera keeps them, and so does the phone
    /// without a camera (`base_gamma`).
    pub(crate) fn keep_catalog_for(self, camera: &Camera) {
        let other = self.looks.catalog.camera.with(|key| {
            key.as_ref().is_some_and(|(model, monochrome, firmware)| {
                (*model, *monochrome, firmware)
                    != (camera.model, camera.monochrome, &camera.firmware)
            })
        });
        if other {
            self.looks.catalog.camera.with(|key| *key = None);
            self.looks.catalog.items.set(None);
            self.looks.catalog.error.set(None);
            self.looks.catalog.target.set(None);
            self.looks
                .catalog
                .base_gamma
                .with(|b| *b.borrow_mut() = None);
        }
    }

    /// Read the catalog again after a failed read: the error goes while the
    /// read runs.
    pub fn retry_catalog(self) {
        self.looks.catalog.error.set(None);
        self.load_catalog();
    }

    /// Show the All Looks list: load the catalog.
    pub fn load_catalog(self) {
        if self.looks.catalog.items.get().is_some() {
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
            .items
            .get()
            .and_then(|items| items.into_iter().find(|item| item.look.id == id))
        else {
            return;
        };
        let Some(work) = self.claim_official(&id) else {
            return;
        };
        self.run(async move {
            let sent = self.add_official(work, &item).await;
            self.report_look_change(sent);
        });
    }

    /// Take the Looks slot to add the official Look `id`. The slot covers
    /// the download too: a second add waits its turn instead of losing the
    /// slot after its download.
    fn claim_official(self, id: &str) -> Option<LookWork> {
        let work = (LookKey::Look(id.to_owned()), LookAction::Add);
        self.looks.slot.claim(work.clone()).then_some(work)
    }

    /// Add the official Look `item` in the slot that `work` holds
    /// (`claim_official`): its file, then the change. A download that fails
    /// gives the slot back and answers with its error.
    async fn add_official(self, work: LookWork, item: &CatalogItem) -> Sent<Result<(), LookError>> {
        // The session's end reset the slot, and a newer session may hold an
        // equal claim.
        let Some(parts) = self.within_session(self.official_grf(item)).await else {
            return Sent::Cut;
        };
        let (grf, cover) = match parts {
            Ok(parts) => parts,
            Err(error) => {
                self.looks.slot.release_if(&work);
                return Sent::Answered(Err(error));
            }
        };
        let change = LookChange::Content {
            id: item.look.id.clone(),
            grf,
            cover,
        };
        self.send_look_change(work, change, |_, _| {}).await
    }

    /// The file of an official Look as the camera gets it, with the cover of
    /// the scheme of the card, and the cover it sends.
    async fn official_grf(self, item: &CatalogItem) -> Result<(Vec<u8>, Option<Cover>), LookError> {
        let source = Source::Catalog {
            look: item.look.clone(),
        };
        let grf = self.source_bytes(&source).await.ok_or(LookError::Offline)?;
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
            .items
            .get()
            .and_then(|items| items.into_iter().find(|item| item.look.id == id))
            .ok_or(LookError::Offline)?;
        if self.looks.snapshot.live().is_none() {
            return Err(LookError::Changed);
        }
        let work = self.claim_official(id).ok_or(LookError::Busy)?;
        match self.add_official(work, &item).await {
            Sent::Answered(result) => result,
            Sent::Cut => Err(LookError::ConnectionLost),
        }
    }
}

/// Demo screens (`dev::screens`).
#[cfg(demo)]
impl AppState {
    /// A catalog Look being added.
    pub(crate) fn seed_adding(self, id: &str) {
        self.claim_official(id);
    }
}
