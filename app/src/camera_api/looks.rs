//! Camera Looks over HTTP (`/v1/looks`) and the official Look catalog.
//!
//! Each mutation names the camera start that the phone read the Looks in
//! (`X-GRKit-Boot-Id`): after a restart the Looks that wait for a start
//! differ, and the camera refuses the change. On or off and the order apply
//! at once. A new, renamed, replaced, or removed Look, and a new cover, is a
//! file change, which the camera reads when it starts again. A mutation is never replayed
//! automatically: after an unknown result the store reads the Looks again.

use std::{fs, path::PathBuf, time::Duration};

use grkit_core::{camera, packaging};
use grkit_protocol::{
    props::{Capabilities, PropsResponse},
    routes,
};
use nsh_core::{cache_dir as app_cache_dir, prelude::data_dir};
use serde_json::json;

use super::{
    Fetched,
    client::{ServiceClient, decode},
    site::{self, SiteError},
};
use crate::domain::{
    CameraModel, Catalog, CatalogLook, LookError, LooksSnapshot, ServiceError, TransportError,
    looks::LookChange, parse_catalog, parse_looks,
};

/// A Looks read: the camera service reads each Look file from the card.
/// A change answers when it ends.
const CLIENT: ServiceClient = ServiceClient::new(Duration::from_secs(15));
const CATALOG_LIMIT: usize = 4 * 1024 * 1024;
const GRF_LIMIT: usize = 16 * 1024;
/// A preview table: 33 points on each axis take 108 KB.
const PREVIEW_LIMIT: usize = 1024 * 1024;

/// The camera's Looks in menu order, with the answer they were read from.
pub async fn list() -> Result<Fetched<LooksSnapshot>, LookError> {
    let response = CLIENT.get(routes::LOOKS).await?;
    let value = parse_looks(&response.body).map_err(LookError::Service)?;
    Ok(Fetched {
        value,
        body: response.body,
    })
}

/// Looks, catalogs and preview tables, all of which the camera or the site
/// gives again: in the app's cache directory, which the phones leave out of
/// backups and may clear for space.
fn cache_dir() -> Option<PathBuf> {
    // App 1.2 and earlier kept it with the app's data, which is backed up.
    if let Some(old) = data_dir().map(|dir| dir.join("look-cache-v1"))
        && old.exists()
    {
        let _ = fs::remove_dir_all(old);
    }
    app_cache_dir().map(|dir| dir.join("look-cache-v1"))
}

fn checked_hash(hash: &str) -> bool {
    hash.len() == 64 && hash.bytes().all(|b| b.is_ascii_hexdigit())
}

/// A Look file from the cache, when one with this content hash is there.
fn cached(hash: &str) -> Option<Vec<u8>> {
    if !checked_hash(hash) {
        return None;
    }
    let bytes = fs::read(cache_dir()?.join(format!("{hash}.grf"))).ok()?;
    (packaging::sha256(&bytes) == hash).then_some(bytes)
}

fn store(hash: &str, bytes: &[u8]) {
    let Some(dir) = cache_dir() else { return };
    if !checked_hash(hash) {
        return;
    }
    let save = || -> std::io::Result<()> {
        fs::create_dir_all(&dir)?;
        let temporary = dir.join(format!("{hash}.tmp"));
        fs::write(&temporary, bytes)?;
        fs::rename(temporary, dir.join(format!("{hash}.grf")))
    };
    if let Err(error) = save() {
        app_warn!("Could not cache a Look: {error}");
    }
}

/// The GRF bytes of a Look, from the cache when its hash matches.
pub async fn content(id: &str, content_hash: &str) -> Result<Vec<u8>, LookError> {
    if let Some(bytes) = cached(content_hash) {
        return Ok(bytes);
    }
    let bytes = CLIENT.get(&routes::look_content(id)).await?.body;
    if bytes.len() > GRF_LIMIT {
        return Err(LookError::TooLarge);
    }
    let hash = packaging::sha256(&bytes);
    if hash != content_hash {
        // The Look changed after the list was read; show the new content.
        log::info!("Look {id} content changed since the list was read");
    }
    store(&hash, &bytes);
    Ok(bytes)
}

/// A write that got no answer in time may still finish on a slow camera:
/// `Late`, so the phone reads the Looks again instead of taking the camera
/// as gone.
fn written(error: ServiceError) -> LookError {
    match error {
        ServiceError::Transport(TransportError::TimedOut) => LookError::Late,
        error => error.into(),
    }
}

