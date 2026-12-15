//! The photos of the card over HTTP (`/v1/photos`).

use std::time::Duration;

use grkit_protocol::{photos::PhotosResponse, routes};

use super::client::{ServiceClient, decode};
use crate::domain::ServiceError;

const CLIENT: ServiceClient = ServiceClient::new(Duration::from_secs(15));

/// Up to `limit` photos taken with the Look `id`, newest first, older than
/// the photo `before` names; `None` when the camera's GRKit does not list
/// photos. One answer reads a bounded number of photos: `next` names where
/// the next answer goes on, even when this one has none.
pub async fn of_look(
    id: &str,
    limit: usize,
    before: Option<&str>,
) -> Result<Option<PhotosResponse>, ServiceError> {
    let mut path = format!("{}?look={id}&limit={limit}", routes::PHOTOS);
    if let Some(before) = before {
        path.push_str(&format!("&before={before}"));
    }
    list(&path).await
}

/// Up to `limit` of the newest photos of the card, with any Look; `None`
/// when the camera's GRKit does not list photos.
pub async fn newest(limit: usize) -> Result<Option<PhotosResponse>, ServiceError> {
    list(&format!("{}?limit={limit}", routes::PHOTOS)).await
}

async fn list(path: &str) -> Result<Option<PhotosResponse>, ServiceError> {
    match CLIENT.get(path).await {
        Ok(response) => decode(&response).map(Some),
        Err(error) if error.status() == Some(404) => Ok(None),
        Err(error) => Err(error),
    }
}

/// The JPEG preview of the photo at `path` (`folder/file`); `None` when the
/// photo or its preview is gone.
pub async fn preview(path: &str) -> Result<Option<Vec<u8>>, ServiceError> {
    match CLIENT.get(&routes::photo_preview(path)).await {
        Ok(response) => Ok(
            (response.body.len() <= grkit_core::photo::PREVIEW_MAX as usize)
                .then_some(response.body),
        ),
        Err(error) if error.status() == Some(404) => Ok(None),
        Err(error) => Err(error),
    }
}
