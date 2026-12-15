//! The camera session: from a connect that reaches the camera to the loss
//! of its link. What happens to the session is a `SessionEvent`, and each
//! part of the store that reads the camera reacts to it in one place
//! (`AppState::session_event`). An answer of the camera is applied only in
//! the session that asked for it (`within_session`, `run_in_session`).
//!
//! # Tasks
//!
//! A store task runs under the app root, so that it outlives the page that
//! starts it: `AppState::run` polls it once at once (a demo camera answers
//! before it returns) and spawns the rest; `AppState::spawn_task` only
//! spawns, for a task that must not run inside its caller (a connect, an
//! update, a picker). A task whose answer belongs to the session awaits it
//! with `within_session`, which drops an answer from an earlier session.
//! Three tasks end by other means, as they do not belong to a session:
//!
//! - the connect, by its `AbortHandle` and the connect generation, which a
//!   cancel or a new attempt moves on (`connect`);
//! - the update, by `UpdateRun::Cancelling`, which it reads between its
//!   steps and which waits for a send in flight (`update`);
//! - an Import of a Look file, by the number of its run in the draft, as
//!   Stop and a closed draft leave the conversion to finish (`looks::import`).
//!
//! The link watch (`liveness`) and the change stream (`changes`) are not
//! tasks of a session: they run for the app's life and follow the connect
//! generation themselves.

use std::future::Future;

use nsh_core::prelude::*;

use super::AppState;
use super::resource::{ChangeSlot, ReadState};
use crate::domain::changes::ChangeKind;

/// What happened to the camera session.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum SessionEvent {
    /// A connect reached a camera: a new session starts. The status already
    /// names it.
    Started,
    /// The link went down: what the session read stays for the pages
    /// without a camera, and nothing it asked for reports back.
    Ended,
    /// The camera says that `kind` changed (`changes`).
    Changed(ChangeKind),
    /// A page or tab that shows the camera became visible.
    Shown(Surface),
    /// A page was pulled down to reload (`pages::page_scroll`).
    Pulled(Surface),
}

/// The pages and tabs that show what the session reads.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PropEnum)]
pub enum Surface {
    /// The camera tab's root.
    Camera,
    Looks,
    Recipes,
    Modules,
    SoftwareUpdate,
    /// The Settings tab and the GRKit Settings pages.
    Settings,
    /// The page of a share that the person opened.
    Share,
}

/// What came of a change sent in the session (`AppState::send_in_session`).
#[derive(Debug, PartialEq, Eq)]
pub(super) enum Sent<R> {
    /// The change has no answer in this session: the session's end cut it
    /// off, and said so.
    Cut,
    /// The camera answered, and the answer was settled.
    Answered(R),
}

/// The session an answer was asked for in: the connect generation (a
/// cancel or a new attempt) and the session's start or end.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Session {
    generation: u64,
    epoch: u64,
}

impl Session {
    pub(super) fn same_epoch(self, other: Self) -> bool {
        self.epoch == other.epoch
    }
}

impl AppState {
    pub(super) fn session(self) -> Session {
        Session {
            generation: self.connect.connect_generation.get(),
            epoch: self.session_epoch.with(|epoch| *epoch),
        }
    }

    pub(super) fn in_session(self, session: Session) -> bool {
        self.session() == session
    }

    /// Await `work`: its output, or `None` when the session it started in
    /// is over.
    pub(super) async fn within_session<T>(self, work: impl Future<Output = T>) -> Option<T> {
        let session = self.session();
        let output = work.await;
        self.in_session(session).then_some(output)
    }

