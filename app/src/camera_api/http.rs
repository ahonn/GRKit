//! [`CameraApi`] over the camera's HTTP service and the release site. Each method hands its request to
//! its client module in `camera_api`, which maps it to the wire.

use std::rc::Rc;

use super::{CameraApi, CatalogProblem, Fetched, Fut, ReleaseOffer, ReleasePackage, SiteError};
use super::{looks, modules, recipes, release, service, update};
use crate::camera_api::{DownloadError, ModuleAccess};
use crate::domain::{
    CameraModel, CameraStatus, Catalog, CatalogLook, LinkError, LookError, LooksSnapshot,
    PackageInfo, PackageResponse, ReleaseProblem, ServiceError, UpdateError, UpdateSnapshot,
    camera_settings::{CameraSettings, SettingChange},
    looks::LookChange,
    modules::{CatalogAnswer, ModuleAnswer, ModuleCatalog, ModuleChange, ModulesState},
    recipes::{RecipeChange, RecipeError, RecipesSnapshot},
};

/// A real camera, reached at `camera_http_base`.
#[derive(Clone, Copy, Debug, Default)]
pub struct HttpCamera;

/// A release that the site signed, as `release` read it.
struct SiteRelease(Rc<release::Release>);

impl ReleasePackage for SiteRelease {
    fn download(
        &self,
        before: &PackageResponse,
        progress: Box<dyn Fn(f32)>,
    ) -> Fut<Result<Vec<u8>, DownloadError>> {
        let release = self.0.clone();
        let before = before.clone();
        Box::pin(async move { release::download(&release, &before, progress).await })
    }

    fn prefetch(&self, progress: Box<dyn Fn(f32)>) -> Fut<Result<(), String>> {
        let release = self.0.clone();
        Box::pin(async move {
            release::prefetch(&release, progress)
                .await
                .map_err(|error| error.to_string())
        })
    }

    fn cached(&self) -> bool {
        release::cached(&self.0)
    }
}

impl CameraApi for HttpCamera {
    fn read_package(
        &self,
        fallback: CameraModel,
    ) -> Fut<Result<(CameraStatus, PackageInfo), LinkError>> {
        Box::pin(service::read_package(fallback))
    }

    fn looks(&self) -> Fut<Result<Fetched<LooksSnapshot>, LookError>> {
        Box::pin(looks::list())
    }

    fn look_content(&self, id: &str, content_hash: &str) -> Fut<Result<Vec<u8>, LookError>> {
        let (id, hash) = (id.to_owned(), content_hash.to_owned());
        Box::pin(async move { looks::content(&id, &hash).await })
    }

    fn change_look(&self, boot_id: &str, change: LookChange) -> Fut<Result<(), LookError>> {
        let boot_id = boot_id.to_owned();
        Box::pin(async move { looks::change(&boot_id, change).await })
    }

    fn look_catalog(
        &self,
        model: CameraModel,
        monochrome: bool,
        firmware: Option<&str>,
    ) -> Fut<Result<(String, Catalog), CatalogProblem>> {
        let target = looks::target(model, monochrome, firmware);
        Box::pin(async move {
            let target = target.ok_or(CatalogProblem::Unsupported)?;
            looks::catalog(target)
                .await
                .map(|catalog| (target.to_owned(), catalog))
                .map_err(CatalogProblem::Offline)
        })
    }

    fn catalog_file(&self, target: &str, look: &CatalogLook) -> Fut<Result<Vec<u8>, SiteError>> {
        let (target, look) = (target.to_owned(), look.clone());
        Box::pin(async move { looks::catalog_file(&target, &look).await })
    }

    fn preview_table(&self, target: &str, look: &CatalogLook) -> Fut<Result<Vec<u8>, SiteError>> {
        let (target, look) = (target.to_owned(), look.clone());
        Box::pin(async move { looks::preview_table(&target, &look).await })
    }

    fn standard_table(&self, target: &str) -> Fut<Result<Vec<u8>, SiteError>> {
        let target = target.to_owned();
        Box::pin(async move { looks::standard_table(&target).await })
    }

    fn recipes(&self) -> Fut<Result<Fetched<RecipesSnapshot>, RecipeError>> {
        Box::pin(recipes::list())
    }

    fn change_recipe(
        &self,
        boot_id: &str,
        change: RecipeChange,
    ) -> Fut<Result<RecipesSnapshot, RecipeError>> {
        let boot_id = boot_id.to_owned();
        Box::pin(async move { recipes::change(&boot_id, change).await })
    }

    fn create_share(
        &self,
        payload: Vec<u8>,
    ) -> Fut<Result<String, crate::domain::share::ShareError>> {
        Box::pin(super::share::create(payload))
    }

    fn resolve_share(&self, code: &str) -> Fut<Result<String, crate::domain::share::ShareError>> {
        let code = code.to_owned();
        Box::pin(async move { super::share::resolve(&code).await })
    }

    fn module_access(&self) -> Fut<Result<ModuleAccess, ServiceError>> {
        Box::pin(modules::access())
    }

