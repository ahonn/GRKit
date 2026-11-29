//! Module settings, GRKit settings, and the Shutdown Screen picture over
//! HTTP. The phone's cache of the modules is a record
//! (`records::ModuleCache`).

use std::time::Duration;

use grkit_protocol::{
    modules::{ModuleOrder, ModulePatch},
    props::PropsResponse,
    routes,
};

use super::client::{ServiceClient, decode};
use crate::domain::{
    camera_settings::{CameraSettings, SettingChange, parse_camera_settings},
    modules::{
        CatalogAnswer, ModuleAnswer, ModuleCatalog, ModuleChange, ModulesState, catalog_answer,
        parse_module_patch, parse_modules_state,
    },
    service::ServiceError,
};

const CLIENT: ServiceClient = ServiceClient::new(Duration::from_secs(15));
const ICON_LIMIT: usize = 64 * 1024;

/// What `GET /v1/props` says about module settings.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ModuleAccess {
    pub read: bool,
    pub write: bool,
    pub boot_id: String,
}

/// A module ID as one URL path segment.
fn segment(id: &str) -> String {
    let mut out = String::with_capacity(id.len());
    for byte in id.bytes() {
        if byte.is_ascii_alphanumeric() || b"-._~".contains(&byte) {
            out.push(byte as char);
        } else {
            out.push_str(&format!("%{byte:02X}"));
        }
    }
    out
}

/// A 404 answer: the camera has no such thing.
fn missing(error: &ServiceError) -> bool {
    error.status() == Some(404)
}

async fn props() -> Result<PropsResponse, ServiceError> {
    decode(&CLIENT.get(routes::PROPS).await?)
}

/// Whether this GRKit serves module settings. A GRKit from before them has
/// no such capability.
pub async fn access() -> Result<ModuleAccess, ServiceError> {
    let props = props().await?;
    let capability = props.capabilities.module_settings;
    Ok(ModuleAccess {
        read: capability.read,
        write: capability.write,
        boot_id: props.boot_id,
    })
}

/// Read the catalog, naming the cached one so an unchanged catalog costs no
/// transfer.
pub async fn catalog(
    language: &str,
    cached: Option<ModuleCatalog>,
) -> Result<CatalogAnswer, ServiceError> {
    let mut headers = Vec::new();
    if let Some(cached) = &cached {
        headers.push(("If-None-Match", format!("\"{}\"", cached.catalog)));
    }
    let path = format!("{}?language={language}", routes::MODULES_CATALOG);
    let response = CLIENT.send("GET", &path, Vec::new(), headers, None).await?;
    let status = response.status();
    catalog_answer(status, response.body, cached)
}

pub async fn state() -> Result<ModulesState, ServiceError> {
    let response = CLIENT.get(routes::MODULES_PARAMS).await?;
    parse_modules_state(&response.body).map_err(ServiceError::Decode)
}

/// The icon of a module; `None` when it has no tile.
pub async fn icon(id: &str) -> Result<Option<Vec<u8>>, ServiceError> {
    match CLIENT.get(&routes::module_icon(&segment(id))).await {
        Ok(response) => Ok((response.body.len() <= ICON_LIMIT).then_some(response.body)),
        Err(error) if missing(&error) => Ok(None),
        Err(error) => Err(error),
    }
}

/// Send one change; the answer is what the camera has after it.
pub async fn change(boot_id: &str, change: ModuleChange) -> Result<ModuleAnswer, ServiceError> {
    let boot_id = Some(boot_id);
    match change {
        ModuleChange::Patch(id, patch) => {
            let path = routes::module_params(&segment(&id));
            let response = CLIENT
                .send_json::<ModulePatch>("PATCH", &path, Some(&patch), boot_id)
                .await?;
            let (module, revision) =
                parse_module_patch(&response.body).map_err(ServiceError::Decode)?;
            Ok(ModuleAnswer::Module(module, revision))
        }
        // The ADJ order of the orderable modules.
        ModuleChange::Order(modules) => {
            let body = ModuleOrder { modules };
            let response = CLIENT
                .send_json("PUT", routes::MODULES_ORDER, Some(&body), boot_id)
                .await?;
            Ok(ModuleAnswer::State(
                parse_modules_state(&response.body).map_err(ServiceError::Decode)?,
            ))
        }
        // The layout of ADJ: the toolbar, the GRK root, and the hidden
        // modules.
        ModuleChange::Layout(layout) => {
            let response = CLIENT
                .send_json("PUT", routes::MODULES_LAYOUT, Some(&layout), boot_id)
                .await?;
            Ok(ModuleAnswer::State(
                parse_modules_state(&response.body).map_err(ServiceError::Decode)?,
            ))
        }
    }
}

/// The GRKit settings of the camera's MENU, or `None` for a GRKit from
/// before the phone could change them.
pub async fn camera_settings() -> Result<Option<CameraSettings>, ServiceError> {
    let response = match CLIENT.get(routes::SETTINGS).await {
        Ok(response) => response,
        Err(error) if matches!(error.status(), Some(404 | 405)) => return Ok(None),
        Err(error) => return Err(error),
    };
    parse_camera_settings(&response.body)
        .map(Some)
        .map_err(ServiceError::Decode)
}

/// Change one GRKit setting. The answer is every setting as the camera has
/// them.
pub async fn patch_camera_setting(
    boot_id: &str,
    change: SettingChange,
) -> Result<CameraSettings, ServiceError> {
    let response = CLIENT
        .send_json(
            "PATCH",
            routes::SETTINGS,
            Some(&change.body()),
            Some(boot_id),
        )
        .await?;
    parse_camera_settings(&response.body).map_err(ServiceError::Decode)
}

/// Whether this GRKit takes a picture of Shutdown Screen from the phone.
pub async fn shutdown_picture_writable() -> Result<bool, ServiceError> {
    Ok(props().await?.capabilities.shutdown_picture.write)
}

/// The picture of Shutdown Screen on the card, or `None` without one.
pub async fn shutdown_picture() -> Result<Option<Vec<u8>>, ServiceError> {
    match CLIENT.get(routes::SHUTDOWN_PICTURE).await {
        Ok(response) => Ok(Some(response.body)),
        Err(error) if missing(&error) => Ok(None),
        Err(error) => Err(error),
    }
}

/// Put `jpeg` on the card as the picture of Shutdown Screen, or remove it
/// (`None`). The camera shows it after its next start.
pub async fn put_shutdown_picture(
    boot_id: &str,
    jpeg: Option<Vec<u8>>,
) -> Result<(), ServiceError> {
    let (method, body, headers) = match jpeg {
        Some(bytes) => (
            "PUT",
            bytes,
            vec![("Content-Type", "image/jpeg".to_owned())],
        ),
        None => ("DELETE", Vec::new(), Vec::new()),
    };
    CLIENT
        .send(
            method,
            routes::SHUTDOWN_PICTURE,
            body,
            headers,
            Some(boot_id),
        )
        .await?;
    Ok(())
}
