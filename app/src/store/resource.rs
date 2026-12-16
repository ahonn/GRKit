//! The parts that the camera resources of a session share (Film Looks,
//! recipes, modules): one change at a time (`ChangeSlot`), reads that a
//! change overtakes (`ReadState`), the order that Edit makes and Done sends
//! (`ReorderDraft`), and a value kept with the camera it came from
//! (`CameraValue`). Each resource supplies its own fetch, change and settle;
//! `AppState::read_in_session` reads it and `AppState::send_in_session`
//! sends a change.

use futures_channel::oneshot;
use nsh_core::prelude::*;

/// The one change at a time of a resource. `W` says what the change is
/// about, so that only its own control shows it.
pub(crate) struct ChangeSlot<W: 'static> {
    busy: Signal<Option<W>>,
    /// Tasks that wait for the slot to be free (`free`).
    waiters: Stored<Vec<oneshot::Sender<()>>>,
    /// Counts the starts and ends of changes, so that a read that ran
    /// across one does not undo it (`ReadState`).
    marks: Stored<u64>,
}

impl<W> Clone for ChangeSlot<W> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<W> Copy for ChangeSlot<W> {}

impl<W: Clone + PartialEq + 'static> ChangeSlot<W> {
    pub fn new() -> Self {
        Self {
            busy: signal(None),
            waiters: stored(Vec::new()),
            marks: stored(0),
        }
    }

    /// The change under way.
    pub fn busy(self) -> Option<W> {
        self.busy.get()
    }

    pub fn is_busy(self) -> bool {
        self.busy.with(Option::is_some)
    }

    /// The change under way matches `of`.
    pub fn working(self, of: impl FnOnce(&W) -> bool) -> bool {
        self.busy.with(|busy| busy.as_ref().is_some_and(of))
    }

    /// Take the slot for `work`, unless a change holds it. The slot knows a
    /// claim by its value only: a task that awaits anything but
    /// `send_in_session` between its claim and its send awaits it
    /// `within_session`, as a newer session can hold an equal claim.
    pub fn claim(self, work: W) -> bool {
        if self.is_busy() {
            return false;
        }
        self.busy.set(Some(work));
        true
    }

    /// `work` still holds the slot: the session's end has not freed it.
    pub fn holds(self, work: &W) -> bool {
        self.busy.with(|busy| busy.as_ref() == Some(work))
    }

    /// Give the slot back, when `work` still holds it: the end of a session
    /// may have given it to a newer change.
    pub fn release_if(self, work: &W) {
        if self.holds(work) {
            self.busy.set(None);
            self.wake();
        }
    }

    /// Free the slot, whatever holds it (the session ended).
    pub fn reset(self) {
        self.busy.set(None);
        self.wake();
    }

    /// Resolves once no change holds the slot: a change that comes during
    /// another queues behind it.
    pub async fn free(self) {
        while self.is_busy() {
            let (tx, rx) = oneshot::channel();
            self.waiters.with(|waiters| waiters.push(tx));
            let _ = rx.await;
        }
    }

    /// A change started or ended: a read across it is stale.
    pub fn mark(self) {
        self.marks.with(|marks| *marks += 1);
    }

    /// Where the changes are now, for a read that starts.
    pub fn stamp(self) -> Stamp {
        Stamp(self.marks.with(|marks| *marks))
    }

    /// A change ran since `stamp`, or holds the slot: an answer read across
    /// it is older than the change.
    pub fn overtook(self, stamp: Stamp) -> bool {
        self.stamp().0 != stamp.0 || self.is_busy()
    }

    /// Lists get a newer snapshot or a refresh from an active writer.
    /// If the write already ended, its own refresh may have met the old read.
    pub fn accept_read(self, fresh: bool, refresh: impl FnOnce()) -> bool {
        if !fresh && !self.is_busy() {
            refresh();
        }
        fresh
    }

    fn wake(self) {
        for waiter in self.waiters.with(std::mem::take) {
            let _ = waiter.send(());
        }
    }
}

/// The changes of a slot when a read started (`ChangeSlot::stamp`).
#[derive(Clone, Copy, Debug)]
pub(crate) struct Stamp(u64);

/// The read of a resource: one at a time, and whether a change overtook
/// it.
#[derive(Clone, Copy)]
pub(crate) struct ReadState {
    loading: Signal<bool>,
    /// Counts the reads, so that a read the session's end gave up does not
    /// end a newer one.
    reads: Stored<u64>,
    /// The camera said that the resource changed while a read ran: the
    /// read's answer may be from before the change (`changed`).
    stale: Stored<bool>,
}

/// A read under way: what it started from.
#[derive(Clone, Copy, Debug)]
pub(crate) struct ReadTicket {
    read: u64,
    stamp: Stamp,
}

