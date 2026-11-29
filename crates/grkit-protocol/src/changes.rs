//! The text frames of the change stream (`GET /v1/changes`). An event names
//! a kind of change and carries no data: the phone reads that resource
//! again over HTTP.

use serde::{Deserialize, Serialize};

/// One text frame. A reader leaves out a frame of another type or kind: a
/// later service may send more.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "lowercase")]
pub enum ChangeEvent {
    /// The first frame after the handshake.
    Hello {
        #[serde(rename = "bootId")]
        boot_id: String,
    },
    Changed {
        changed: ChangeKind,
    },
}

/// A kind of change, as the `changed` field of an event names it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ChangeKind {
    /// A phone request changed the Looks or the recipes.
    Looks,
    /// An update request was staged or cancelled.
    Software,
    /// A GRKit setting changed on the camera (menu, ADJ, recipe, mode dial).
    Settings,
}
