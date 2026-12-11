//! The photos of the card (`GET /v1/photos`), newest first.
use serde::{Deserialize, Serialize};

/// The most photos of one answer.
pub const LIMIT_MAX: usize = 24;

/// The answer of `GET /v1/photos`. The query can have `look=<id>`, only the
/// photos taken with that Look; `limit=<n>`, at most `n` photos
/// (`LIMIT_MAX`, also without a limit); and `before=<next>`, the photos
/// after the `next` of an earlier answer.
///
/// One answer reads a bounded number of photos that the service has not
/// read before, so it can have fewer photos than the limit and a `next`.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct PhotosResponse {
    pub photos: Vec<Photo>,
    /// Where the next answer continues; `None` after the oldest photo.
    #[serde(default)]
    pub next: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Photo {
    /// The file in `DCIM`, as `100RICOH/R0000001.JPG`. A photo taken as JPEG
    /// and DNG names its JPEG.
    pub path: String,
    /// The ImageTone code that the camera recorded: for a GRKit Look
    /// `0x8000 | grkit_core::recipes::effect_code(id)`. `None` when the
    /// file has none.
    #[serde(default)]
    pub tone: Option<u16>,
    /// The EXIF orientation, 2 to 8, that turns the photo and its preview
    /// upright; `None` when they are upright.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub orientation: Option<u16>,
}
