//! A cancelled manual attempt keeps the link until its future unwinds.
//! A silent probe owns no Bluetooth session and can be replaced immediately.
use super::{ConnectAttempt, ConnectStore};
use futures_util::future::{AbortHandle, AbortRegistration};

impl ConnectStore {
    pub(super) fn in_flight(self) -> bool {
        self.attempt.get() == ConnectAttempt::Manual
            || self.connect_abort.with(|slot| slot.borrow().is_some())
    }

    fn advance(self) -> u64 {
        let next = self.connect_generation.get().wrapping_add(1);
        self.connect_generation.set(next);
        next
    }

    pub(super) fn start_attempt(self, kind: ConnectAttempt) -> (u64, AbortRegistration) {
        debug_assert!(!self.in_flight());
        let generation = self.advance();
        let (abort, registration) = AbortHandle::new_pair();
        self.connect_abort
            .with(|slot| *slot.borrow_mut() = Some((generation, abort)));
        self.attempt.set(kind);
        (generation, registration)
    }

    pub(super) fn cancel_attempt(self) {
        self.advance();
        self.attempt.set(ConnectAttempt::Idle);
        if let Some(abort) = self
            .connect_abort
            .with(|slot| slot.borrow().as_ref().map(|(_, abort)| abort.clone()))
        {
            abort.abort();
        }
    }

    pub(super) fn replace_silent(self) {
        debug_assert_eq!(self.attempt.get(), ConnectAttempt::Silent);
        self.cancel_attempt();
        self.connect_abort.with(|slot| slot.borrow_mut().take());
    }

    /// Only the owner can release the slot. Only the current generation
    /// can publish a result, even when cancellation races a ready response.
    pub(super) fn complete_attempt(self, generation: u64) -> bool {
        let owned = self.connect_abort.with(|slot| {
            slot.borrow_mut()
                .take_if(|(owner, _)| *owner == generation)
                .is_some()
        });
        owned && self.connect_generation.get() == generation
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use nsh_core::element::{Runtime, create_root};

    fn run(test: impl FnOnce(ConnectStore)) {
        let runtime = Runtime::default();
        let _entered = runtime.enter();
        let (owner, ()) = create_root(|| test(ConnectStore::new(false)));
        owner.dispose();
    }

    #[test]
    fn cancelling_waits_for_unwind_and_discards_the_reply() {
        run(|store| {
            let (old, _) = store.start_attempt(ConnectAttempt::Manual);
            store.cancel_attempt();
            assert!(store.in_flight());
            assert!(!store.complete_attempt(old));
            assert!(!store.in_flight());
            let (next, _) = store.start_attempt(ConnectAttempt::Manual);
            assert!(store.complete_attempt(next));
        })
    }

    #[test]
    fn a_late_probe_cannot_clear_the_manual_attempt() {
        run(|store| {
            let (old, _) = store.start_attempt(ConnectAttempt::Silent);
            store.replace_silent();
            let (next, _) = store.start_attempt(ConnectAttempt::Manual);
            assert!(!store.complete_attempt(old));
            assert!(store.complete_attempt(next));
            assert!(!store.complete_attempt(next));
        })
    }
}
