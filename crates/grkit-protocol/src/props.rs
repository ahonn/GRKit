//! The fields of `GET /v1/props` that the app reads. The service sends more
//! fields, such as its limits and the state of the camera runtime.
use serde::{Deserialize, Serialize};

/// The answer of `GET /v1/props`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PropsResponse {
    /// A stable identity of the camera body (a hash of its serial number);
    /// absent until the camera's own API has answered the service.
    #[serde(default)]
    pub device_id: Option<String>,
    pub boot_id: String,
    pub card_id: Option<String>,
    pub camera: Option<PropsCamera>,
    pub grkit: PropsGrkit,
    #[serde(default)]
    pub storage: Option<PropsStorage>,
    /// What this GRKit lets a phone read and change. A GRKit from before a
    /// capability does not name it, which reads as no access.
    #[serde(default)]
    pub capabilities: Capabilities,
}

/// The resources that a phone can read and change.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Capabilities {
    pub looks: Access,
    pub recipes: Access,
    pub module_settings: Access,
    pub camera_settings: Access,
    /// `PUT /v1/params/modules/layout`.
    pub module_layout: Access,
    pub shutdown_picture: Access,
    /// The camera takes a Look file with a film (feature 128). A GRKit from
    /// before it refuses one, so the phone sends it without the film.
    pub film_looks: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Access {
    pub read: bool,
    pub write: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PropsCamera {
    pub model: Option<String>,
    #[serde(alias = "firmware")]
    pub firmware_version: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PropsGrkit {
    pub version: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PropsStorage {
    pub state: Option<String>,
    /// The service can write the card.
    #[serde(default)]
    pub writable: bool,
    /// Free bytes on the card, when the service could read them.
    #[serde(default)]
    pub free_bytes: Option<u64>,
}
