use super::*;

impl AppState {
    /// The saved camera that the shown data and the draft were taken for
    /// (`adopt_module_cache`).
    pub(in crate::store) fn adopted_camera(self) -> Option<String> {
        self.modules
            .owner
            .with(|o| o.as_ref().map(|(camera, _)| camera.clone()))
    }

    pub(super) fn module_owner(self) -> ModuleKey {
        let camera = self
            .remembered()
            .map_or_else(|| "camera".to_owned(), |c| c.peripheral_id.to_string());
        (camera, app_language().to_owned())
    }

    /// Drop data of another camera or language, and show what the cache holds
    /// for this one until the camera answers.
    pub(super) fn adopt_module_cache(self) -> Option<ModuleCache> {
        let owner = self.module_owner();
        let cache = self.records().module_cache(&owner.0, &owner.1);
        if self.modules.owner.with(|o| o.as_ref() != Some(&owner)) {
            self.load_module_draft(&owner.0);
            self.modules.owner.set(Some(owner.clone()));
            self.modules
                .catalog
                .keep(owner.clone(), cache.as_ref().and_then(ModuleCache::catalog));
            self.modules
                .state
                .keep(owner, cache.as_ref().and_then(ModuleCache::state));
            self.modules.icons.set(BTreeMap::new());
            if let Some(cache) = &cache {
                self.load_cached_icons(cache);
            }
        }
        cache
    }

    pub(super) fn load_cached_icons(self, cache: &ModuleCache) {
        let Some(catalog) = self.module_catalog() else {
            return;
        };
        let icons = catalog
            .modules
            .iter()
            .filter_map(|module| match cache.icon(&module.id)? {
                CachedIcon::Image(bytes) => Some((module.id.clone(), pixel_icon_svg(&bytes)?)),
                CachedIcon::Missing => None,
            })
            .collect();
        if self.modules.icons.with(|shown| *shown != icons) {
            self.modules.icons.set(icons);
        }
    }

    /// Fetch the icons the cache does not hold, one at a time. A module the
    /// camera had no icon for is asked again: a camera can answer so while
    /// its runtime still starts. Without a cache, each icon is fetched.
    pub(super) async fn fetch_module_icons(
        self,
        cache: Option<&ModuleCache>,
        session: crate::store::session::Session,
    ) {
        let Some(catalog) = self.module_catalog() else {
            return;
        };
        let api = self.api();
        for module in &catalog.modules {
            if cache
                .is_some_and(|cache| matches!(cache.icon(&module.id), Some(CachedIcon::Image(_))))
            {
                continue;
            }
            let icon = match api.module_icon(&module.id).await {
                Ok(icon) => icon,
                Err(error) if error.is_transport() => return,
                // Not recorded: a later read tries again.
                Err(_) => continue,
            };
            if !self.in_session(session) {
                return;
            }
            let uri = icon.as_deref().and_then(pixel_icon_svg);
            if let Some(cache) = cache {
                cache.save_icon(
                    &module.id,
                    uri.is_some().then_some(icon.as_deref()).flatten(),
                );
            }
            if let Some(uri) = uri {
                self.modules.icons.update(|icons| {
                    icons.insert(module.id.clone(), uri);
                });
            }
        }
    }
}
