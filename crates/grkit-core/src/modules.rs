//! The official modules: the module folders in `modules/` that each release
//! builds (`grkit module build`) and that the site offers.
//!
//! The default order of the modules in ADJ and in MENU is the `order` of
//! each manifest (`grkit_core::grm`), not this list.

use std::fmt::Write;

use crate::{camera, language::Language};

pub struct Official {
    /// The module ID (`grkit_core::grm`), which is also its file name.
    pub id: &'static str,
    /// The folder in `modules/`.
    pub folder: &'static str,
    /// The site key, in camel case.
    pub key: &'static str,
    /// The module shows only with effects (`CORE.TONE`), so the site adds the
    /// selected effects only with it.
    pub needs_effects: bool,
    /// The module sets what the runtime sets of a shot with the flash on the
    /// hot shoe, so only a camera with this `Camera::flash` can install it.
    pub flash: Option<camera::Flash>,
    /// The module needs `Camera::joins_wifi`.
    pub needs_wifi: bool,
    /// The first GRKit version with the module, for a module that came after
    /// the updates over Wi-Fi: an update from an older version offers it as
    /// new.
    pub since: Option<&'static str>,
}

/// The official modules, in the default order of ADJ and MENU (the `order`
/// of each manifest), which the site also shows.
pub const OFFICIAL: &[Official] = &[
    Official {
        id: "RECIPES",
        folder: "recipes",
        key: "recipes",
        needs_effects: false,
        flash: None,
        needs_wifi: false,
        since: None,
    },
    Official {
        id: "FILMLOOK",
        folder: "film-look",
        key: "filmLook",
        needs_effects: true,
        flash: None,
        needs_wifi: false,
        since: None,
    },
    Official {
        id: "FRAMING",
        folder: "framing",
        key: "framing",
        needs_effects: false,
        flash: None,
        needs_wifi: false,
        since: None,
    },
    Official {
        id: "CROP",
        folder: "crop",
        key: "crop",
        needs_effects: false,
        flash: None,
        needs_wifi: false,
        since: None,
    },
    Official {
        id: "GUIDES",
        folder: "guides",
        key: "guides",
        needs_effects: false,
        flash: None,
        needs_wifi: false,
        since: None,
    },
    Official {
        id: "DATE",
        folder: "date",
        key: "dateStamp",
        needs_effects: false,
        flash: None,
        needs_wifi: false,
        since: None,
    },
    Official {
        id: "GLOW",
        folder: "glow",
        key: "glow",
        needs_effects: false,
        flash: None,
        needs_wifi: false,
        since: None,
    },
    Official {
        id: "BORDER",
        folder: "border",
        key: "border",
        needs_effects: false,
        flash: None,
        needs_wifi: false,
        since: None,
    },
    Official {
        id: "GRAIN",
        folder: "grain",
        key: "grain",
        needs_effects: false,
        flash: None,
        needs_wifi: false,
        since: None,
    },
    Official {
        id: "DUST",
        folder: "dust",
        key: "dust",
        needs_effects: false,
        flash: None,
        needs_wifi: false,
        since: Some("1.9.1"),
    },
    Official {
        id: "FLASH",
        folder: "flash",
        key: "flash",
        needs_effects: false,
        flash: Some(camera::Flash::Exposure),
        needs_wifi: false,
        since: Some("1.8.0"),
    },
    Official {
        id: "FLASHGR3",
        folder: "flash-gr3",
        key: "flashGr3",
        needs_effects: false,
        flash: Some(camera::Flash::Gf2Mode),
        needs_wifi: false,
        since: Some("1.8.0"),
    },
    Official {
        id: "WIRELESS",
        folder: "wireless",
        key: "wirelessTransfer",
        needs_effects: false,
        flash: None,
        needs_wifi: true,
        since: Some("1.9.0"),
    },
];

// GRKit lists each official module that a camera installs, and the other
// places of `MODULES_MAX` are for the modules of a person (`GRKIT/MODULES`).
// The test `each_camera_leaves_places_for_other_modules` checks the count of
// each camera.

/// The official module of an ID.
pub fn official(id: &str) -> Option<&'static Official> {
    OFFICIAL.iter().find(|module| module.id == id)
}

/// Whether `camera` can install the module of `id`: a module that is not
/// official installs on each camera.
pub fn installs_on(id: &str, camera: &camera::Camera) -> bool {
    official(id).is_none_or(|module| {
        module.flash.is_none_or(|flash| flash == camera.flash)
            && (!module.needs_wifi || camera.joins_wifi)
    })
}

