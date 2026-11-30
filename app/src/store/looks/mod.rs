//! Film Looks of the connected camera: the list, changes, covers, the
//! official catalog (`catalog`), the sample photos (`preview`), and imports
//! (`import`). The camera is authoritative: every change ends with a fresh
//! read of its Looks, also after a failure.

mod catalog;
mod import;
mod preview;

use std::{
    cell::RefCell,
    collections::{BTreeMap, BTreeSet},
};

use grkit_core::cover::Cover;
use nsh_core::prelude::*;

use super::alerts::HudGuard;
use super::resource::{CameraValue, ChangeSlot, ReadState, ReorderDraft};
use super::session::{SessionEvent, Surface};
use super::{Alert, AppState, Notice, Route, Tab};
use crate::camera_api::Fetched;
use crate::domain::PeripheralId;
use crate::domain::{
    CameraModel, CatalogLook, JournalState, Look, LookError, LookFilter, LooksSnapshot, look_media,
    looks::LookChange, valid_name,
};
use crate::records::snapshot::Kind;

pub use catalog::{Availability, CatalogItem, LookRef};
pub use import::ImportDraft;

/// What a change to the Looks does, so that only its own control shows it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LookAction {
    Toggle,
    /// Make the Look the camera's Film Look.
    Apply,
    Rename,
    Cover,
    DefaultCover,
    Delete,
    /// To the card only, or back to the camera.
    Move,
    TakeBack,
    Add,
    Order,
    Send,
}

/// What a change to the Looks is about.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LookKey {
    /// One Look, by ID.
    Look(String),
    /// The order of the camera's Looks.
    Order,
}

/// The change under way: what it is about, and how.
type LookWork = (LookKey, LookAction);

/// Where the bytes of one Look content come from.
#[derive(Clone, Debug)]
enum Source {
    Camera {
        id: String,
    },
    Catalog {
        look: CatalogLook,
    },
    /// A Look file that the phone keeps (`domain::library`).
    Phone {
        grf: Vec<u8>,
    },
}

/// Looks state, kept in the app state (`Copy` handles).
#[derive(Clone, Copy)]
pub struct LooksStore {
    /// The camera's Looks, kept with the camera's peripheral ID: without a
    /// camera, what the saved camera had (`offline_looks`).
    snapshot: CameraValue<Option<PeripheralId>, LooksSnapshot>,
    read: ReadState,
    error: Signal<Option<LookError>>,
    slot: ChangeSlot<LookWork>,
    filter: Signal<LookFilter>,
    catalog: Signal<Option<Vec<CatalogItem>>>,
    catalog_error: Signal<Option<String>>,
    catalog_target: Signal<Option<String>>,
    /// The camera model and firmware that the catalog, its error, and the
    /// base gamma are for.
    catalog_for: Stored<Option<(CameraModel, Option<String>)>>,
    adding: Signal<BTreeSet<String>>,
    /// The camera's base gamma, from the catalog: imports fit to it.
    base_gamma: Stored<RefCell<Option<Vec<u16>>>>,
    draft: Signal<Option<ImportDraft>>,
    /// The modal of the Import under way.
    draft_hud: Stored<Option<HudGuard>>,
    /// The order of the camera's Looks that Edit made, sent on Done
    /// (`commit_look_order`): one request for all the moves of a visit.
    order: ReorderDraft<Vec<String>>,
    draft_grf: Stored<RefCell<Option<Vec<u8>>>>,
    /// The file of the draft, kept to convert again with another input.
    draft_source: Stored<RefCell<Option<Vec<u8>>>>,
    /// The sample photo with each Look, as PNG `data:` URIs, by the digest
    /// of the Look's file; `None` when it cannot be made.
    previews: Signal<BTreeMap<String, Option<String>>>,
    /// The previews asked for, so each is made once.
    preview_requests: Stored<RefCell<BTreeSet<String>>>,
    /// Held while a preview reads a Look file from the camera: one read at
    /// a time, so a card of many Looks does not load the camera.
    camera_reads: Stored<std::rc::Rc<futures_util::lock::Mutex<()>>>,
}

