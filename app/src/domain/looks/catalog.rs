//! The official Looks of the site catalog, in the shapes of the site
//! (`site::CATALOG_SCHEMA`).

use grkit_core::cover::Cover;
use serde::Deserialize;

use super::{LookGroup, group_of};

/// One official Look of the site catalog for a firmware target.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct CatalogLook {
    pub id: String,
    pub name: String,
    pub monochrome: bool,
    /// File name under `effects/<target>/`.
    pub file: String,
    pub sha256: String,
    /// The cover JSON of the Look file, when the Look has a film cover.
    #[serde(default)]
    pub cover: Option<serde_json::Value>,
    /// The Look's preview table under `effects/<target>/`, for the sample
    /// photo (`domain::look_preview`).
    #[serde(default)]
    pub preview: Option<String>,
    /// The film group as the catalog names it ([`CatalogLook::group`]).
    #[serde(default)]
    pub group: Option<String>,
}

impl CatalogLook {
    /// The film group: the catalog's, else the one the app knows for the
    /// ID ([`group_of`]).
    pub fn group(&self) -> LookGroup {
        self.group
            .as_deref()
            .and_then(LookGroup::from_site)
            .unwrap_or_else(|| group_of(&self.id, self.monochrome))
    }

    /// The cover of the catalog, when this app can read it.
    pub fn film_cover(&self) -> Option<Cover> {
        self.cover
            .as_ref()
            .and_then(|cover| Cover::from_json(cover).ok())
    }

    /// The cover the phone shows: the catalog's, else the default one.
    pub fn shown_cover(&self) -> Cover {
        self.film_cover()
            .unwrap_or_else(|| Cover::for_name(&self.name))
    }
}

/// The site catalog of one firmware target.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct Catalog {
    pub target: String,
    /// The camera's base gamma: imports fit to it.
    pub base_gamma: Vec<u16>,
    #[serde(rename = "effects")]
    pub looks: Vec<CatalogLook>,
}

/// Parse `effects/<target>/catalog.json`.
pub fn parse_catalog(bytes: &[u8]) -> Result<Catalog, String> {
    #[derive(Deserialize)]
    struct Schema {
        schema: String,
    }
    let schema: Schema = serde_json::from_slice(bytes).map_err(|e| e.to_string())?;
    if schema.schema != grkit_core::site::CATALOG_SCHEMA {
        return Err(format!("Unsupported catalog schema: {}", schema.schema));
    }
    let catalog: Catalog = serde_json::from_slice(bytes).map_err(|e| e.to_string())?;
    if catalog.base_gamma.len() != 256 {
        return Err("Catalog base gamma must have 256 values".into());
    }
    for look in &catalog.looks {
        let valid_file = look.file.len() == 12
            && look.file.ends_with(".GRF")
            && look.file[..8].bytes().all(|b| b.is_ascii_hexdigit());
        if !grkit_core::effects::valid_id(&look.id) || !valid_file {
            return Err(format!("Invalid catalog entry: {}", look.id));
        }
    }
    Ok(catalog)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_the_site_catalog() {
        let body = serde_json::json!({
            "schema": grkit_core::site::CATALOG_SCHEMA,
            "target": "gr3-2.21",
            "base_gamma": vec![0u16; 256],
            "preview": {},
            "effects": [{"id":"velvia-100-v1","name":"Velvia 100","monochrome":false,
                "file":"0A1B2C3D.GRF","sha256":"00","icon":"","look":"x","origin":"x","license":"x","preview":"p",
                "cover":{"template":"box","brand":"FUJIFILM","name":"VELVIA","number":"100","band":true}}]
        });
        let catalog = parse_catalog(&serde_json::to_vec(&body).unwrap()).unwrap();
        assert_eq!(catalog.looks[0].name, "Velvia 100");
        assert_eq!(catalog.looks[0].group(), LookGroup::Slide);
        // A group in the catalog decides; an unknown one falls back.
        let mut grouped = body.clone();
        grouped["effects"][0]["id"] = "new-film-v1".into();
        grouped["effects"][0]["group"] = "cinema".into();
        let catalog = parse_catalog(&serde_json::to_vec(&grouped).unwrap()).unwrap();
        assert_eq!(catalog.looks[0].group(), LookGroup::Cinema);
        grouped["effects"][0]["group"] = "documentary".into();
        let catalog = parse_catalog(&serde_json::to_vec(&grouped).unwrap()).unwrap();
        assert_eq!(catalog.looks[0].group(), LookGroup::Negative);
        assert_eq!(
            catalog.looks[0].shown_cover().to_json(),
            body["effects"][0]["cover"]
        );
        let mut bad = body.clone();
        bad["effects"][0]["file"] = "../x".into();
        assert!(parse_catalog(&serde_json::to_vec(&bad).unwrap()).is_err());
    }
}