impl ReadState {
    pub fn new() -> Self {
        Self {
            loading: signal(false),
            reads: stored(0),
            stale: stored(false),
        }
    }

    pub fn loading(self) -> bool {
        self.loading.get()
    }

    /// Start a read, unless one runs.
    pub fn begin<W: Clone + PartialEq>(self, slot: ChangeSlot<W>) -> Option<ReadTicket> {
        let ticket = self.begin_aside(slot)?;
        self.loading.set(true);
        Some(ticket)
    }

    /// Start a read that the page does not wait for: it does not show as
    /// `loading`. Not while a read runs.
    pub fn begin_aside<W: Clone + PartialEq>(self, slot: ChangeSlot<W>) -> Option<ReadTicket> {
        if self.loading.get() {
            return None;
        }
        let read = self.reads.with(|reads| {
            *reads += 1;
            *reads
        });
        self.stale.with(|stale| *stale = false);
        Some(ReadTicket {
            read,
            stamp: slot.stamp(),
        })
    }

    /// The read of `ticket` answered. Whether its answer is fresh: the
    /// camera did not say that the resource changed during the read, no
    /// change ran across it, and none holds the slot. An answer that is not
    /// fresh is read again, unless a change runs: the change reads when it
    /// ends.
    pub fn end<W: Clone + PartialEq>(self, ticket: ReadTicket, slot: ChangeSlot<W>) -> bool {
        let latest = self.latest(ticket);
        self.give_up(ticket);
        latest && !self.stale.with(std::mem::take) && !slot.overtook(ticket.stamp)
    }

    /// The read of `ticket` from `begin_aside` answered. Whether its answer
    /// is fresh: no read started after it, and no change ran across it or
    /// holds the slot.
    pub fn end_aside<W: Clone + PartialEq>(self, ticket: ReadTicket, slot: ChangeSlot<W>) -> bool {
        self.latest(ticket) && !slot.overtook(ticket.stamp)
    }

    /// The camera said that the resource changed. Whether a read runs: its
    /// answer is then not fresh (`end`), and the resource reads again.
    pub fn changed(self) -> bool {
        let loading = self.loading.get();
        if loading {
            self.stale.with(|stale| *stale = true);
        }
        loading
    }

    /// No read started after the one of `ticket`.
    fn latest(self, ticket: ReadTicket) -> bool {
        self.reads.with(|reads| *reads == ticket.read)
    }

    /// The read of `ticket` ends without an answer to use.
    pub fn give_up(self, ticket: ReadTicket) {
        if self.latest(ticket) {
            self.loading.set(false);
        }
    }

    /// The session ended: a read under way never reports back.
    pub fn reset(self) {
        self.reads.with(|reads| *reads += 1);
        self.stale.with(|stale| *stale = false);
        self.loading.set(false);
    }
}

/// The order that Edit makes, `D`, kept until Done sends it as one change.
pub(crate) struct ReorderDraft<D: 'static> {
    draft: Signal<Option<D>>,
    /// Done sent the draft, and the camera has not answered yet.
    saving: Signal<bool>,
    /// Counts the Dones and the discards, so that a Done that the session's
    /// end dropped does not end the saving of a newer one.
    commits: Stored<u64>,
}

impl<D> Clone for ReorderDraft<D> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<D> Copy for ReorderDraft<D> {}

impl<D: Clone + PartialEq + 'static> ReorderDraft<D> {
    pub fn new() -> Self {
        Self {
            draft: signal(None),
            saving: signal(false),
            commits: stored(0),
        }
    }

    /// The order Edit made, while Done has not sent it.
    pub fn get(self) -> Option<D> {
        self.draft.get()
    }

    /// Keep a move of Edit.
    pub fn set(self, draft: D) {
        self.draft.set(Some(draft));
    }

    pub fn saving(self) -> bool {
        self.saving.get()
    }

    /// Done: wait for the change under way, then `send` the draft. Whether a
    /// change went to the camera; false without a draft, or when the
    /// session's end dropped it meanwhile.
    pub async fn commit<W, F>(self, slot: ChangeSlot<W>, send: impl FnOnce(D) -> F) -> bool
    where
        W: Clone + PartialEq + 'static,
        F: Future<Output = bool>,
    {
        if self.draft.with(Option::is_none) {
            return false;
        }
        let commit = self.next_commit();
        let current = move || self.commits.with(|commits| *commits == commit);
        self.saving.set(true);
        slot.free().await;
        // The session's end dropped this Done while it waited: a draft now
        // is of a newer session.
        let draft = current().then(|| self.draft.replace_with_none()).flatten();
        let sent = match draft {
            Some(draft) => send(draft).await,
            None => false,
        };
        if current() {
            self.saving.set(false);
        }
        sent
    }

    /// Drop the draft: the session ended, or Edit closed unsent.
    pub fn discard(self) {
        self.next_commit();
        self.draft.set(None);
        self.saving.set(false);
    }

    fn next_commit(self) -> u64 {
        self.commits.with(|commits| {
            *commits += 1;
            *commits
        })
    }
}