impl LooksStore {
    pub fn new() -> Self {
        Self {
            snapshot: CameraValue::new(),
            read: ReadState::new(),
            error: signal(None),
            slot: ChangeSlot::new(),
            filter: signal(LookFilter::All),
            catalog: signal(None),
            catalog_error: signal(None),
            catalog_target: signal(None),
            catalog_for: stored(None),
            adding: signal(BTreeSet::new()),
            base_gamma: stored(RefCell::new(None)),
            draft: signal(None),
            draft_hud: stored(None),
            order: ReorderDraft::new(),
            draft_grf: stored(RefCell::new(None)),
            draft_source: stored(RefCell::new(None)),
            previews: signal(BTreeMap::new()),
            preview_requests: stored(RefCell::new(BTreeSet::new())),
            camera_reads: stored(std::rc::Rc::new(futures_util::lock::Mutex::new(()))),
        }
    }
}

impl Default for LooksStore {
    fn default() -> Self {
        Self::new()
    }
}

impl AppState {
    /// The camera's Looks, in the order that Edit made while it is not
    /// sent yet.
    pub fn looks_snapshot(self) -> Option<LooksSnapshot> {
        let order = self.looks.order.get();
        self.looks.snapshot.live().map(|mut snapshot| {
            if let Some(ids) = order {
                snapshot
                    .looks
                    .sort_by_key(|look| ids.iter().position(|id| *id == look.id));
            }
            self.with_catalog_covers(snapshot)
        })
    }

    /// The Looks of the saved camera as the phone last read them, while
    /// no camera is connected.
    pub fn offline_looks(self) -> Option<LooksSnapshot> {
        if self.camera_online() {
            return None;
        }
        let camera = self.remembered()?;
        self.looks.snapshot.kept(&Some(camera.peripheral_id))
    }

    pub fn looks_loading(self) -> bool {
        self.looks.read.loading()
    }

    pub fn looks_error(self) -> Option<LookError> {
        self.looks.error.get()
    }

    /// Why changes are not possible now: an update waits on the camera, as
    /// its update journal says (`camera_journal`).
    pub fn looks_blocked(self) -> Option<LookError> {
        (self.camera_online()
            && matches!(
                self.camera_journal(),
                Some(JournalState::Waiting | JournalState::Confirmed)
            ))
        .then_some(LookError::UpdatePending)
    }

    pub fn look(self, id: &str) -> Option<Look> {
        self.looks_snapshot()
            .and_then(|snapshot| snapshot.get(id).cloned())
    }

    /// What the change under way is about.
    pub fn look_busy(self) -> Option<LookKey> {
        self.looks.slot.busy().map(|(key, _)| key)
    }

    /// `action` is under way on the Look `id`.
    pub fn look_working(self, id: &str, action: LookAction) -> bool {
        self.looks
            .slot
            .working(|(key, a)| *key == LookKey::Look(id.to_owned()) && *a == action)
    }

    /// A change is under way on the Look `id`.
    pub fn look_row_busy(self, id: &str) -> bool {
        self.looks
            .slot
            .working(|(key, _)| *key == LookKey::Look(id.to_owned()))
    }

    /// The list is being read, or its new order saved.
    pub fn looks_refreshing(self) -> bool {
        self.looks.read.loading() || self.looks.slot.working(|(key, _)| *key == LookKey::Order)
    }

    /// Resolves once no Looks change holds the slot.
    pub(super) async fn looks_free(self) {
        self.looks.slot.free().await;
    }

    pub fn looks_filter(self) -> LookFilter {
        self.looks.filter.get()
    }

    pub fn set_looks_filter(self, filter: LookFilter) {
        self.looks.filter.set(filter);
    }