/// `web/src/generated/modules.ts`: the official modules and the modules of
/// each camera.
fn site_module() -> String {
    let mut out = String::new();
    out.push_str(
        "// Generated from crates/grkit-core/src/modules.rs. Do not edit: change the\n\
         // list there, then run\n\
         // GRKIT_UPDATE_GENERATED=1 cargo test -p grkit-core --test generated.\n\n",
    );
    out.push_str(
        "/** The official modules in menu order. `needsEffects`: the module shows only with effects. */\n",
    );
    out.push_str("export const OFFICIAL_MODULES = [\n");
    for module in OFFICIAL {
        writeln!(
            out,
            "  {{ key: '{}', id: '{}', needsEffects: {} }},",
            module.key, module.id, module.needs_effects
        )
        .unwrap();
    }
    out.push_str("] as const;\n\n");
    out.push_str("export type ModuleKey = (typeof OFFICIAL_MODULES)[number]['key'];\n\n");
    out.push_str("/** The official modules that each camera can install, in menu order. */\n");
    out.push_str("export const CAMERA_MODULES = {\n");
    for camera in camera::CAMERAS {
        let keys: Vec<String> = OFFICIAL
            .iter()
            .filter(|module| {
                (camera.effects || !module.needs_effects) && installs_on(module.id, camera)
            })
            .map(|module| format!("'{}'", module.key))
            .collect();
        writeln!(out, "  {}: [{}],", camera.id, keys.join(", ")).unwrap();
    }
    out.push_str("} as const satisfies Readonly<Record<string, readonly ModuleKey[]>>;\n");
    out
}

/// The generated files, as paths from the repository root and contents.
pub fn generated() -> Vec<(&'static str, String)> {
    vec![("web/src/generated/modules.ts", site_module())]
}

/// The path of `site_titles` from the repository root.
pub const SITE_TITLES: &str = "web/src/generated/moduleTitles.ts";

/// `web/src/generated/moduleTitles.ts`: the title of each official module in
/// each language, as the camera menu shows it. `title` gives the `title` of
/// the text of a module in a language (`modules/<folder>/text/<code>.toml`).
pub fn site_titles(title: impl Fn(&Official, Language) -> String) -> String {
    let quote = |text: &str| format!("'{}'", text.replace('\\', "\\\\").replace('\'', "\\'"));
    let mut out = String::new();
    out.push_str(
        "// Generated from the text of each official module (modules/<module>/text). Do not\n\
         // edit: change the title there, then run\n\
         // GRKIT_UPDATE_GENERATED=1 cargo test -p grkit-core --test generated.\n\n",
    );
    out.push_str("import type { ModuleKey } from './modules';\n\n");
    let languages: Vec<String> = Language::ALL
        .iter()
        .map(|language| quote(language.code()))
        .collect();
    out.push_str(
        "/** The title of each official module in each language, as the camera menu shows it. */\n",
    );
    writeln!(
        out,
        "export const MODULE_TITLES: {{\n  readonly [language in {}]: Readonly<Record<ModuleKey, string>>;\n}} = {{",
        languages.join(" | ")
    )
    .unwrap();
    for (language, quoted) in Language::ALL.iter().zip(&languages) {
        let code = language.code();
        let key = if code.contains('-') { quoted } else { code };
        writeln!(out, "  {key}: {{").unwrap();
        for module in OFFICIAL {
            writeln!(
                out,
                "    {}: {},",
                module.key,
                quote(&title(module, *language))
            )
            .unwrap();
        }
        out.push_str("  },\n");
    }
    out.push_str("};\n");
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::abi::MODULES_MAX;

    #[test]
    fn official_modules_have_folders_and_valid_ids() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../modules");
        for (i, module) in OFFICIAL.iter().enumerate() {
            assert!(crate::grm::valid_id(module.id));
            assert!(OFFICIAL[..i].iter().all(|other| other.id != module.id));
            let manifest = std::fs::read_to_string(root.join(module.folder).join("module.toml"))
                .unwrap_or_else(|_| panic!("modules/{} has no module.toml", module.folder));
            assert!(
                manifest.contains(&format!("id = \"{}\"", module.id)),
                "modules/{} is not {}",
                module.folder,
                module.id
            );
        }
        // Each module folder is official.
        let folders = std::fs::read_dir(&root).unwrap().count();
        assert_eq!(folders, OFFICIAL.len());
    }

    #[test]
    fn each_camera_leaves_places_for_other_modules() {
        for camera in camera::CAMERAS {
            let count = OFFICIAL
                .iter()
                .filter(|module| installs_on(module.id, camera))
                .count();
            assert!(
                count + 4 <= MODULES_MAX,
                "{} installs {count} modules",
                camera.id
            );
        }
        // Each camera installs one Flash module.
        assert!(!installs_on("FLASH", &camera::GR3) && installs_on("FLASHGR3", &camera::GR3X));
        assert!(installs_on("FLASH", &camera::GR4) && !installs_on("FLASHGR3", &camera::GR4));
        assert!(installs_on("WIRELESS", &camera::GR3) && installs_on("WIRELESS", &camera::GR4));
    }

    #[test]
    fn official_modules_are_in_manifest_order() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../modules");
        let orders: Vec<i64> = OFFICIAL
            .iter()
            .map(|module| {
                let manifest: toml::Table =
                    std::fs::read_to_string(root.join(module.folder).join("module.toml"))
                        .unwrap()
                        .parse()
                        .unwrap();
                manifest["order"].as_integer().unwrap()
            })
            .collect();
        assert!(
            orders.windows(2).all(|pair| pair[0] < pair[1]),
            "OFFICIAL is not in the order of the manifests: {orders:?}"
        );
    }
}
