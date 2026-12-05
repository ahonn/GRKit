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
    /// The features of a Look file that the camera takes, as the bits of the
    /// file (`grkit_core::effects::FEATURES`). A GRKit from before it does not
    /// name them: see `Capabilities::look_features`.
    #[serde(rename = "lookFeatures", skip_serializing_if = "Option::is_none")]
    pub named_look_features: Option<u32>,
}

/// The Look features that each GRKit with the service takes: post matrix,
/// selective color, hue sectors and levels, native look, Fn defaults.
const LOOK_FEATURES_BEFORE_FILM: u32 = 1 | 2 | 8 | 16 | 32 | 64;
/// The film of a Look file (`film_looks`).
const LOOK_FEATURE_FILM: u32 = 128;

impl Capabilities {
    /// The features of a Look file that the camera takes. A phone sends a
    /// file with others only after the camera has a GRKit that takes them.
    pub fn look_features(&self) -> u32 {
        self.named_look_features.unwrap_or(if self.film_looks {
            LOOK_FEATURES_BEFORE_FILM | LOOK_FEATURE_FILM
        } else {
            LOOK_FEATURES_BEFORE_FILM
        })
    }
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

#[cfg(test)]
mod tests {
    use super::*;

    /// A GRKit from before `lookFeatures` takes the features of its time.
    #[test]
    fn the_look_features_of_an_earlier_grkit() {
        let read = |json: serde_json::Value| serde_json::from_value::<Capabilities>(json).unwrap();
        assert_eq!(read(serde_json::json!({})).look_features(), 123);
        assert_eq!(
            read(serde_json::json!({"filmLooks": true})).look_features(),
            251
        );
        assert_eq!(
            read(serde_json::json!({"filmLooks": true, "lookFeatures": 1023})).look_features(),
            1023
        );
    }
}