    /// The session's part in the Looks: a connect reads them, a loss keeps
    /// them for the pages without a camera, and a change of the camera, a
    /// tab or page that shows them, or a pull reads them again.
    pub(super) fn looks_on(self, event: SessionEvent) {
        match event {
            SessionEvent::Started => {
                self.reset_looks();
                if let Some(status) = self.status.get() {
                    self.keep_catalog_for(status.camera.model, status.camera.firmware.as_deref());
                }
                // The camera tab shows the Look in use.
                self.refresh_looks();
            }
            SessionEvent::Ended => self.reset_looks(),
            // They also show whether a software request blocks them. A
            // change that the app itself makes reads them when it ends.
            SessionEvent::Changed(_)
                if self.looks_snapshot().is_some() && self.look_busy().is_none() =>
            {
                self.refresh_looks()
            }
            SessionEvent::Shown(Surface::Looks)
            | SessionEvent::Pulled(Surface::Looks | Surface::Camera) => self.refresh_looks(),
            // Recipes and modules show the Looks they use.
            SessionEvent::Shown(Surface::Recipes | Surface::Modules)
                if self.looks_snapshot().is_none() =>
            {
                self.refresh_looks()
            }
            SessionEvent::Shown(Surface::Share) => {
                self.refresh_looks();
                self.load_catalog();
            }
            _ => {}
        }
    }

    /// Read the camera's Looks, and its update journal, which says whether
    /// they can change.
    pub fn refresh_looks(self) {
        if !self.camera_online() {
            return;
        }
        if !self.looks_available() {
            self.looks.error.set(None);
            return;
        }
        let api = self.api();
        let read = async move {
            let looks = api.looks().await;
            let journal = api.update_snapshot().await.map(|s| s.state);
            (looks, journal)
        };
        self.read_in_session(
            self.looks.read,
            self.looks.slot,
            read,
            move |(result, journal), fresh| {
                // An update under way follows the journal itself.
                if let Ok(journal) = journal
                    && !self.update_running()
                {
                    self.note_journal(journal);
                }
                // A change made during the read has a newer list. A change
                // that runs reads when it ends; one that ended may have found
                // this read running, so read again.
                if !fresh {
                    if !self.looks.slot.is_busy() {
                        self.refresh_looks();
                    }
                    return;
                }
                match result {
                    Ok(Fetched {
                        value: snapshot,
                        body,
                    }) => {
                        self.looks.snapshot.set(self.session_camera(), snapshot);
                        self.looks.error.set(None);
                        self.save_snapshot(Kind::Looks, &body);
                        // Covers for Looks that the camera sends without one.
                        self.run(async move { self.ensure_catalog().await });
                    }
                    Err(error) => {
                        log::warn!("Could not read Looks: {error:?}");
                        self.looks.error.set(Some(error));
                    }
                }
            },
        );
    }

    async fn source_bytes(self, source: &Source) -> Option<Vec<u8>> {
        match source {
            Source::Camera { id } => {
                let hash = self.look(id).map(|look| look.content_hash)?;
                let reads = self.looks.camera_reads.with(|r| r.clone());
                let _one_at_a_time = reads.lock().await;
                self.api().look_content(id, &hash).await.ok()
            }
            Source::Phone { grf } => Some(grf.clone()),
            Source::Catalog { look } => {
                let target = self.looks.catalog_target.get()?;
                self.api().catalog_file(&target, look).await.ok()
            }
        }
    }

    /// Apply one change on the camera, and read the Looks again, also after
    /// a failure. While another change runs, this one is refused and
    /// `settle` hears so.
    pub(super) fn change(
        self,
        key: LookKey,
        action: LookAction,
        change: LookChange,
        settle: impl FnOnce(AppState, bool) + 'static,
    ) {
        self.run(async move {
            self.look_change(key, action, change, settle).await;
        });
    }

