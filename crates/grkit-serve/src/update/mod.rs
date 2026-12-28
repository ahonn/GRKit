//! An update of the package over Wi-Fi (`grkit_core::runtime::update`).
//!
//! The service checks the package (`grkit_core::release::verify_update`):
//! an official key signed its code, and the decoders check its data. It
//! checks that the release signs this camera and its firmware. Then it writes
//! the files to a slot that does not run, reads each one back, and marks the
//! slot. The person confirms the update on the camera, and the next power-on
//! runs the slot. If the update does not install in three starts, the camera
//! runs the software before it again.
//!
//! The service reads the running package at its paths in a package
//! (`Card::live_files`), whatever folder it is in: the phone knows only those
//! paths.
//!
//! Linux reaches the card through ipcufs, which sends each folder read,
//! create, write, delete, and rename by path to the RTOS. The RTOS keeps the
//! only FAT of the card, and a folder read lists what the RTOS holds.
//!
//! The card has rules that the steps follow:
//! - On exFAT, a file that the camera moves can read as other data
//!   (`grkit_core::runtime::update`), so the service writes each file at its
//!   own place and moves none.
//! - After Linux deletes a file in a folder, a new name in that folder may not
//!   be found until the next power-on (GR IV). The service looks up each name
//!   that it creates in a folder before it deletes a file there, and it never
//!   deletes a folder.
//! - Linux keeps the result of a lookup of a name that does not exist, so it
//!   does not see a file that the camera creates under that name later. The
//!   service never looks up a mark that the camera creates (`SLOT_TRIES`,
//!   `SLOT_GOOD`); it reads the folder instead (`Card::marks`).
//!
//! - `card`: the card and its file operations.
//! - `record`: the software request and its record on the card.
//! - `summary`: what the card holds.
//! - `stage`: staging an update.

mod card;
mod record;
mod stage;
mod summary;
#[cfg(test)]
mod tests;

pub(crate) use card::look_up_unused;
pub use card::write_checked;
pub use card::{card_not_ready, Card, CardNotReady, JournalState};
pub use record::{
    SoftwareContext, SoftwareIdentity, SoftwarePhase, SoftwareRequest, SoftwareStatus,
    REQUEST_REMOVED, SOFTWARE_REPLACED, STAGING_FAILED, UPDATE_FAILED,
};
pub use stage::{stage, stage_request, CardFull, Device, MAX_PACKAGE};
