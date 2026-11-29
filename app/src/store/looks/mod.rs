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

use super::{Alert, AppState, Route, Tab};
use crate::camera_api::Fetched;
use crate::domain::{
    CameraModel, CatalogLook, ConnectionState, JournalState, Look, LookError, LookFilter,
    LooksSnapshot, camera_snapshot::Kind, look_media, looks::LookChange, valid_name,
};

pub use catalog::CatalogItem;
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

/// The key of the Look (or `order`) being changed, and how.
type LookWork = (String, LookAction);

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
    snapshot: Signal<Option<LooksSnapshot>>,
    /// The Looks read before the camera went away, and the camera's
    /// peripheral ID: the tab shows them read-only until it is back.
    offline: Signal<Option<(String, LooksSnapshot)>>,
    loading: Signal<bool>,
    error: Signal<Option<LookError>>,
    /// The change under way.
    busy: Signal<Option<LookWork>>,
    /// Counts the starts and ends of changes, so a read that ran across one
    /// does not undo it.
    changes: Stored<u64>,
    filter: Signal<LookFilter>,
    catalog: Signal<Option<Vec<CatalogItem>>>,
    catalog_error: Signal<Option<String>>,
    catalog_target: Signal<Option<String>>,
    /// The camera model and firmware that the catalog, its error, and the
    /// base gamma are for.
    catalog_for: Stored<Option<(CameraModel, String)>>,
    adding: Signal<BTreeSet<String>>,
    /// The camera's base gamma, from the catalog: imports fit to it.
    base_gamma: Stored<RefCell<Option<Vec<u16>>>>,
    draft: Signal<Option<ImportDraft>>,
    /// The order of the camera's Looks that Edit made, sent on Done
    /// (`commit_look_order`): one request for all the moves of a visit.
    order: Signal<Option<Vec<String>>>,
    /// Done sent the order, and the camera has not answered yet.
    order_saving: Signal<bool>,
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

/// How often an order made in Edit checks whether the change before it
/// ended.
const ORDER_WAIT: std::time::Duration = std::time::Duration::from_millis(100);