    /// [`Self::change`], awaited: whether the camera made it. A failure
    /// shows its alert.
    pub(super) async fn look_change(
        self,
        key: LookKey,
        action: LookAction,
        change: LookChange,
        settle: impl FnOnce(AppState, bool),
    ) -> bool {
        let work = (key, action);
        if !self.looks.slot.claim(work.clone()) {
            settle(self, false);
            return false;
        }
        self.send_and_report(work, change, settle).await
    }

    /// Run a change that holds the slot, and give the slot back.
    fn run_change(
        self,
        work: LookWork,
        change: LookChange,
        settle: impl FnOnce(AppState, bool) + 'static,
    ) {
        self.run(async move {
            self.send_and_report(work, change, settle).await;
        });
    }

    async fn send_and_report(
        self,
        work: LookWork,
        change: LookChange,
        settle: impl FnOnce(AppState, bool),
    ) -> bool {
        match self.send_change(work, change, settle).await {
            Some(Ok(())) => true,
            Some(Err(error)) => {
                self.change_failed(Alert::Look(error));
                false
            }
            None => false,
        }
    }

    /// Send a change that holds the slot `work`. One update then gives the
    /// slot back, reads the Looks again, and runs `settle` with whether the
    /// change was made. `None`: the change did not run in this session, as
    /// its end reset the slot, and has nothing to report; `settle` hears
    /// `false`.
    async fn send_change(
        self,
        work: LookWork,
        change: LookChange,
        settle: impl FnOnce(AppState, bool),
    ) -> Option<Result<(), LookError>> {
        let holds = self.looks.slot.holds(&work);
        let Some(snapshot) = self.looks.snapshot.live().filter(|_| holds) else {
            self.looks.slot.release_if(&work);
            settle(self, false);
            return None;
        };
        self.looks.slot.mark();
        let answer = self
            .within_session(self.api().change_look(&snapshot.boot_id, change))
            .await;
        // An answer from an earlier session: the new one has its own slot
        // and Looks.
        let Some(result) = answer else {
            settle(self, false);
            return None;
        };
        let ok = result.is_ok();
        // A read that ran while the camera made the change is older too.
        self.looks.slot.mark();
        // One update: the slot is free when the result shows.
        batch(|| {
            self.looks.slot.release_if(&work);
            self.refresh_looks();
            settle(self, ok);
        });
        Some(result)
    }

    /// Make `change`, which another flow (a recipe, a share) needs first, in
    /// the Looks slot as `(key, action)`, so that the Looks pages show it.
    /// Refused with `Busy` while another Looks change runs.
    pub(crate) async fn look_change_for(
        self,
        key: LookKey,
        action: LookAction,
        change: LookChange,
    ) -> Result<(), LookError> {
        let work = (key, action);
        if !self.looks.slot.claim(work.clone()) {
            return Err(LookError::Busy);
        }
        self.send_change(work, change, |_, _| {})
            .await
            .unwrap_or(Err(LookError::ConnectionLost))
    }

    pub fn set_look_enabled(self, id: String, enabled: bool) {
        let key_id = id.clone();
        self.change(
            LookKey::Look(id.clone()),
            LookAction::Toggle,
            LookChange::Enabled { id, enabled },
            // The switch keeps the new value while the list is read again,
            // instead of moving back until it arrives.
            move |app, ok| {
                if ok {
                    app.looks.snapshot.update_live(|snapshot| {
                        if let Some(look) = snapshot.looks.iter_mut().find(|look| look.id == key_id)
                        {
                            look.enabled = enabled;
                        }
                    });
                }
            },
        );
    }

