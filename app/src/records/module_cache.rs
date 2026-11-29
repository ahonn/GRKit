//! The phone's cache of the modules: the catalog, its icons, and the last
//! state of each camera in each language, so the app can show them without
//! a camera and read the catalog again only when its hash changes.

use std::{
    fs,
    path::{Path, PathBuf},
};

use super::{file_name, write_atomic};
use crate::domain::modules::{
    CatalogRead, ModuleCatalog, ModulesState, parse_module_catalog, parse_modules_state,
};

/// What the cache knows about an icon.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CachedIcon {
    Image(Vec<u8>),
    /// The camera has no icon for this module.
    Missing,
}

/// The cached catalog, icons, and state of one camera in one language.
#[derive(Clone, Debug)]
pub struct ModuleCache {
    dir: PathBuf,
}

impl ModuleCache {
    /// The cache in `dir` (`PhoneRecords::module_cache`).
    pub(super) fn at(dir: &Path) -> Self {
        Self {
            dir: dir.to_path_buf(),
        }
    }

    fn write(&self, path: &Path, bytes: &[u8]) {
        if let Err(error) = write_atomic(path, bytes) {
            log::warn!("Could not cache module data: {error}");
        }
    }

    /// The cached catalog. A catalog this app cannot read counts as none.
    pub fn catalog(&self) -> Option<ModuleCatalog> {
        let bytes = fs::read(self.dir.join("catalog.json")).ok()?;
        match parse_module_catalog(&bytes).ok()? {
            CatalogRead::Ready(catalog) => Some(catalog),
            CatalogRead::TooNew => None,
        }
    }

    /// Keep a new catalog. Its icons may differ, so the old ones go.
    pub fn save_catalog(&self, bytes: &[u8]) {
        let _ = fs::remove_dir_all(self.dir.join("icons"));
        self.write(&self.dir.join("catalog.json"), bytes);
    }

    pub fn state(&self) -> Option<ModulesState> {
        let bytes = fs::read(self.dir.join("state.json")).ok()?;
        parse_modules_state(&bytes).ok()
    }

    pub fn save_state(&self, state: &ModulesState) {
        if let Ok(bytes) = serde_json::to_vec(state) {
            self.write(&self.dir.join("state.json"), &bytes);
        }
    }

    fn icon_path(&self, id: &str) -> PathBuf {
        self.dir
            .join("icons")
            .join(format!("{}.png", file_name(id)))
    }

    /// The cached icon; an empty file records that the camera has none.
    pub fn icon(&self, id: &str) -> Option<CachedIcon> {
        let bytes = fs::read(self.icon_path(id)).ok()?;
        Some(if bytes.is_empty() {
            CachedIcon::Missing
        } else {
            CachedIcon::Image(bytes)
        })
    }

    pub fn save_icon(&self, id: &str, bytes: Option<&[u8]>) {
        self.write(&self.icon_path(id), bytes.unwrap_or_default());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_new_catalog_replaces_the_cached_one_and_its_icons() {
        let dir = std::env::temp_dir().join(format!("grkit-module-cache-{}", std::process::id()));
        let cache = ModuleCache::at(&dir);
        cache.save_catalog(br#"{"schema":1,"catalog":"aaaa","modules":[{"id":"A"}]}"#);
        cache.save_icon("A", Some(b"png"));
        cache.save_icon("B", None);
        assert_eq!(cache.catalog().unwrap().catalog, "aaaa");
        assert_eq!(cache.icon("A"), Some(CachedIcon::Image(b"png".to_vec())));
        assert_eq!(cache.icon("B"), Some(CachedIcon::Missing));

        cache.save_catalog(br#"{"schema":1,"catalog":"bbbb","modules":[]}"#);
        assert_eq!(cache.catalog().unwrap().catalog, "bbbb");
        assert_eq!(cache.icon("A"), None);

        // A catalog from a later format is not shown as data.
        cache.save_catalog(br#"{"schema":99,"catalog":"cccc"}"#);
        assert_eq!(cache.catalog(), None);
        fs::remove_dir_all(&dir).unwrap();
    }
}