    fn module_catalog(
        &self,
        language: &str,
        cached: Option<ModuleCatalog>,
    ) -> Fut<Result<CatalogAnswer, ServiceError>> {
        let language = language.to_owned();
        Box::pin(async move { modules::catalog(&language, cached).await })
    }

    fn module_state(&self) -> Fut<Result<ModulesState, ServiceError>> {
        Box::pin(modules::state())
    }

    fn look_photos(
        &self,
        id: &str,
        limit: usize,
        before: Option<String>,
    ) -> Fut<Result<Option<grkit_protocol::photos::PhotosResponse>, ServiceError>> {
        let id = id.to_owned();
        Box::pin(async move { super::photos::of_look(&id, limit, before.as_deref()).await })
    }

    fn newest_photos(
        &self,
        limit: usize,
    ) -> Fut<Result<Option<grkit_protocol::photos::PhotosResponse>, ServiceError>> {
        Box::pin(super::photos::newest(limit))
    }

    fn photo_preview(&self, path: &str) -> Fut<Result<Option<Vec<u8>>, ServiceError>> {
        let path = path.to_owned();
        Box::pin(async move { super::photos::preview(&path).await })
    }

    fn photo_original(
        &self,
        path: &str,
        dest: std::path::PathBuf,
        progress: std::rc::Rc<dyn Fn(f32)>,
        stop: std::sync::Arc<std::sync::atomic::AtomicBool>,
    ) -> Fut<std::io::Result<()>> {
        let url = format!("{}/{path}", super::original::photos_base());
        let events = super::original::start(url, dest, stop);
        Box::pin(async move {
            while let Ok(event) = events.recv().await {
                match event {
                    super::original::Event::Received(received, Some(length)) if length > 0 => {
                        progress((received as f32 / length as f32).min(1.0));
                    }
                    super::original::Event::Received(..) => {}
                    super::original::Event::Done(result) => return result,
                }
            }
            Err(std::io::ErrorKind::BrokenPipe.into())
        })
    }

    fn module_icon(&self, id: &str) -> Fut<Result<Option<Vec<u8>>, ServiceError>> {
        let id = id.to_owned();
        Box::pin(async move { modules::icon(&id).await })
    }

    fn change_modules(
        &self,
        boot_id: &str,
        change: ModuleChange,
    ) -> Fut<Result<ModuleAnswer, ServiceError>> {
        let boot_id = boot_id.to_owned();
        Box::pin(async move { modules::change(&boot_id, change).await })
    }

    fn camera_settings(&self) -> Fut<Result<Option<CameraSettings>, ServiceError>> {
        Box::pin(modules::camera_settings())
    }

    fn change_camera_setting(
        &self,
        boot_id: &str,
        change: SettingChange,
    ) -> Fut<Result<CameraSettings, ServiceError>> {
        let boot_id = boot_id.to_owned();
        Box::pin(async move { modules::patch_camera_setting(&boot_id, change).await })
    }

    fn shutdown_picture_writable(&self) -> Fut<Result<bool, ServiceError>> {
        Box::pin(modules::shutdown_picture_writable())
    }

    fn shutdown_picture(&self) -> Fut<Result<Option<Vec<u8>>, ServiceError>> {
        Box::pin(modules::shutdown_picture())
    }

    fn put_shutdown_picture(
        &self,
        boot_id: &str,
        jpeg: Option<Vec<u8>>,
    ) -> Fut<Result<(), ServiceError>> {
        let boot_id = boot_id.to_owned();
        Box::pin(async move { modules::put_shutdown_picture(&boot_id, jpeg).await })
    }

    fn latest_release(
        &self,
        model: CameraModel,
        monochrome: bool,
        firmware: Option<&str>,
        online: bool,
    ) -> Fut<Result<ReleaseOffer, ReleaseProblem>> {
        let firmware = firmware.map(str::to_owned);
        Box::pin(async move {
            let release = release::latest(model, monochrome, firmware.as_deref(), online).await?;
            Ok(ReleaseOffer {
                version: release.version.clone(),
                notes: release.notes.clone(),
                presets: release.presets.clone(),
                bytes: release.bytes,
                offline: release.offline,
                modules: release.official_modules(),
                package: Rc::new(SiteRelease(Rc::new(release))),
            })
        })
    }

    fn update_snapshot(&self) -> Fut<Result<UpdateSnapshot, UpdateError>> {
        Box::pin(update::snapshot())
    }

    fn update_package(&self) -> Fut<Result<PackageResponse, UpdateError>> {
        Box::pin(update::package())
    }

    fn boot_id(&self) -> Fut<Result<String, UpdateError>> {
        Box::pin(update::boot_id())
    }

    fn free_bytes(&self) -> Fut<Option<u64>> {
        Box::pin(update::free_bytes())
    }

    fn stage_update(&self, body: Vec<u8>, boot_id: &str) -> Fut<Result<(), UpdateError>> {
        let boot_id = boot_id.to_owned();
        Box::pin(async move { update::stage(body, &boot_id).await })
    }

    fn cancel_update(&self, boot_id: &str) -> Fut<Result<(), UpdateError>> {
        let boot_id = boot_id.to_owned();
        Box::pin(async move { update::cancel(&boot_id).await })
    }
}
