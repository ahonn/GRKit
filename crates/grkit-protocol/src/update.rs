//! The update resource of `GET /v1/update`, and the software request that
//! a stage or a cancel answers with.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

/// The answer of `GET /v1/update`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateResource {
    pub inventory: Inventory,
    /// The software request that waits, or the last one that ended.
    #[serde(default)]
    pub request: Option<SoftwareRequestSummary>,
}

/// What the card holds.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Inventory {
    pub package: InstalledPackage,
    /// The SHA-256 of each installed file, by its path on the card.
    #[serde(default)]
    pub content_hashes: Option<BTreeMap<String, String>>,
    pub state: JournalState,
}

/// The installed package: its GRKit version, the module IDs and effect file
/// names of its list, and the effects that the list leaves out.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct InstalledPackage {
    pub version: Option<String>,
    pub modules: Vec<String>,
    pub effects: Vec<String>,
    pub left_out: Vec<String>,
}

/// The state of the journal of an update on the card.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum JournalState {
    /// No update waits.
    None,
    /// An update waits for the confirmation on the camera.
    Waiting,
    /// The camera confirmed the update, which it installs at the next start.
    Confirmed,
}

/// A software request of the card, as the phone reads it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SoftwareRequestSummary {
    pub request_id: String,
    /// The kind of the request: an update is the only one.
    pub domain: String,
    pub boot_id: String,
    pub card_id: String,
    pub status: RequestStatus,
    pub phase: RequestPhase,
    #[serde(default)]
    pub progress: Option<u32>,
    #[serde(default)]
    pub cancellable: bool,
    /// What the person does next on the camera.
    #[serde(default)]
    pub required_action: Option<RequiredAction>,
    /// The SHA-256 of the package that the request staged.
    pub package_sha256: String,
    /// The content identity that a request installed.
    #[serde(default)]
    pub result: Option<RequestResult>,
    /// Why a request failed.
    #[serde(default)]
    pub error: Option<RequestError>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum RequestStatus {
    /// The request waits on the camera: for its confirmation or a restart.
    Running,
    Succeeded,
    Cancelled,
    /// Ended without installing the request; `error` says why.
    Failed,
    /// A status that a later service reports.
    #[serde(other)]
    Unknown,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum RequestPhase {
    AwaitingConfirmation,
    AwaitingRestart,
    Cancelling,
    Recovering,
    Completed,
    /// A phase that a later service reports.
    #[serde(other)]
    Unknown,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum RequiredAction {
    ConfirmOnCamera,
    RestartCamera,
    #[serde(other)]
    Unknown,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RequestResult {
    pub identity: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RequestError {
    pub code: String,
    #[serde(default)]
    pub detail: String,
}