trait TakeSignal<T> {
    fn replace_with_none(self) -> Option<T>;
}

impl<T: Clone + PartialEq + 'static> TakeSignal<T> for Signal<Option<T>> {
    fn replace_with_none(self) -> Option<T> {
        let value = self.get();
        self.set(None);
        value
    }
}

/// A value read from one camera, `T`, kept with that camera, `K`: an
/// accessor for another camera sees none of it. A session's end keeps it as
/// an earlier session's.
pub(crate) struct CameraValue<K: 'static, T: 'static> {
    slot: Signal<Option<Owned<K, T>>>,
}

#[derive(Clone, PartialEq)]
struct Owned<K, T> {
    owner: K,
    value: T,
    /// Read in this session.
    live: bool,
}

impl<K, T> Clone for CameraValue<K, T> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<K, T> Copy for CameraValue<K, T> {}

impl<K: Clone + PartialEq + 'static, T: Clone + PartialEq + 'static> CameraValue<K, T> {
    pub fn new() -> Self {
        Self { slot: signal(None) }
    }

    /// The value read in this session, from its camera.
    pub fn live(self) -> Option<T> {
        self.slot
            .with(|slot| slot.as_ref().filter(|o| o.live).map(|o| o.value.clone()))
    }

    /// The value of `owner`, from this session or an earlier one.
    pub fn kept(self, owner: &K) -> Option<T> {
        self.kept_with(owner, T::clone)
    }

    /// [`Self::kept`], read in place.
    pub fn kept_with<R>(self, owner: &K, read: impl FnOnce(&T) -> R) -> Option<R> {
        self.slot.with(|slot| {
            slot.as_ref()
                .filter(|o| o.owner == *owner)
                .map(|o| read(&o.value))
        })
    }

    /// `value`, read from `owner` in this session.
    pub fn set(self, owner: K, value: T) {
        self.slot.set(Some(Owned {
            owner,
            value,
            live: true,
        }));
    }

    /// `value` of `owner` from an earlier session (the phone's records), or
    /// none.
    pub fn keep(self, owner: K, value: Option<T>) {
        self.slot.set(value.map(|value| Owned {
            owner,
            value,
            live: false,
        }));
    }

    /// As [`Self::keep`], unless a value is there.
    pub fn restore(self, owner: K, value: T) {
        if self.slot.with(Option::is_none) {
            self.keep(owner, Some(value));
        }
    }

    /// Change the value of this session in place.
    pub fn update_live(self, change: impl FnOnce(&mut T)) {
        self.slot.update(|slot| {
            if let Some(owned) = slot.as_mut().filter(|o| o.live) {
                change(&mut owned.value);
            }
        });
    }

