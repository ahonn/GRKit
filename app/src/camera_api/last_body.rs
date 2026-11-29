//! The last list of Looks and of recipes that the camera sent, as it sent
//! it, for the camera snapshot (`domain::camera_snapshot`): the store saves
//! it with the camera it came from, and parses it again when no camera is
//! connected. The engine runs on one thread, so a thread-local holds it.

use std::cell::RefCell;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Looks,
    Recipes,
}

thread_local! {
    static LAST: RefCell<[Option<Vec<u8>>; 2]> = const { RefCell::new([None, None]) };
}

fn slot(kind: Kind) -> usize {
    match kind {
        Kind::Looks => 0,
        Kind::Recipes => 1,
    }
}

/// Keep `body`, the answer that a snapshot was parsed from.
pub(crate) fn keep(kind: Kind, body: &[u8]) {
    LAST.with(|last| last.borrow_mut()[slot(kind)] = Some(body.to_vec()));
}

/// The last answer of `kind`, once.
pub fn take(kind: Kind) -> Option<Vec<u8>> {
    LAST.with(|last| last.borrow_mut()[slot(kind)].take())
}