impl LooksStore {
    pub fn new() -> Self {
        Self {
            snapshot: signal(None),
            offline: signal(None),
            loading: signal(false),
            error: signal(None),
            busy: signal(None),
            changes: stored(0),
            filter: signal(LookFilter::All),
            catalog: signal(None),
            catalog_error: signal(None),
            catalog_target: signal(None),
            catalog_for: stored(None),
            adding: signal(BTreeSet::new()),
            base_gamma: stored(RefCell::new(None)),
            draft: signal(None),
            order: signal(None),
            order_saving: signal(false),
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

/// Run `work` on a worker thread and await its result.
pub(crate) async fn off_thread<T: Send + 'static>(
    work: impl FnOnce() -> T + Send + 'static,
) -> Option<T> {
    let (tx, rx) = async_channel::bounded(1);
    std::thread::spawn(move || {
        let _ = tx.send_blocking(work());
    });
    rx.recv().await.ok()
}

impl AppState {
    fn looks_store(self) -> LooksStore {
        self.looks
    }

    /// The camera's Looks, in the order that Edit made while it is not
    /// sent yet.
    pub fn looks_snapshot(self) -> Option<LooksSnapshot> {
        let order = self.looks.order.get();
        self.looks.snapshot.get().map(|mut snapshot| {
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
        self.looks
            .offline
            .get()
            .filter(|(id, _)| id.eq_ignore_ascii_case(&camera.peripheral_id))
            .map(|(_, snapshot)| snapshot)
    }

    pub fn looks_loading(self) -> bool {
        self.looks.loading.get()
    }

    pub fn looks_error(self) -> Option<LookError> {
        self.looks.error.get()
    }

    /// Why changes are not possible now: an update waits on the camera, as
    /// its update journal says (`camera_journal`).
    pub fn looks_blocked(self) -> Option<LookError> {
        (self.connected()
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

    pub fn look_busy(self) -> Option<String> {
        self.looks.busy.get().map(|(key, _)| key)
    }

    /// `action` is under way on the Look (or group) `key`.
    pub fn look_working(self, key: &str, action: LookAction) -> bool {
        self.looks
            .busy
            .with(|busy| matches!(busy, Some((k, a)) if k == key && *a == action))
    }

    /// A change is under way on the Look `key`.
    pub fn look_row_busy(self, key: &str) -> bool {
        self.looks
            .busy
            .with(|busy| matches!(busy, Some((k, _)) if k == key))
    }

    /// The list is being read, or its new order saved.
    pub fn looks_refreshing(self) -> bool {
        self.looks.loading.get() || self.look_row_busy("order")
    }

    /// Take the one change slot, unless a change holds it.
    fn claim_look(self, key: &str, action: LookAction) -> bool {
        if self.looks.busy.with(Option::is_some) {
            return false;
        }
        self.looks.busy.set(Some((key.to_owned(), action)));
        true
    }

    /// Give the slot back. A link loss may have given it to a newer change.
    fn release_look(self, work: &LookWork) {
        if self.looks.busy.with(|busy| busy.as_ref() == Some(work)) {
            self.looks.busy.set(None);
        }
    }

    pub fn looks_filter(self) -> LookFilter {
        self.looks.filter.get()
    }

    pub fn set_looks_filter(self, filter: LookFilter) {
        self.looks.filter.set(filter);
    }

    fn connected(self) -> bool {
        self.status
            .get()
            .is_some_and(|s| s.camera.connection == ConnectionState::Connected)
    }

    /// The Looks tab became visible: read the camera's Looks.
    pub fn open_looks(self) {
        if self.connected() && !self.looks.loading.get() {
            self.refresh_looks();
        }
    }

    /// Read the camera's Looks, and its update journal, which says whether
    /// they can change.
    pub fn refresh_looks(self) {
        if !self.connected() {
            return;
        }
        if !self.looks_available() {
            self.looks.error.set(None);
            return;
        }
        if self.looks.loading.get() {
            return;
        }
        let generation = self.connect_generation.get();
        let changes = self.looks.changes.with(|count| *count);
        self.looks.loading.set(true);
        let api = self.api();
        self.run(async move {
            let result = api.looks().await;
            let journal = api.update_snapshot().await.map(|s| s.state);
            if self.connect_generation.get() != generation {
                return;
            }
            self.looks.loading.set(false);
            // An update under way follows the journal itself.
            if let Ok(journal) = journal
                && !self.update_running()
            {
                self.note_journal(journal);
            }
            // A change made during the read has a newer list. A change that
            // runs reads when it ends; one that ended may have found this
            // read running, so read again.
            if self.looks.changes.with(|count| *count) != changes
                || self.looks.busy.with(Option::is_some)
            {
                if self.looks.busy.with(Option::is_none) {
                    self.refresh_looks();
                }
                return;
            }
            match result {
                Ok(Fetched {
                    value: snapshot,
                    body,
                }) => {
                    self.looks.snapshot.set(Some(snapshot));
                    self.looks.error.set(None);
                    self.save_snapshot(Kind::Looks, &body);
                    // Covers for Looks that the camera sends without one.
                    self.ensure_catalog().await;
                }
                Err(error) => {
                    log::warn!("Could not read Looks: {error:?}");
                    self.looks.error.set(Some(error));
                }
            }
        });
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

    /// Report a failed change: an alert, or for a lost link a notice.
    pub fn alert_look_error(self, error: LookError) {
        // A change that the lost link cut off: a notice, and the tab shows
        // the camera as not connected once the link reports it.
        if error == LookError::ConnectionLost {
            self.clear_name_draft();
            self.announce_lost_change();
            self.pop_to(crate::store::Tab::Looks, 0);
            return;
        }
        // An update that waits: the Looks read after every change reads the
        // journal, which blocks the controls.
        self.alert(Alert::Look(error));
    }

    /// Apply one change on the camera, and read the Looks again, also after
    /// a failure. While another change runs, this one is refused and
    /// `settle` hears so.
    pub(super) fn change(
        self,
        key: String,
        action: LookAction,
        change: LookChange,
        settle: impl FnOnce(AppState, bool) + 'static,
    ) {
        if !self.claim_look(&key, action) {
            settle(self, false);
            return;
        }
        self.run_change((key, action), change, settle);
    }

    /// Run a change that holds the slot, and give the slot back.
    fn run_change(
        self,
        work: LookWork,
        change: LookChange,
        settle: impl FnOnce(AppState, bool) + 'static,
    ) {
        self.run(async move {
            if let Some(Err(error)) = self.send_change(work, change, settle).await {
                self.alert_look_error(error);
            }
        });
    }

    /// Send a change that holds the slot `work`. One update then gives the
    /// slot back, reads the Looks again, and runs `settle` with whether the
    /// change was made. `None`: the change did not run in this connection,
    /// as a lost link reset its slot, and has nothing to report; `settle`
    /// hears `false`.
    async fn send_change(
        self,
        work: LookWork,
        change: LookChange,
        settle: impl FnOnce(AppState, bool),
    ) -> Option<Result<(), LookError>> {
        let holds = self.looks.busy.with(|busy| busy.as_ref() == Some(&work));
        let Some(snapshot) = self.looks.snapshot.get().filter(|_| holds) else {
            self.release_look(&work);
            settle(self, false);
            return None;
        };
        let generation = self.connect_generation.get();
        self.looks.changes.with(|count| *count += 1);
        let result = self.api().change_look(&snapshot.boot_id, change).await;
        // An answer from before a reconnect: the new connection has its own
        // slot and Looks.
        if self.connect_generation.get() != generation {
            settle(self, false);
            return None;
        }
        let ok = result.is_ok();
        // A read that ran while the camera made the change is older too.
        self.looks.changes.with(|count| *count += 1);
        // One update: the slot is free when the result shows.
        batch(|| {
            self.release_look(&work);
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
        key: String,
        action: LookAction,
        change: LookChange,
    ) -> Result<(), LookError> {
        if !self.claim_look(&key, action) {
            return Err(LookError::Busy);
        }
        self.send_change((key, action), change, |_, _| {})
            .await
            .unwrap_or(Err(LookError::ConnectionLost))
    }

    pub fn set_look_enabled(self, id: String, enabled: bool) {
        let key_id = id.clone();
        self.change(
            id.clone(),
            LookAction::Toggle,
            LookChange::Enabled { id, enabled },
            // The switch keeps the new value while the list is read again,
            // instead of moving back until it arrives.
            move |app, ok| {
                if ok {
                    app.looks.snapshot.update(|snapshot| {
                        if let Some(look) = snapshot
                            .as_mut()
                            .and_then(|s| s.looks.iter_mut().find(|look| look.id == key_id))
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
            id.clone(),
            LookAction::Apply,
            LookChange::Apply { id },
            move |app, ok| {
                if ok {
                    app.show_toast(crate::strings::tr("looks.applied", &[("name", &name)]));
                    app.looks.snapshot.update(|snapshot| {
                        if let Some(snapshot) = snapshot.as_mut() {
                            for look in &mut snapshot.looks {
                                look.selected = look.id == key_id;
                            }
                        }
                    });
                }
            },
        );
    }

    pub fn rename_look(self, id: String, name: String) {
        let name = name.trim().to_owned();
        if !valid_name(&name) {
            self.alert_look_error(LookError::InvalidName);
            return;
        }
        self.change(
            id.clone(),
            LookAction::Rename,
            LookChange::Rename { id, name },
            move |app, ok| {
                if ok {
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
        if !cover.fits() || !self.claim_look(&id, action) {
            return;
        }
        let work = (id.clone(), action);
        self.run(async move {
            let Some(grf) = self.source_bytes(&Source::Camera { id: id.clone() }).await else {
                self.release_look(&work);
                self.alert_look_error(LookError::ConnectionLost);
                return;
            };
            let grf = match look_media::with_cover(&grf, &cover) {
                Ok(grf) => grf,
                Err(error) => {
                    self.release_look(&work);
                    self.alert_look_error(LookError::Service(error.to_string()));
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
            id.clone(),
            LookAction::Move,
            LookChange::Place {
                id,
                to_card,
                active_off,
            },
            |_, _| {},
        );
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
            id.clone(),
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
        self.looks.order.set(Some(ids));
    }

    /// Done in Edit: send the order that Edit made, once, when it differs
    /// from the camera's. A refused order leaves the camera's. `done` runs
    /// when the camera answered, with whether an order went to it.
    pub fn commit_look_order(self, done: impl FnOnce(bool) + 'static) {
        self.commit_look_order_then(Box::new(done));
    }

    /// Done sent the order, and the camera has not answered yet.
    pub fn look_order_saving(self) -> bool {
        self.looks.order_saving.get()
    }

    fn commit_look_order_then(self, done: Box<dyn FnOnce(bool)>) {
        let Some(ids) = self.looks.order.get() else {
            done(false);
            return;
        };
        self.looks.order_saving.set(true);
        // Done may come while another change runs: the order goes after
        // it, and the list keeps showing it meanwhile.
        if self.looks.busy.with(Option::is_some) {
            self.run(async move {
                while self.looks.busy.with(Option::is_some) {
                    timer(ORDER_WAIT).await;
                }
                self.commit_look_order_then(done);
            });
            return;
        }
        self.looks.order.set(None);
        let generation = self.connect_generation.get();
        let finish = move |app: AppState, sent: bool| {
            app.looks.order_saving.set(false);
            done(sent);
        };
        let Some(snapshot) = self.looks.snapshot.get() else {
            finish(self, false);
            return;
        };
        let saved: Vec<String> = snapshot.looks.iter().map(|look| look.id.clone()).collect();
        if saved == ids {
            finish(self, false);
            return;
        }
        let sort = move |app: AppState, order: &[String]| {
            app.looks.snapshot.update(|snapshot| {
                if let Some(snapshot) = snapshot {
                    snapshot
                        .looks
                        .sort_by_key(|look| order.iter().position(|id| *id == look.id));
                }
            });
        };
        // The list keeps the new order while the camera takes it.
        sort(self, &ids);
        self.change(
            "order".into(),
            LookAction::Order,
            LookChange::Order(ids),
            move |app, ok| {
                // The camera kept its order, also when it cannot be read now.
                // A reconnect read the Looks of its own.
                if !ok && app.connect_generation.get() == generation {
                    sort(app, &saved);
                }
                finish(app, true);
            },
        );
    }

    /// The Looks of the saved camera `camera` as the phone saved them, at
    /// start (`AppState::load_phone`).
    pub(crate) fn restore_offline_looks(self, camera: String, snapshot: LooksSnapshot) {
        if self.looks.offline.with(Option::is_none) {
            self.looks.offline.set(Some((camera, snapshot)));
        }
    }

    /// Clear Looks state when the camera changes or disconnects.
    pub(crate) fn reset_looks(self) {
        let store = self.looks_store();
        if let (Some(snapshot), Some(camera)) = (store.snapshot.get(), self.remembered()) {
            store.offline.set(Some((camera.peripheral_id, snapshot)));
        }
        store.snapshot.set(None);
        store.order.set(None);
        store.order_saving.set(false);
        store.error.set(None);
        store.busy.set(None);
        // A read that the lost link cut off never reports back.
        store.loading.set(false);
        self.reset_recipe_read();
        self.reset_module_read();
    }
}

/// Demo screens (`dev::screens`).
#[cfg(demo)]
impl AppState {
    pub(crate) fn seed_looks_failed(self) {
        self.looks.snapshot.set(None);
        self.looks.loading.set(false);
        self.looks.error.set(Some(LookError::ConnectionLost));
    }
}
