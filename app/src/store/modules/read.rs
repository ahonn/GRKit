use super::*;

impl AppState {
    /// Read what the camera tab or the Modules page shows: the whole catalog
    /// with the page, else what runs (`refresh_module_state`).
    pub(super) fn refresh_modules_shown(self) {
        if self.modules_page_open() {
            self.refresh_modules();
        } else {
            self.refresh_module_state();
        }
    }

    pub fn refresh_modules(self) {
        if !self.camera_online() || self.modules.read.loading() {
            return;
        }
        let cache = self.adopt_module_cache();
        let language = app_language();
        let api = self.api();
        let read = {
            let cache = cache.clone();
            async move { read_modules(&api, language, cache).await }
        };
        self.read_in_session(
            self.modules.read,
            self.modules.slot,
            read,
            move |result, fresh| match result {
                Ok(ModulesRead::Blocked(block)) => {
                    self.modules.block.set(Some(block));
                    self.modules.writable.set(false);
                    self.modules.error.set(None);
                }
                Ok(ModulesRead::Ready {
                    catalog,
                    state,
                    access,
                }) => {
                    self.modules.block.set(None);
                    self.modules.catalog.set(self.module_owner(), catalog);
                    self.take_module_read(access, state, fresh, cache.as_ref());
                    // A change that runs reads when it ends; one that ended,
                    // or one on the camera, may have found this read running.
                    if !fresh && !self.modules.slot.is_busy() {
                        self.refresh_modules();
                    }
                    if let Some(cache) = &cache {
                        self.load_cached_icons(cache);
                    }
                    let session = self.session();
                    self.run(async move {
                        self.fetch_module_icons(cache.as_ref(), session).await;
                    });
                }
                Err(error) => {
                    app_warn!("Could not read modules: {error:?}");
                    self.modules.error.set(Some(error));
                }
            },
        );
    }

    /// Take a read of the camera's modules: the boot that changes name,
    /// whether the camera takes them, and the state, unless the read is not
    /// `fresh`: a change or a newer read has the newer state.
    fn take_module_read(
        self,
        access: ModuleAccess,
        state: ModulesState,
        fresh: bool,
        cache: Option<&ModuleCache>,
    ) {
        self.modules.error.set(None);
        self.modules.boot_id.set(Some(access.boot_id));
        self.modules.writable.set(access.write);
        if fresh {
            if let Some(cache) = cache {
                cache.save_state(&state);
            }
            self.set_module_state(state);
        }
    }

    /// Read what runs on the camera, without its catalog: the tabs follow it
    /// from the first screen on.
    pub(in crate::store) fn refresh_module_state(self) {
        if !self.camera_online() || self.modules.read.loading() {
            return;
        }
        // Not a read of the page: it does not hold `loading`. A read that
        // starts after it has the newer state.
        let Some(ticket) = self.modules.read.begin_aside(self.modules.slot) else {
            return;
        };
        let cache = self.adopt_module_cache();
        let api = self.api();
        let read = async move {
            let access = api.module_access().await?;
            if !access.read {
                return Ok(None);
            }
            let state = api.module_state().await?;
            Ok::<_, ServiceError>(Some((access, state)))
        };
        self.run_in_session(read, move |result| {
            let (access, state) = match result {
                Ok(Some(read)) => read,
                Ok(None) => return,
                // A failed read says so on the home row instead of reading
                // on there.
                Err(error) => {
                    self.modules.error.set(Some(error));
                    return;
                }
            };
            let fresh = self.modules.read.end_aside(ticket, self.modules.slot);
            self.take_module_read(access, state, fresh, cache.as_ref());
            // The home row and the way to turn a feature on name the
            // modules, so a camera without a cached catalog reads it.
            if self.module_catalog().is_none() {
                self.refresh_modules();
            }
        });
    }
}

enum ModulesRead {
    Blocked(ModulesBlock),
    Ready {
        catalog: ModuleCatalog,
        state: ModulesState,
        access: ModuleAccess,
    },
}

/// Read what the camera can do, its catalog (through the cache), and its
/// state.
async fn read_modules(
    api: &Rc<dyn CameraApi>,
    language: &'static str,
    cache: Option<ModuleCache>,
) -> Result<ModulesRead, ServiceError> {
    let access = api.module_access().await?;
    if !access.read {
        return Ok(ModulesRead::Blocked(ModulesBlock::Unsupported));
    }
    let cached = cache.as_ref().and_then(ModuleCache::catalog);
    let catalog = match api.module_catalog(language, cached).await {
        Ok(CatalogAnswer::Fresh(catalog, bytes)) => {
            if let Some(cache) = &cache {
                cache.save_catalog(&bytes);
            }
            catalog
        }
        Ok(CatalogAnswer::Cached(catalog)) => catalog,
        Ok(CatalogAnswer::TooNew) => return Ok(ModulesRead::Blocked(ModulesBlock::AppTooOld)),
        // The capability said yes, but this GRKit has no such route.
        Err(error) if error.status() == Some(404) => {
            return Ok(ModulesRead::Blocked(ModulesBlock::Unsupported));
        }
        Err(error) => return Err(error),
    };
    let state = api.module_state().await?;
    Ok(ModulesRead::Ready {
        catalog,
        state,
        access,
    })
}
