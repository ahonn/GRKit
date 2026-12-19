//! Camera software requests over HTTP (`/v1/update`). The store runs one at
//! a time. A mutation names the camera start that the phone read
//! (`X-GRKit-Boot-Id`) and is never replayed automatically: after an unknown
//! result the phone reads the resource again.
use super::client::{ServiceClient, decode};
use crate::domain::{
    JournalState, PackageResponse, PropsResponse, SoftwareRequestSummary, UpdateError,
    UpdateResource, UpdateSnapshot, service::ProblemCode, stage_error, waits,
};
use crate::strings::tr;
use grkit_protocol::routes;
use std::time::Duration;

const READ: ServiceClient = ServiceClient::new(Duration::from_secs(5));
/// The camera checks and writes the whole package before it answers.
const STAGE: ServiceClient = ServiceClient::new(Duration::from_secs(180));
const CANCEL: ServiceClient = ServiceClient::new(Duration::from_secs(15));

/// `GET path` as `T`. A 503 is a card that another request holds, or one
/// that is not ready yet.
async fn read<T: serde::de::DeserializeOwned>(path: &str) -> Result<T, UpdateError> {
    match READ.get(path).await {
        Ok(response) => Ok(decode(&response)?),
        Err(error) if error.code() == Some(ProblemCode::CardBusy) => Err(UpdateError::CardBusy),
        Err(error) if error.status() == Some(503) => {
            Err(UpdateError::Service(tr("error.card_ready_body", &[])))
        }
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
/// request already waits, the resource tells whether this package waits now:
/// a request of another phone or the website is not this one.
pub async fn stage(body: Vec<u8>, boot_id: &str) -> Result<(), UpdateError> {
    let package_sha256 = grkit_core::packaging::sha256(&body);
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
    if waiting
        .as_ref()
        .is_some_and(|request| waits(request) && request.package_sha256 == package_sha256)
    {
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
        return Err(UpdateError::Service(tr("service.error.pending_body", &[])));
    }
    Ok(())
}

/// Free bytes on the card, when the camera reports them.
pub async fn free_bytes() -> Option<u64> {
    let props: PropsResponse = read(routes::PROPS).await.ok()?;
    props.storage?.free_bytes
}
