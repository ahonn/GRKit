//! The error body of each resource: an RFC 9457 problem document
//! (`application/problem+json`). The app reads its `code`; `detail` is
//! only for diagnostics. The service adds the members `type` and `title`
//! of the RFC, which the app does not read.

use serde::{Deserialize, Serialize};

/// The problem document of a refused request.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Problem {
    /// The HTTP status of the answer, which a reader also has from the
    /// answer itself.
    #[serde(default)]
    pub status: u16,
    pub code: ProblemCode,
    #[serde(default)]
    pub detail: String,
    /// For `card_full` of an update: the free bytes that the card still
    /// needs.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bytes_needed: Option<u64>,
}

impl Problem {
    pub fn new(status: u16, code: ProblemCode, detail: impl Into<String>) -> Self {
        Self {
            status,
            code,
            detail: detail.into(),
            bytes_needed: None,
        }
    }
}

/// What a problem is about. A code that a later service sends reads as
/// `Unknown`; the service itself never sends it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProblemCode {
    // The request itself.
    InvalidRequest,
    InvalidJson,
    InvalidQuery,
    InvalidContentLength,
    UnsupportedMediaType,
    UnsupportedExpectation,
    BodyTooLarge,
    AccessDenied,
    MethodNotAllowed,
    /// The path names no resource: a GRKit from before the route.
    NotFound,
    Conflict,
    RequestFailed,
    InvalidResponseHeader,
    SubscriberCapacity,

    // Whether the service can answer now.
    /// The camera started again since the phone read the resource.
    ContextChanged,
    /// A software update waits on the card.
    SoftwarePending,
    Unavailable,
    CardBusy,
    CardNotReady,
    CardUnavailable,
    CardIdentityUnavailable,
    CardWriteFailed,
    CameraUnavailable,
    CoordinatorUnavailable,
    RecoveryRequired,
    /// A GRKit page shows on the camera, which keeps its rows.
    CameraBusy,
    /// The camera answers another request: the change was not sent.
    RuntimeBusy,
    /// The camera did not answer in time and can still make the change.
    RuntimeLate,
    /// What the change named moved on the camera: read it again.
    RuntimeChanged,
    RuntimeInvalid,
    RuntimeUnavailable,
    RuntimeProtocolUnsupported,

    // Film Looks.
    LookNotFound,
    LookOff,
    LookCapacity,
    ActiveLook,
    AmbiguousLook,
    DependencyInUse,
    EffectCodeCollision,
    OfficialLookReadOnly,
    RestartRequired,
    LibraryUnavailable,
    CoverLibraryUnavailable,
    CoverMismatch,
    CoverNotSaved,
    CoverTooLarge,
    IdMismatch,
    InvalidGrf,
    InvalidId,
    InvalidName,
    InvalidOrder,
    InvalidPatch,

    // Recipes.
    MenuFull,
    /// The card holds as many recipes as it can, or has no room for an
    /// update (`Problem::bytes_needed`).
    CardFull,
    NothingToUndo,
    PresetNotFound,
    InvalidPreset,
    InvalidRecipe,
    RecipeFamily,
    RecipeLookMissing,
    RecipeUnsupported,

    // Modules and GRKit settings.
    ModuleNotFound,
    IconNotFound,
    InvalidLayout,
    LayoutChanged,
    InvalidSetting,
    SettingUnavailable,
    InvalidPicture,

    // Software updates.
    SoftwareRequestRejected,
    NoSoftwareRequest,

    #[serde(other)]
    Unknown,
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_problem_reads_back_and_a_later_code_is_unknown() {
        let mut full = Problem::new(507, ProblemCode::CardFull, "No room");
        full.bytes_needed = Some(1024);
        let value = serde_json::to_value(&full).unwrap();
        assert_eq!(value["code"], "card_full");
        assert_eq!(value["bytesNeeded"], 1024);
        assert_eq!(serde_json::from_value::<Problem>(value).unwrap(), full);
        let later: Problem =
            serde_json::from_value(json!({"status": 409, "code": "later_code"})).unwrap();
        assert_eq!(
            (later.code, later.detail.as_str()),
            (ProblemCode::Unknown, "")
        );
    }
}