    /// The session ended: the value stays as an earlier session's.
    pub fn end_session(self) {
        if self.slot.with(|slot| slot.as_ref().is_some_and(|o| o.live)) {
            self.slot.update(|slot| {
                if let Some(owned) = slot {
                    owned.live = false;
                }
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use futures_util::FutureExt;
    use nsh_core::element::{Runtime, create_root};

    use super::*;

    /// Run `test` with a reactive graph, as the engine thread has.
    fn reactive(test: impl FnOnce()) {
        let runtime = Runtime::default();
        let _entered = runtime.enter();
        let (owner, ()) = create_root(test);
        owner.dispose();
    }

    #[test]
    fn stale_lists_refresh_only_after_the_writer_releases_the_slot() {
        reactive(|| {
            let slot = ChangeSlot::new();
            let mut reads = 0;
            assert!(slot.accept_read(true, || reads += 1));
            assert!(slot.claim("write"));
            assert!(!slot.accept_read(false, || reads += 1));
            assert_eq!(reads, 0);
            slot.release_if(&"write");
            assert!(!slot.accept_read(false, || reads += 1));
            assert_eq!(reads, 1);
        });
    }

    #[test]
    fn a_change_queues_behind_the_one_that_holds_the_slot() {
        reactive(|| {
            let slot = ChangeSlot::<&str>::new();
            assert!(slot.claim("a"));
            assert!(!slot.claim("b"));
            let mut waiting = Box::pin(slot.free());
            assert!((&mut waiting).now_or_never().is_none());
            // Another change's release leaves the slot to its holder.
            slot.release_if(&"b");
            assert!(slot.holds(&"a"));
            slot.release_if(&"a");
            assert!(waiting.now_or_never().is_some());
            // A session's end frees it whatever holds it.
            assert!(slot.claim("c"));
            slot.reset();
            assert!(!slot.is_busy());
        });
    }

    #[test]
    fn a_read_that_a_change_overtook_is_stale_and_one_read_runs_at_a_time() {
        reactive(|| {
            let slot = ChangeSlot::<&str>::new();
            let read = ReadState::new();
            let ticket = read.begin(slot).unwrap();
            assert!(read.begin(slot).is_none());
            assert!(read.end(ticket, slot));
            assert!(!read.loading());

            let ticket = read.begin(slot).unwrap();
            assert!(slot.claim("a"));
            slot.mark();
            slot.mark();
            slot.release_if(&"a");
            assert!(!read.end(ticket, slot));

            // A read that the session's end gave up does not end a newer one.
            let old = read.begin(slot).unwrap();
            read.reset();
            let new = read.begin(slot).unwrap();
            read.give_up(old);
            assert!(read.loading());
            assert!(read.end(new, slot));

            // A change on the camera during a read: its answer may be older.
            assert!(!read.changed());
            let ticket = read.begin(slot).unwrap();
            assert!(read.changed());
            assert!(!read.end(ticket, slot));
            let ticket = read.begin(slot).unwrap();
            assert!(read.end(ticket, slot));

            // An aside read is not fresh once a newer read started.
            let aside = read.begin_aside(slot).unwrap();
            assert!(!read.loading());
            let page = read.begin(slot).unwrap();
            assert!(read.begin_aside(slot).is_none());
            assert!(read.end(page, slot));
            assert!(!read.end_aside(aside, slot));
        });
    }

    #[test]
    fn done_sends_the_draft_once_after_the_change_under_way() {
        reactive(|| {
            let slot = ChangeSlot::<&str>::new();
            let order = ReorderDraft::<Vec<u32>>::new();
            assert_eq!(
                order.commit(slot, |_| async { true }).now_or_never(),
                Some(false)
            );

            order.set(vec![2, 1]);
            assert!(slot.claim("toggle"));
            let mut done = Box::pin(order.commit(slot, |ids| async move { ids == [2, 1] }));
            assert!((&mut done).now_or_never().is_none());
            assert!(order.saving());
            slot.release_if(&"toggle");
            assert_eq!(done.now_or_never(), Some(true));
            assert!(!order.saving());
            assert_eq!(order.get(), None);

            // The session's end drops a draft that waits.
            order.set(vec![1, 2]);
            assert!(slot.claim("toggle"));
            let mut done = Box::pin(order.commit(slot, |_| async { true }));
            assert!((&mut done).now_or_never().is_none());
            order.discard();
            slot.reset();
            // It still waits as the next session's Done waits too: it takes
            // nothing, and leaves that Done saving.
            order.set(vec![2, 1]);
            assert!(slot.claim("toggle"));
            let mut next = Box::pin(order.commit(slot, |ids| async move { ids == [2, 1] }));
            assert!((&mut next).now_or_never().is_none());
            slot.release_if(&"toggle");
            assert_eq!(done.now_or_never(), Some(false));
            assert!(order.saving());
            assert_eq!(next.now_or_never(), Some(true));
            assert!(!order.saving());
        });
    }

    #[test]
    fn the_modules_page_overtakes_the_home_read_even_if_the_page_finishes_first() {
        reactive(|| {
            let read = ReadState::new();
            let slot = ChangeSlot::<&str>::new();
            let home = read.begin_aside(slot).unwrap();
            assert!(!read.loading());
            let page = read.begin(slot).unwrap();
            assert!(read.begin_aside(slot).is_none());
            assert!(read.end(page, slot));
            assert!(!read.end_aside(home, slot));
            let next = read.begin_aside(slot).unwrap();
            slot.mark();
            assert!(!read.end_aside(next, slot));
        });
    }

    #[test]
    fn the_module_cache_key_includes_both_camera_and_language() {
        reactive(|| {
            let catalog = CameraValue::new();
            catalog.set(("camera-a", "en"), "Grain");
            catalog.end_session();
            assert_eq!(catalog.kept(&("camera-a", "en")), Some("Grain"));
            assert_eq!(catalog.kept(&("camera-b", "en")), None);
            assert_eq!(catalog.kept(&("camera-a", "ja")), None);
        });
    }

    #[test]
    fn a_value_shows_for_its_own_camera_and_as_live_only_in_its_session() {
        reactive(|| {
            let value = CameraValue::<Option<String>, u32>::new();
            let a = Some("a".to_owned());
            let b = Some("b".to_owned());
            value.restore(a.clone(), 1);
            assert_eq!(value.kept(&a), Some(1));
            assert_eq!(value.live(), None);
            value.set(a.clone(), 2);
            value.restore(a.clone(), 3);
            assert_eq!(value.live(), Some(2));
            assert_eq!(value.kept(&b), None);
            value.end_session();
            value.update_live(|v| *v = 4);
            assert_eq!(value.live(), None);
            assert_eq!(value.kept(&a), Some(2));
        });
    }
}
