//! A camera the app can update, and what is installed on it.

use serde::{Deserialize, Serialize};

/// Models the app can show and update.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum CameraModel {
    Gr3,
    Gr3x,
    Gr4,
}

impl CameraModel {
    /// Marketing name shown in the UI.
    pub fn display_name(self) -> &'static str {
        match self {
            Self::Gr3 => "GR III",
            Self::Gr3x => "GR IIIx",
            Self::Gr4 => "GR IV",
        }
    }

    /// First-time pairing menu path on the camera.
    /// The camera menu path that starts pairing, in this model's words.
    pub fn pairing_path_key(self) -> &'static str {
        match self {
            Self::Gr3 | Self::Gr3x => "cam.path_gr3",
            Self::Gr4 => "cam.path_gr4",
        }
    }

    /// What the camera asks for while it pairs.
    pub fn pairing_step_key(self) -> &'static str {
        match self {
            Self::Gr3 | Self::Gr3x => "cam.step_pair_gr3",
            Self::Gr4 => "cam.step_pair_gr4",
        }
    }
}

/// What is installed on the camera and what an update would install.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PackageInfo {
    pub installed: String,
    pub available: Option<String>,
    /// The camera firmware, when the camera named it.
    pub firmware: Option<String>,
    pub release_notes: String,
    pub package_bytes: u64,
}

/// Snapshot of a camera for the UI. Whether its link is up is the store's
/// link state (`AppState::camera_online`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Camera {
    pub model: CameraModel,
    /// The Monochrome model of the line, which has recipes of its own.
    pub monochrome: bool,
    /// The camera firmware, when the camera named it.
    pub firmware: Option<String>,
    pub installed_version: String,
}
