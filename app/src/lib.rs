//! GRKit phone app for iOS and Android: connect to a RICOH GR camera and
//! manage GRKit on it (updates, Film Looks, recipes, modules and settings).
//!
//! Layers, top down:
//! - `dev`: demo mode and development hooks (`cfg(demo)`: debug builds and
//!   the `demo` feature)
//! - `shell`: tab bar and navigation stacks
//! - `pages`: the Camera, Looks, Recipes and Settings tabs, Modules,
//!   Updates, share links, sheets, alerts
//! - `ui`: shared phone chrome
//! - `store`: app state
//! - `camera_api`: the camera service, the release site and the phone's
//!   records, as the store uses them
//! - `link`: finding, reaching and letting go of a camera: Bluetooth and
//!   Wi-Fi, a development URL, or the demo camera
//! - `records`: what the phone keeps about cameras and for itself
//! - `domain`: camera model, update flow, request and answer types
//! - `platform`: Bluetooth / Wi-Fi bridges (iOS / Android) or desktop stubs,
//!   and the HTTP clients
//! - `strings`: UI text from `locales/app.yml` in the system language
//! - `diag`: the log files that Export Diagnostic Logs gives

#![allow(clippy::clone_on_copy)]

/// Logs a connection step, and keeps it for Export Diagnostic Logs
/// (`diag`). On Android through `log` to logcat (NSH's logger keeps info
/// there: `adb logcat -s nsh`). Elsewhere to stderr, which
/// `devicectl --console` and Xcode show, because NSH's logger keeps only
/// warnings and errors in packaged builds there.
#[cfg(target_os = "android")]
macro_rules! app_info {
    ($($arg:tt)*) => {{
        let line = format!($($arg)*);
        $crate::diag::record(&line);
        log::info!(target: "grkit", "{line}")
    }};
}

#[cfg(not(target_os = "android"))]
macro_rules! app_info {
    ($($arg:tt)*) => {{
        let line = format!($($arg)*);
        $crate::diag::record(&line);
        eprintln!("GRKit {line}")
    }};
}

/// Logs a warning through `log`, and keeps it for Export Diagnostic Logs
/// (`diag`).
macro_rules! app_warn {
    ($($arg:tt)*) => {{
        let line = format!($($arg)*);
        $crate::diag::record(&format!("warn: {line}"));
        log::warn!("{line}")
    }};
}

mod camera_api;
#[cfg(demo)]
pub mod dev;
mod diag;
pub mod domain;
mod link;
mod pages;
mod platform;
mod records;
mod shell;
pub mod store;
mod strings;
mod ui;

use nsh_base::theme;
use nsh_core::prelude::*;

use crate::store::AppState;
pub use crate::strings::translations;

/// The crate's native views on iOS: the platform loader
/// (`ui::ACTIVITY_COMPONENT`). Android registers its own in `MainActivity`.
#[native_components(ios)]
fn components(components: &nsh_platform_ios::Components) {
    platform::register_ios_components(components);
}

/// The crate's UI set (`nsh.json` `"rust"`, `"root": "App"`).
#[native_module("grkit/native")]
fn native(registry: &mut Registry) {
    registry.register::<App>().assets(assets!());
}

/// Application root.
#[component]
pub fn App() -> impl IntoElement {
    let app = launch();
    app.ensure_ticker();
    // The notices outlive the pages that ask for them.
    let toasts = ui::Toasts::new();
    pages::present_alerts(app, toasts);
    provide_context(app.clone());
    view()
        .flex_1()
        .bg(move || theme().background)
        .text_color(move || theme().foreground)
        .child(shell::shell(app.clone(), toasts))
        .child(pages::overlay(app))
}

/// The app state on the camera that this build talks to: a real one, or in
/// demo mode the demo camera.
fn launch() -> AppState {
    #[cfg(demo)]
    {
        dev::launch()
    }
    #[cfg(not(demo))]
    {
        AppState::new(
            std::rc::Rc::new(camera_api::HttpCamera),
            link::real(),
            std::rc::Rc::new(records::PhoneRecords::phone()),
        )
    }
}