    /// Run `work`, and `apply` its output while the session it started in
    /// lasts.
    pub(super) fn run_in_session<T: 'static>(
        self,
        work: impl Future<Output = T> + 'static,
        apply: impl FnOnce(T) + 'static,
    ) {
        self.run(async move {
            if let Some(output) = self.within_session(work).await {
                apply(output);
            }
        });
    }

    /// Read a resource of the session: one read at a time (`read`), an
    /// answer from an earlier session dropped, and `apply` told whether the
    /// answer is fresh: no change of `slot` ran across it or holds it.
    /// False when a read already runs.
    pub(super) fn read_in_session<W: Clone + PartialEq + 'static, T: 'static>(
        self,
        read: ReadState,
        slot: ChangeSlot<W>,
        fetch: impl Future<Output = T> + 'static,
        apply: impl FnOnce(T, bool) + 'static,
    ) -> bool {
        let Some(ticket) = read.begin(slot) else {
            return false;
        };
        self.run(async move {
            match self.within_session(fetch).await {
                Some(answer) => {
                    let fresh = read.end(ticket, slot);
                    apply(answer, fresh);
                }
                None => read.give_up(ticket),
            }
        });
        true
    }

    /// Send a change of a resource of the session, which `work` holds in
    /// `slot` (`ChangeSlot::claim`). Reads that run across the change are
    /// stale. One update gives the slot back and `settle`s the camera's
    /// answer, so that a control shows the result as it becomes free. `Cut`
    /// when the slot no longer held `work` (the session's end freed it), or
    /// when the session ended before the answer: there is nothing to
    /// report, and the new session has its own slot. A connect that moved
    /// the generation without an end of the session reset no slot, so the
    /// cut change gives its slot back.
    pub(super) async fn send_in_session<W: Clone + PartialEq + 'static, T, R>(
        self,
        slot: ChangeSlot<W>,
        work: W,
        change: impl Future<Output = T>,
        settle: impl FnOnce(T) -> R,
    ) -> Sent<R> {
        if !slot.holds(&work) {
            return Sent::Cut;
        }
        slot.mark();
        let session = self.session();
        let answer = change.await;
        if !self.in_session(session) {
            if self.session().same_epoch(session) {
                slot.mark();
                slot.release_if(&work);
            }
            return Sent::Cut;
        }
        // A read that ran while the camera made the change is older too.
        slot.mark();
        Sent::Answered(batch(|| {
            slot.release_if(&work);
            settle(answer)
        }))
    }

    /// The camera of this session, by its peripheral ID, which what it
    /// reads is kept with.
    pub(super) fn session_camera(self) -> Option<crate::domain::PeripheralId> {
        self.session_camera.with(|camera| camera.clone())
    }

    /// Tell each part of the store that reads the camera what happened.
    pub(super) fn session_event(self, event: SessionEvent) {
        if matches!(event, SessionEvent::Started | SessionEvent::Ended) {
            app_info!("session {event:?}");
            self.session_epoch.with(|epoch| *epoch += 1);
        }
        if event == SessionEvent::Started {
            self.loss_told.with(|told| *told = false);
        }
        self.looks_on(event);
        self.recipes_on(event);
        self.modules_on(event);
        self.camera_settings_on(event);
        self.update_on(event);
        self.share_on(event);
    }

    /// A page or tab that shows the camera became visible.
    pub fn shown(self, surface: Surface) {
        self.session_event(SessionEvent::Shown(surface));
    }

    /// Reload what the pulled page shows.
    pub fn pulled(self, surface: Surface) {
        self.session_event(SessionEvent::Pulled(surface));
    }

    /// A reload of the page is under way.
    pub fn reloading(self, surface: Surface) -> bool {
        match surface {
            Surface::Camera => {
                self.release_checking()
                    || self.modules_loading()
                    || self.looks_loading()
                    || self.recipes_loading()
            }
            Surface::Modules => self.modules_loading(),
            Surface::Looks => self.looks_loading(),
            Surface::Recipes => self.recipes_loading(),
            Surface::SoftwareUpdate => self.release_checking(),
            Surface::Settings => self.camera_settings_loading(),
            Surface::Share => false,
        }
    }

    /// Tell the loss of the link, once for each loss: only a loss that cut
    /// off a change (`cut`) has a notice, which says the change was not
    /// saved; the Camera tab shows a plain loss. A loss is over when the
    /// camera answers again (`link_answered`) or a new session starts.
    pub(super) fn tell_loss(self, cut: bool) {
        if self.loss_told.with(|told| std::mem::replace(told, true)) {
            return;
        }
        if cut {
            self.notify(super::Notice::ChangeLost);
        }
    }

    /// The camera answered: a loss that a change told was not the end of
    /// the link, and the next loss is told again.
    pub(super) fn link_answered(self) {
        self.loss_told.with(|told| *told = false);
    }
}

/// Demo screens (`dev::screens`).
#[cfg(demo)]
impl AppState {
    /// The session ended, as a lost link ends it.
    pub(crate) fn seed_session_ended(self) {
        self.session_event(SessionEvent::Ended);
    }
}

/// Run `work` on a worker thread and await its result: work that would
/// hold the engine thread (decoding, converting).
pub(crate) async fn off_thread<T: Send + 'static>(
    work: impl FnOnce() -> T + Send + 'static,
) -> Option<T> {
    let (tx, rx) = async_channel::bounded(1);
    std::thread::spawn(move || {
        let _ = tx.send_blocking(work());
    });
    rx.recv().await.ok()
}

/// Milliseconds since 1970 on the engine's clock: the system's, or a
/// test's manual one.
pub(crate) fn now_ms() -> u64 {
    nsh_core::time::unix_ms() as u64
}