    /// Make a Look the camera's Film Look. The Look shows as In Use while
    /// the list is read again, and a notice says so; there is no Undo.
    pub fn apply_look(self, id: String) {
        let key_id = id.clone();
        let name = self.look(&id).map(|look| look.name).unwrap_or_default();
        self.change(
            LookKey::Look(id.clone()),
            LookAction::Apply,
            LookChange::Apply { id },
            move |app, ok| {
                if ok {
                    app.notify(Notice::LookApplied { name });
                    app.looks.snapshot.update_live(|snapshot| {
                        for look in &mut snapshot.looks {
                            look.selected = look.id == key_id;
                        }
                    });
                }
            },
        );
    }

    pub fn rename_look(self, id: String, name: String) {
        let name = name.trim().to_owned();
        if !valid_name(&name) {
            self.alert(Alert::Look(LookError::InvalidName));
            return;
        }
        let (key_id, new_name) = (id.clone(), name.clone());
        self.change(
            LookKey::Look(id.clone()),
            LookAction::Rename,
            LookChange::Rename { id, name },
            // The page shows the new name while the list is read again,
            // instead of the old one until it arrives.
            move |app, ok| {
                if ok {
                    app.looks.snapshot.update_live(|snapshot| {
                        if let Some(look) = snapshot.looks.iter_mut().find(|l| l.id == key_id) {
                            look.name = new_name;
                        }
                    });
                    app.clear_name_draft();
                    app.pop_to(Tab::Looks, 1);
                }
            },
        );
    }

    /// Give a Look another cover: its file with the icon of `cover`, under
    /// the same ID. The camera shows it after it starts again.
    pub fn save_look_cover(self, id: String, cover: Cover) {
        self.write_cover(id, cover, LookAction::Cover);
    }

    /// Give a Look its default cover.
    pub fn restore_look_cover(self, id: String, cover: Cover) {
        self.write_cover(id, cover, LookAction::DefaultCover);
    }

    fn write_cover(self, id: String, cover: Cover, action: LookAction) {
        let Some(look) = self.look(&id) else {
            return;
        };
        if look.shown_cover() == cover {
            self.close_cover(&id);
            return;
        }
        let work = (LookKey::Look(id.clone()), action);
        if !cover.fits() || !self.looks.slot.claim(work.clone()) {
            return;
        }
        self.run(async move {
            let Some(grf) = self.source_bytes(&Source::Camera { id: id.clone() }).await else {
                self.looks.slot.release_if(&work);
                self.change_failed(Alert::Look(LookError::ConnectionLost));
                return;
            };
            let grf = match look_media::with_cover(&grf, &cover) {
                Ok(grf) => grf,
                Err(error) => {
                    self.looks.slot.release_if(&work);
                    self.change_failed(Alert::Look(LookError::Service(error.to_string())));
                    return;
                }
            };
            let page_id = id.clone();
            self.run_change(
                work,
                LookChange::Content {
                    id,
                    grf,
                    cover: Some(cover),
                },
                move |app, ok| {
                    if ok {
                        app.close_cover(&page_id);
                    }
                },
            );
        });
    }

    /// Close the cover page of a Look. The page opens from the Look's page
    /// or from the list, so its depth differs.
    fn close_cover(self, id: &str) {
        let page = Some(Route::LookCover(id.to_owned()));
        if let Some(depth) =
            (0..super::MAX_DEPTH).find(|depth| self.route_at(Tab::Looks, *depth) == page)
        {
            self.pop_to(Tab::Looks, depth);
        }
    }

    /// Delete a Look and go back to the Looks tab.
    pub fn delete_look(self, id: String, active_off: bool) {
        self.remove_look(id, active_off, true);
    }

    /// Move a Look to the card only (`to_card`), or back to the camera, and
    /// stay on its page. `active_off` switches the camera to Off when the
    /// Look is in use.
    pub fn move_look(self, id: String, to_card: bool, active_off: bool) {
        self.change(
            LookKey::Look(id.clone()),
            LookAction::Move,
            LookChange::Place {
                id,
                to_card,
                active_off,
            },
            |_, _| {},
        );
    }