/// Send one change, which names the camera start `boot_id` that the phone
/// read the Looks in.
pub async fn change(boot_id: &str, change: LookChange) -> Result<(), LookError> {
    let boot_id = Some(boot_id);
    let path = |id: &str| routes::look(id);
    match change {
        // Show or hide a Look in the camera menu.
        LookChange::Enabled { id, enabled } => {
            let body = json!({ "enabled": enabled });
            CLIENT
                .send_json("PATCH", &path(&id), Some(&body), boot_id)
                .await
                .map_err(written)?
        }
        // Make a Look the camera's Film Look. The camera menu must show it.
        LookChange::Apply { id } => {
            let route = routes::look_apply(&id);
            CLIENT
                .send_json::<()>("POST", &route, None, boot_id)
                .await
                .map_err(written)?
        }
        // The camera redraws a default cover for the new name.
        LookChange::Rename { id, name } => {
            let body = json!({ "name": name });
            CLIENT
                .send_json("PATCH", &path(&id), Some(&body), boot_id)
                .await
                .map_err(written)?
        }
        // `active_off` switches the camera to Off when the Look is in use.
        LookChange::Delete { id, active_off } => {
            let query = if active_off { "?active=off" } else { "" };
            let route = format!("{}{query}", path(&id));
            CLIENT
                .send_json::<()>("DELETE", &route, None, boot_id)
                .await
                .map_err(written)?
        }
        LookChange::Place {
            id,
            to_card,
            active_off,
        } => {
            let place = if to_card { "card" } else { "camera" };
            let body = json!({ "place": place, "activeOff": active_off });
            CLIENT
                .send_json("PATCH", &path(&id), Some(&body), boot_id)
                .await
                .map_err(written)?
        }
        // The complete list of IDs.
        LookChange::Order(ids) => {
            let body = json!({ "ids": ids });
            CLIENT
                .send_json("PUT", routes::LOOKS_ORDER, Some(&body), boot_id)
                .await
                .map_err(written)?
        }
        // `cover` must draw the icon of `grf`; the camera keeps it for the
        // Look. The camera gets only features that it takes
        // (`look_media::for_camera`).
        LookChange::Content { id, grf, cover } => {
            // Each camera with the service takes the features from before
            // film: only a file with others needs the props.
            let base = Capabilities::default().look_features();
            let accepted = match grkit_core::effects::Header::read(&grf) {
                Ok(header) if header.features & !base != 0 => look_features().await?,
                _ => base,
            };
            let grf =
                crate::domain::look_media::for_camera(grf, accepted).ok_or(LookError::GrkitOld)?;
            let mut headers = vec![("Content-Type", "application/octet-stream".to_owned())];
            if let Some(cover) = cover {
                // Compact JSON: cover texts are printable ASCII.
                headers.push(("X-GRKit-Cover", cover.to_json().to_string()));
            }
            let route = routes::look_content(&id);
            CLIENT
                .send("PUT", &route, grf, headers, boot_id)
                .await
                .map_err(written)?
        }
    };
    Ok(())
}

/// The features of a Look file that the camera takes.
async fn look_features() -> Result<u32, LookError> {
    let props: PropsResponse = decode(&CLIENT.get(routes::PROPS).await?)?;
    Ok(props.capabilities.look_features())
}

fn camera_for(model: CameraModel) -> &'static camera::Camera {
    match model {
        CameraModel::Gr3 => &camera::GR3,
        CameraModel::Gr3x => &camera::GR3X,
        CameraModel::Gr4 => &camera::GR4,
    }
}

/// The catalog target of a camera firmware: the model's first target when
/// the firmware is unknown or unnamed.
pub fn target(
    model: CameraModel,
    monochrome: bool,
    firmware: Option<&str>,
) -> Option<&'static str> {
    let camera = camera_for(model);
    firmware
        .and_then(|firmware| camera.target_for(monochrome, firmware))
        .or_else(|| camera.targets().first().copied())
}

/// The official Look catalog of a firmware target. A cached copy serves
/// when the phone is offline.
pub async fn catalog(target: &str) -> Result<Catalog, SiteError> {
    let name = format!("catalog-{target}.json");
    let cache = cache_dir();
    match site::get(&format!("effects/{target}/catalog.json"), CATALOG_LIMIT).await {
        Ok(bytes) => {
            let catalog = parse_catalog(&bytes).map_err(SiteError::Invalid)?;
            if let Some(dir) = cache {
                let _ = fs::create_dir_all(&dir).and_then(|_| fs::write(dir.join(&name), &bytes));
            }
            Ok(catalog)
        }
        Err(error) => {
            let bytes = cache
                .and_then(|dir| fs::read(dir.join(&name)).ok())
                .ok_or(error)?;
            parse_catalog(&bytes).map_err(SiteError::Invalid)
        }
    }
}

