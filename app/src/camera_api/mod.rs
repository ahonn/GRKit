//! What the store reads and writes on the camera's service and the release
//! site. What the phone keeps is `records::PhoneRecords`.
//!
//! [`CameraApi`] is the one way in. [`HttpCamera`] talks to a real camera
//! over Wi-Fi; the demo camera
//! (`dev::FakeCamera`) answers the same requests from memory, so the store
//! has one flow for both. Finding, reaching and letting go of a camera is
//! the link's (`link::CameraLink`).
//!
//! The modules under it are the HTTP clients that [`HttpCamera`] hands each
//! request to: one module for each resource of the camera service, which
//! maps it to and from the wire (`grkit_protocol`) through the one
//! `client`, and the release site, over the phone's transport in
//! `platform`.

pub(crate) mod changes;
mod client;
mod http;
mod looks;
pub(crate) mod modules;
mod original;
mod photos;
mod recipes;
mod release;
pub(crate) mod service;
mod share;
mod site;
mod transport;
mod update;

use std::{
    path::PathBuf,
    rc::Rc,
    sync::{Arc, atomic::AtomicBool},
};

use grkit_core::release_index::{IndexPreset, ModuleInfo, VersionNotes};

pub use http::HttpCamera;
pub use modules::ModuleAccess;
pub use release::DownloadError;
pub use site::SiteError;
pub(crate) use transport::{camera_http_base, camera_request};

use crate::domain::{
    CameraModel, CameraStatus, Catalog, CatalogLook, LinkError, LookError, LooksSnapshot,
    PackageInfo, PackageResponse, ReleaseProblem, ServiceError, UpdateError, UpdateSnapshot,
    camera_settings::{CameraSettings, SettingChange},
    looks::LookChange,
    modules::{CatalogAnswer, ModuleAnswer, ModuleCatalog, ModuleChange, ModulesState},
    recipes::{RecipeChange, RecipeError, RecipesSnapshot},
};

/// An answer that comes later. It owns what it needs, so a task can await
/// it after the call that made it returns.
pub type Fut<T> = crate::domain::BoxFut<'static, T>;

/// What the camera answered, with the body it was read from: the store
/// keeps the body as the camera snapshot (`records::snapshot`).
#[derive(Clone, Debug, PartialEq)]
pub struct Fetched<T> {
    pub value: T,
    pub body: Vec<u8>,
}

/// Why the official Look catalog is not there.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CatalogProblem {
    /// The site has no catalog for this camera.
    Unsupported,
    /// The site did not answer, and the phone keeps no copy.
    Offline(SiteError),
}

/// The GRKit release that the site offers for a camera.
#[derive(Clone)]
pub struct ReleaseOffer {
    pub version: String,
    /// The notes of recent releases: display only.
    pub notes: Vec<VersionNotes>,
    /// The recipe presets of the site: display and settings only.
    pub presets: Vec<IndexPreset>,
    /// Upper estimate of the release files, before camera selections.
    pub bytes: u64,
    /// Read from the cache because the site gave nothing, and why: an
    /// update it offers is real, but it cannot say that none is newer.
    pub offline: Option<crate::domain::SiteFailure>,
    /// The official modules that this release signs, by ID.
    pub modules: Vec<(String, ModuleInfo)>,
    /// Assembles the update package of this release.
    pub package: Rc<dyn ReleasePackage>,
}

/// The update package of one release.
pub trait ReleasePackage {
    /// Download and assemble the package that keeps the modules that
    /// `before` names. `progress` hears 0..=1.
    fn download(
        &self,
        before: &PackageResponse,
        progress: Box<dyn Fn(f32)>,
    ) -> Fut<Result<Vec<u8>, DownloadError>>;
    /// Download the files that any package of this release can need, ahead
    /// of a connect. `progress` hears 0..=1.
    fn prefetch(&self, progress: Box<dyn Fn(f32)>) -> Fut<Result<(), String>>;
    /// Whether the phone holds every file that [`Self::prefetch`] downloads.
    fn cached(&self) -> bool;
}

/// The camera and the release site, as the store uses them. Each method
/// mirrors one request of the camera service or the site;
/// a change names the camera start (`boot_id`) that the phone read.
pub trait CameraApi {
    // The session.

    /// The camera and its GRKit, as a connect reads them.
    fn read_package(
        &self,
        fallback: CameraModel,
    ) -> Fut<Result<(CameraStatus, PackageInfo), LinkError>>;

    // Film Looks.

    fn looks(&self) -> Fut<Result<Fetched<LooksSnapshot>, LookError>>;
    /// The GRF of a camera Look whose list entry had `content_hash`.
    fn look_content(&self, id: &str, content_hash: &str) -> Fut<Result<Vec<u8>, LookError>>;
    fn change_look(&self, boot_id: &str, change: LookChange) -> Fut<Result<(), LookError>>;
    /// The catalog target of the camera firmware, and its official Looks.
    fn look_catalog(
        &self,
        model: CameraModel,
        monochrome: bool,
        firmware: Option<&str>,
    ) -> Fut<Result<(String, Catalog), CatalogProblem>>;
    fn catalog_file(&self, target: &str, look: &CatalogLook) -> Fut<Result<Vec<u8>, SiteError>>;
    /// The preview table of an official Look.
    fn preview_table(&self, target: &str, look: &CatalogLook) -> Fut<Result<Vec<u8>, SiteError>>;
    /// The preview table of the camera's own Standard.
    fn standard_table(&self, target: &str) -> Fut<Result<Vec<u8>, SiteError>>;