    /// What deleting `look` takes, with whether the phone keeps a copy.
    pub fn look_removal(self, look: &Look) -> crate::domain::looks::Removal {
        look.removal(self.phone_item_of_look(look).is_some())
    }

    /// Save a copy of the imported Look `id` on the phone, then delete it
    /// from the camera (`active_off` as `delete_look`).
    pub fn save_then_delete_look(self, id: String, active_off: bool) {
        let delete = id.clone();
        self.save_camera_look_then(id, move |app| app.delete_look(delete, active_off));
    }

    /// Take back an official Look just added on the Add page, which stays.
    pub fn take_back_look(self, id: String) {
        self.remove_look(id, false, false);
    }

    fn remove_look(self, id: String, active_off: bool, close: bool) {
        let action = if close {
            LookAction::Delete
        } else {
            LookAction::TakeBack
        };
        self.change(
            LookKey::Look(id.clone()),
            action,
            LookChange::Delete { id, active_off },
            move |app, ok| {
                if ok && close {
                    app.pop_to(Tab::Looks, 0);
                }
            },
        );
    }

    /// Move the shown Look at `from` to `to`, both counted among the shown
    /// Looks. The list shows the new order at once; the camera gets it on
    /// Done (`commit_look_order`).
    pub fn move_shown_look(self, from: usize, to: usize) {
        let Some(snapshot) = self.looks_snapshot() else {
            return;
        };
        if from == to {
            return;
        }
        let ids = crate::domain::looks::move_shown(
            snapshot
                .looks
                .iter()
                .map(|look| (look.id.as_str(), look.enabled)),
            from,
            to,
        );
        self.looks.order.set(ids);
    }

    /// Done in Edit: send the order that Edit made, once, when it differs
    /// from the camera's, after a change under way. A refused order leaves
    /// the camera's. Whether an order went to the camera.
    pub(super) async fn commit_look_order(self) -> bool {
        self.looks
            .order
            .commit(self.looks.slot, move |ids| async move {
                let Some(snapshot) = self.looks.snapshot.live() else {
                    return false;
                };
                let saved: Vec<String> =
                    snapshot.looks.iter().map(|look| look.id.clone()).collect();
                if saved == ids {
                    return false;
                }
                let session = self.session();
                let sort = move |app: AppState, order: &[String]| {
                    app.looks.snapshot.update_live(|snapshot| {
                        snapshot
                            .looks
                            .sort_by_key(|look| order.iter().position(|id| *id == look.id));
                    });
                };
                // The list keeps the new order while the camera takes it.
                sort(self, &ids);
                self.look_change(
                    LookKey::Order,
                    LookAction::Order,
                    LookChange::Order(ids),
                    move |app, ok| {
                        // The camera kept its order, also when it cannot be
                        // read now. A new session read the Looks of its own.
                        if !ok && app.in_session(session) {
                            sort(app, &saved);
                        }
                    },
                )
                .await;
                true
            })
            .await
    }

    /// Done sent the order, and the camera has not answered yet.
    pub(super) fn look_order_saving(self) -> bool {
        self.looks.order.saving()
    }

    /// The Looks of the saved camera `camera` as the phone saved them, at
    /// start (`AppState::load_phone`).
    pub(crate) fn restore_offline_looks(self, camera: PeripheralId, snapshot: LooksSnapshot) {
        self.looks.snapshot.restore(Some(camera), snapshot);
    }

    /// A session started or ended: what it read stays for the pages without
    /// a camera, and nothing it asked for reports back.
    fn reset_looks(self) {
        let store = self.looks;
        store.snapshot.end_session();
        store.order.discard();
        store.error.set(None);
        store.slot.reset();
        store.read.reset();
    }
}

/// Demo screens (`dev::screens`).
#[cfg(demo)]
impl AppState {
    pub(crate) fn seed_looks_failed(self) {
        self.looks.snapshot.end_session();
        self.looks.read.reset();
        self.looks.error.set(Some(LookError::ConnectionLost));
    }
}
