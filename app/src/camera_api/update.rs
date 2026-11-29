//! Camera software requests over HTTP (`/v1/update`). The store runs one at
//! a time. A mutation names the camera start that the phone read
//! (`X-GRKit-Boot-Id`) and is never replayed automatically: after an unknown
//! result the phone reads the resource again.
use super::client::{ServiceClient, decode};
use crate::domain::{
    JournalState, PackageResponse, PropsResponse, SoftwareRequestSummary, UpdateError,
    UpdateIntent, UpdateResource, UpdateSnapshot, service::ProblemCode, stage_error, waits,
};
use grkit_protocol::routes;
use nsh_core::prelude::data_dir;
use std::{fs, time::Duration};

const READ: ServiceClient = ServiceClient::new(Duration::from_secs(5));
/// The camera checks and writes the whole package before it answers.
const STAGE: ServiceClient = ServiceClient::new(Duration::from_secs(180));
const CANCEL: ServiceClient = ServiceClient::new(Duration::from_secs(15));

/// `GET path` as `T`. A 503 is a card that is not ready yet.
async fn read<T: serde::de::DeserializeOwned>(path: &str) -> Result<T, UpdateError> {
    match READ.get(path).await {
        Ok(response) => Ok(decode(&response)?),
        Err(error) if error.status() == Some(503) => Err(UpdateError::Service(
            "The card is not ready. Try again.".into(),
        )),
        Err(error) => Err(error.into()),
    }
}

pub async fn snapshot() -> Result<UpdateSnapshot, UpdateError> {
    let resource: UpdateResource = read(routes::UPDATE).await?;
    let installed = resource.inventory.package;
    let list = |ids: Vec<String>| Some(serde_json::json!(ids));
    let package = PackageResponse {
        version: installed.version,
        modules: list(installed.modules),
        effects: list(installed.effects),
        left_out: list(installed.left_out),
        camera: None,
    };
    Ok(UpdateSnapshot {
        state: resource.inventory.state,
        package,
        request: resource.request,
    })
}

pub async fn package() -> Result<PackageResponse, UpdateError> {
    let mut package = snapshot().await?.package;
    if let Ok(response) = READ.get(routes::PROPS).await
        && let Ok(props) = decode::<PropsResponse>(&response)
    {
        package.camera = props.camera.map(|camera| crate::domain::PackageCamera {
            model: camera.model,
            firmware: camera.firmware_version,
        });
        if package.version.is_none() {
            package.version = props.grkit.version;
        }
    }
    Ok(package)
}

/// The camera start that the phone reads now. A software request names it,
/// so a request after a restart of the camera is refused.
pub async fn boot_id() -> Result<String, UpdateError> {
    let props: PropsResponse = read(routes::PROPS).await?;
    Ok(props.boot_id)
}

/// Stage an update with the package `body`. The camera checks and writes the
/// whole package before it answers. When the answer does not arrive, or a
/// request already waits, the resource tells whether an update waits now.
pub async fn stage(body: Vec<u8>, boot_id: &str) -> Result<(), UpdateError> {
    let headers = vec![("Content-Type", "application/zip".to_owned())];
    let error = match STAGE
        .send("PUT", routes::UPDATE, body, headers, Some(boot_id))
        .await
    {
        Ok(_) => return Ok(()),
        Err(error) => error,
    };
    let unknown = error.is_transport() || error.code() == Some(ProblemCode::SoftwarePending);
    let error = stage_error(error);
    if !unknown {
        return Err(error);
    }
    let waiting = snapshot().await.ok().and_then(|s| s.request);
    if waiting.as_ref().is_some_and(waits) {
        Ok(())
    } else {
        Err(error)
    }
}

/// Cancel the update that waits on the card, then check that the camera
/// journal no longer has one.
pub async fn cancel(boot_id: &str) -> Result<(), UpdateError> {
    match CANCEL
        .send_json::<()>("POST", routes::UPDATE_CANCEL, None, Some(boot_id))
        .await
    {
        Ok(response) => {
            let cancelled: SoftwareRequestSummary = decode(&response)?;
            log::info!(
                "Cancelled {} request {}: {:?}",
                cancelled.domain,
                cancelled.request_id,
                cancelled.status
            );
        }
        // Nothing waits, as after a cancel whose answer was lost: the
        // journal decides.
        Err(error) if error.code() == Some(ProblemCode::NoSoftwareRequest) => {}
        Err(error) => return Err(error.into()),
    }
    if snapshot().await?.state != JournalState::None {
        return Err(UpdateError::Service(
            "The camera still has a pending update.".into(),
        ));
    }
    Ok(())
}

/// Free bytes on the card, when the camera reports them.
pub async fn free_bytes() -> Option<u64> {
    let props: PropsResponse = read(routes::PROPS).await.ok()?;
    props.storage?.free_bytes
}

fn seen_path() -> Option<std::path::PathBuf> {
    Some(data_dir()?.join("seen_versions.json"))
}

fn seen_versions() -> std::collections::BTreeMap<String, String> {
    seen_path()
        .and_then(|path| fs::read(path).ok())
        .and_then(|bytes| serde_json::from_slice(&bytes).ok())
        .unwrap_or_default()
}

/// The GRKit version this phone last saw on the camera `camera_id`.
pub fn seen_version(camera_id: &str) -> Option<String> {
    seen_versions().remove(camera_id)
}

pub fn save_seen_version(camera_id: &str, version: &str) {
    let mut versions = seen_versions();
    if versions.get(camera_id).map(String::as_str) == Some(version) {
        return;
    }
    versions.insert(camera_id.to_owned(), version.to_owned());
    if let (Some(path), Ok(bytes)) = (seen_path(), serde_json::to_vec(&versions)) {
        if let Some(dir) = path.parent() {
            let _ = fs::create_dir_all(dir);
        }
        let _ = fs::write(path, bytes);
    }
}

pub fn load_intent() -> Option<UpdateIntent> {
    serde_json::from_slice(&fs::read(data_dir()?.join("pending_update.json")).ok()?).ok()
}

pub fn save_intent(intent: &UpdateIntent) -> Result<(), UpdateError> {
    let save = || -> Result<(), Box<dyn std::error::Error>> {
        let dir = data_dir().ok_or("App storage is unavailable")?;
        fs::create_dir_all(&dir)?;
        let temporary = dir.join("pending_update.tmp");
        fs::write(&temporary, serde_json::to_vec(intent)?)?;
        fs::rename(temporary, dir.join("pending_update.json"))?;
        Ok(())
    };
    save().map_err(|_| {
        UpdateError::Service("Could not save update recovery information. Try again.".into())
    })
}

pub fn clear_intent() {
    if let Some(dir) = data_dir() {
        let _ = fs::remove_file(dir.join("pending_update.json"));
    }
}