    // Recipes.

    fn recipes(&self) -> Fut<Result<Fetched<RecipesSnapshot>, RecipeError>>;
    fn change_recipe(
        &self,
        boot_id: &str,
        change: RecipeChange,
    ) -> Fut<Result<RecipesSnapshot, RecipeError>>;

    // Share links (`domain::share`).

    /// The short link of a share payload.
    fn create_share(
        &self,
        payload: Vec<u8>,
    ) -> Fut<Result<String, crate::domain::share::ShareError>>;
    /// The payload text of the short link `code`.
    fn resolve_share(&self, code: &str) -> Fut<Result<String, crate::domain::share::ShareError>>;

    // Modules.

    fn module_access(&self) -> Fut<Result<ModuleAccess, ServiceError>>;
    /// The catalog, naming the cached one so that an unchanged catalog
    /// costs no transfer.
    fn module_catalog(
        &self,
        language: &str,
        cached: Option<ModuleCatalog>,
    ) -> Fut<Result<CatalogAnswer, ServiceError>>;
    fn module_state(&self) -> Fut<Result<ModulesState, ServiceError>>;
    /// Up to `limit` photos of the card taken with the camera Look `id`,
    /// newest first, from the photo after `before`; `None` when the
    /// camera's GRKit does not list photos.
    fn look_photos(
        &self,
        _id: &str,
        _limit: usize,
        _before: Option<String>,
    ) -> Fut<Result<Option<grkit_protocol::photos::PhotosResponse>, ServiceError>> {
        Box::pin(async { Ok(None) })
    }
    /// Up to `limit` of the newest photos of the card, with any Look;
    /// `None` when the camera's GRKit does not list photos.
    fn newest_photos(
        &self,
        _limit: usize,
    ) -> Fut<Result<Option<grkit_protocol::photos::PhotosResponse>, ServiceError>> {
        Box::pin(async { Ok(None) })
    }
    /// The JPEG preview of the photo at `path`; `None` when it is gone.
    fn photo_preview(&self, _path: &str) -> Fut<Result<Option<Vec<u8>>, ServiceError>> {
        Box::pin(async { Ok(None) })
    }
    /// Write the original file of the photo at `path` (`folder/file`) to
    /// `dest`, telling `progress` the share received, from 0 to 1. A set
    /// `stop` ends it with `Interrupted`; a failure leaves no file.
    fn photo_original(
        &self,
        _path: &str,
        _dest: PathBuf,
        _progress: Rc<dyn Fn(f32)>,
        _stop: Arc<AtomicBool>,
    ) -> Fut<std::io::Result<()>> {
        Box::pin(async { Err(std::io::ErrorKind::Unsupported.into()) })
    }
    /// The icon tile of a module; `None` when it has none.
    fn module_icon(&self, id: &str) -> Fut<Result<Option<Vec<u8>>, ServiceError>>;
    fn change_modules(
        &self,
        boot_id: &str,
        change: ModuleChange,
    ) -> Fut<Result<ModuleAnswer, ServiceError>>;

    // GRKit settings.

    /// `None` for a GRKit from before the phone could change them.
    fn camera_settings(&self) -> Fut<Result<Option<CameraSettings>, ServiceError>>;
    fn change_camera_setting(
        &self,
        boot_id: &str,
        change: SettingChange,
    ) -> Fut<Result<CameraSettings, ServiceError>>;
    fn shutdown_picture_writable(&self) -> Fut<Result<bool, ServiceError>>;
    fn shutdown_picture(&self) -> Fut<Result<Option<Vec<u8>>, ServiceError>>;
    /// Put `jpeg` on the card, or remove the picture (`None`).
    fn put_shutdown_picture(
        &self,
        boot_id: &str,
        jpeg: Option<Vec<u8>>,
    ) -> Fut<Result<(), ServiceError>>;

    // Software.

    /// `online` false reads only the release that an earlier check kept.
    fn latest_release(
        &self,
        model: CameraModel,
        monochrome: bool,
        firmware: Option<&str>,
        online: bool,
    ) -> Fut<Result<ReleaseOffer, ReleaseProblem>>;
    /// The camera's update journal and package.
    fn update_snapshot(&self) -> Fut<Result<UpdateSnapshot, UpdateError>>;
    /// The package, with the camera that the props name.
    fn update_package(&self) -> Fut<Result<PackageResponse, UpdateError>>;
    /// The camera start that the phone reads now.
    fn boot_id(&self) -> Fut<Result<String, UpdateError>>;
    /// Free bytes on the card, when the camera reports them.
    fn free_bytes(&self) -> Fut<Option<u64>>;
    /// Stage the update package `body` on the card.
    fn stage_update(&self, body: Vec<u8>, boot_id: &str) -> Fut<Result<(), UpdateError>>;
    /// Cancel the update that waits on the card.
    fn cancel_update(&self, boot_id: &str) -> Fut<Result<(), UpdateError>>;
}
