//! Writes `locales/` as the translations JSON nsh's generated roots compile
//! in, read with the same reader (`nsh_i18n`), so the roots nsh does not
//! generate (`cargo run`, `cargo test`) show the same text:
//! `grkit_app::translations`.
//!
//! Sets `GRKIT_APP_VERSION` to the version of `nsh.json`, which a release
//! sets (`knope.toml`), for `store::APP_VERSION`.
//!
//! Also sets `cfg(demo)` when debug assertions or the `demo` feature are on,
//! or when a development variable is set for the build: it compiles the demo
//! camera and the development hooks (`src/dev`), which a release build leaves
//! out. nsh builds with the release profile, so `GRKIT_DEMO=1 nsh run`,
//! `GRKIT_CAMERA_URL=… nsh run` and `GRKIT_RELEASE_BASE=… nsh run` need the
//! variables.

use std::{env, fs, path::PathBuf};

/// The variables that start the demo camera or point the app at a
/// development camera or release site (`src/dev`, `camera_api::transport`,
/// `camera_api::site`).
const DEVELOPMENT_VARIABLES: [&str; 4] = [
    "GRKIT_DEMO",
    "GRKIT_CAMERA_URL",
    "GRKIT_DEMO_SCREEN",
    "GRKIT_RELEASE_BASE",
];

fn main() {
    let app_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    println!("cargo::rerun-if-changed=locales");
    let translations = nsh_i18n::read_translations(&app_dir).unwrap_or_else(|e| panic!("{e}"));
    let out = PathBuf::from(env::var("OUT_DIR").unwrap()).join("translations.json");
    fs::write(out, nsh_i18n::translations_json(&translations)).unwrap();

    println!("cargo::rerun-if-changed=nsh.json");
    let manifest = fs::read_to_string(app_dir.join("nsh.json")).unwrap();
    let version = manifest
        .split("\"version\"")
        .nth(1)
        .and_then(|rest| rest.split('"').nth(1))
        .expect("nsh.json has a version");
    println!("cargo::rustc-env=GRKIT_APP_VERSION={version}");

    println!("cargo::rustc-check-cfg=cfg(demo)");
    for name in DEVELOPMENT_VARIABLES {
        println!("cargo::rerun-if-env-changed={name}");
    }
    let development = DEVELOPMENT_VARIABLES
        .iter()
        .any(|name| env::var_os(name).is_some_and(|value| !value.is_empty()));
    if env::var_os("CARGO_CFG_DEBUG_ASSERTIONS").is_some()
        || env::var_os("CARGO_FEATURE_DEMO").is_some()
        || development
    {
        println!("cargo::rustc-cfg=demo");
    }
}