/// A preview table under `effects/<target>/`, from the cache file `cache`
/// when it holds one. A path from the catalog names a file in `preview/`.
async fn preview_table_at(
    target: &str,
    path: &str,
    cache: Option<String>,
) -> Result<Vec<u8>, SiteError> {
    let name = path.strip_prefix("preview/").unwrap_or_default();
    if name.is_empty()
        || !name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"-_.".contains(&b))
        || name.starts_with('.')
    {
        return Err(SiteError::Invalid(format!(
            "Unexpected preview path {path}"
        )));
    }
    let file = cache.and_then(|name| Some(cache_dir()?.join(name)));
    if let Some(bytes) = file
        .as_ref()
        .and_then(|f| fs::read(f).ok())
        .filter(|b| crate::domain::look_preview::table_size(b.len()).is_some())
    {
        return Ok(bytes);
    }
    let bytes = site::get(&format!("effects/{target}/{path}"), PREVIEW_LIMIT).await?;
    if crate::domain::look_preview::table_size(bytes.len()).is_none() {
        return Err(SiteError::Invalid(format!("{path} is no preview table")));
    }
    if let Some(file) = file {
        let saved = file
            .parent()
            .map_or(Ok(()), fs::create_dir_all)
            .and_then(|_| fs::write(&file, &bytes));
        if let Err(error) = saved {
            app_warn!("Could not cache a preview: {error}");
        }
    }
    Ok(bytes)
}

/// The preview table of a catalog Look, cached under the digest of its GRF,
/// so a new version of the Look fetches its own.
pub async fn preview_table(target: &str, look: &CatalogLook) -> Result<Vec<u8>, SiteError> {
    let path = look
        .preview
        .as_deref()
        .ok_or_else(|| SiteError::Invalid("The Look has no preview".into()))?;
    let cache = checked_hash(&look.sha256).then(|| format!("{}-{target}.lut", look.sha256));
    preview_table_at(target, path, cache).await
}

/// The preview table of the camera's own Standard, without a Look.
pub async fn standard_table(target: &str) -> Result<Vec<u8>, SiteError> {
    preview_table_at(
        target,
        "preview/standard.lut",
        Some(format!("standard-{target}.lut")),
    )
    .await
}

/// The GRF of a catalog Look, checked against the catalog digest.
pub async fn catalog_file(target: &str, look: &CatalogLook) -> Result<Vec<u8>, SiteError> {
    if let Some(bytes) = cached(&look.sha256) {
        return Ok(bytes);
    }
    let bytes = site::get(&format!("effects/{target}/{}", look.file), GRF_LIMIT).await?;
    if packaging::sha256(&bytes) != look.sha256 {
        return Err(SiteError::Invalid(format!(
            "{} failed its integrity check",
            look.name
        )));
    }
    store(&look.sha256, &bytes);
    Ok(bytes)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Each model with each version that it shows, as the camera names them.
    #[test]
    fn each_model_and_version_has_the_catalog_of_its_build() {
        use crate::domain::http_api::{PropsCamera, installed_to_models};
        let gr3 = [
            ("2.10", "gr3-2.10"),
            ("2.20", "gr3-2.10"),
            ("2.21", "gr3-2.21"),
            ("2.22", "gr3-2.21"),
        ];
        let gr3x = [
            ("1.60", "gr3-2.10"),
            ("1.70", "gr3-2.10"),
            ("1.71", "gr3-2.21"),
            ("1.72", "gr3-2.21"),
        ];
        let gr4 = [
            ("1.11", "gr4-1.11"),
            ("1.20", "gr4-1.20"),
            ("1.21", "gr4-1.21"),
        ];
        let mono = [
            ("1.00", "gr4-1.11"),
            ("1.10", "gr4-1.20"),
            ("1.11", "gr4-1.21"),
        ];
        for (name, builds) in [
            ("GR III", &gr3[..]),
            ("GR III HDF", &gr3[..]),
            ("GR IIIx", &gr3x[..]),
            ("GR IIIx HDF", &gr3x[..]),
            ("GR IV", &gr4[..]),
            ("GR IV HDF", &gr4[..]),
            ("GR IV Monochrome", &mono[..]),
        ] {
            for &(firmware, build) in builds {
                let props = PropsCamera {
                    model: Some(format!("RICOH {name}")),
                    firmware_version: Some(firmware.into()),
                };
                let (camera, _) =
                    installed_to_models("1.9.0", Some(&props), CameraModel::Gr3).unwrap();
                let found = target(camera.model, camera.monochrome, camera.firmware.as_deref());
                assert_eq!(found, Some(build), "{name} {firmware}");
                let released: Vec<String> = camera_for(camera.model)
                    .versions()
                    .into_iter()
                    .map(str::to_owned)
                    .collect();
                let shown = camera_for(camera.model).shown_versions(camera.monochrome, &released);
                assert_eq!(crate::domain::firmware_problem(&shown, firmware), None);
            }
        }
    }

    /// A write without an answer may still finish; a refused connection
    /// is a lost camera.
    #[test]
    fn a_write_without_an_answer_may_still_finish() {
        assert_eq!(
            written(ServiceError::Transport(TransportError::TimedOut)),
            LookError::Late
        );
        assert_eq!(
            written(ServiceError::Transport(TransportError::Failed(
                "refused".into()
            ))),
            LookError::ConnectionLost
        );
    }
}
