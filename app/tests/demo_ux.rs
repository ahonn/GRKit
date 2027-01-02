//! Headless walks of demo mode: update and card-full error.
//! Demo mode is in debug builds and with the `demo` feature (`cfg(demo)`).
#![cfg(demo)]

use std::{
    env,
    sync::{Mutex, MutexGuard},
    time::{Duration, Instant, SystemTime},
};

mod support;

use grkit_app::App;
use nsh_core::{platform::Os, time::Clock};
use nsh_engine::{CacheLocation, CacheOptions, EngineConfig, Root};
use nsh_testing::{DialogAnswer, Headless};
use serde_json::json;
use support::phone::wait_for_sheet_closed;

const WAIT: Duration = Duration::from_secs(20);

/// Demo flags are process-wide; hold for the whole test so construction stays stable.
static DEMO_LOCK: Mutex<()> = Mutex::new(());

/// Connect on the camera sheet: the tab of a phone without a camera is
/// Connect too, and comes after the sheet.
const SHEET_CONNECT: &str = "Connect >> nth=0";

fn lock_demo() -> MutexGuard<'static, ()> {
    DEMO_LOCK.lock().unwrap_or_else(|e| e.into_inner())
}

fn start_phone() -> Headless {
    let mut config = EngineConfig::new(Root::of::<App>().translations(grkit_app::translations()));
    config.environment.os = Os::Web;
    config.clock = Clock::manual(SystemTime::now());
    Headless::start(config).unwrap()
}

fn set_demo(fail: Option<&str>) {
    unsafe {
        env::set_var("GRKIT_DEMO", "1");
        match fail {
            Some(fail) => env::set_var("GRKIT_DEMO_FAIL", fail),
            None => env::remove_var("GRKIT_DEMO_FAIL"),
        }
    }
}

#[test]
fn the_camera_card_opens_the_look_in_use_on_its_tab() {
    let _guard = lock_demo();
    set_demo(None);
    unsafe {
        env::set_var("GRKIT_DEMO_SCREEN", "A5");
    }
    let mut app = start_phone();
    let shown = app.wait_for_within("label:Current Film Look, Portra 400", WAIT);
    unsafe {
        env::remove_var("GRKIT_DEMO_SCREEN");
    }
    shown.unwrap();
    app.press("label:Current Film Look, Portra 400").unwrap();
    app.wait_for_within("Show in Camera Menu", WAIT).unwrap();
}

#[test]
fn a_photo_in_the_grid_of_a_look_opens_on_its_own_page() {
    let _guard = lock_demo();
    set_demo(None);
    unsafe {
        env::set_var("GRKIT_DEMO_SCREEN", "L15");
    }
    let cache = env::temp_dir().join(format!("grkit-demo-photo-{}", std::process::id()));
    let mut config = EngineConfig::new(Root::of::<App>().translations(grkit_app::translations()));
    config.environment.os = Os::Web;
    config.clock = Clock::manual(SystemTime::now());
    config.ui_sets.push(nsh_extra::registry());
    config.cache = CacheOptions::at(CacheLocation::Dir(cache.clone()));
    let mut app = Headless::start(config).unwrap();
    let shown = app.wait_for_within("role:button[R0000129.JPG]", WAIT);
    unsafe {
        env::remove_var("GRKIT_DEMO_SCREEN");
    }
    shown.unwrap();
    app.press("role:button[R0000129.JPG]").unwrap();
    app.wait_for_within("role:image[R0000129.JPG]", WAIT)
        .unwrap();
    // Share sends the original of the photo shown, as a file.
    app.call_fake(
        "nsh-extra/share",
        "answer",
        &[json!({ "action": "shared" })],
    )
    .unwrap();
    app.press("role:button[Share]").unwrap();
    let start = Instant::now();
    let shares = loop {
        let shares = app.call_fake("nsh-extra/share", "shares", &[]).unwrap();
        if shares.as_array().is_some_and(|shares| !shares.is_empty()) {
            break shares;
        }
        assert!(start.elapsed() < WAIT, "the photo was not shared");
        app.wait(Duration::from_millis(100)).unwrap();
    };
    let file = shares[0]["files"][0].as_str().unwrap();
    assert!(file.ends_with("R0000129.JPG"), "{file}");
    assert!(std::fs::read(file).unwrap().starts_with(&[0xFF, 0xD8]));
    let _ = std::fs::remove_dir_all(cache);
}

#[test]
fn a_photo_becomes_its_looks_featured_photo() {
    let _guard = lock_demo();
    set_demo(None);
    unsafe {
        env::set_var("GRKIT_DEMO_SCREEN", "L15");
    }
    let mut app = start_phone();
    let shown = app.wait_for_within("role:button[R0000129.JPG]", WAIT);
    unsafe {
        env::remove_var("GRKIT_DEMO_SCREEN");
    }
    shown.unwrap();
    // My Photos is the default: the Look shows its latest photo.
    app.wait_for_within("text:Latest Photo", WAIT).unwrap();
    app.press("role:button[R0000129.JPG]").unwrap();
    app.wait_for_within("role:image[R0000129.JPG]", WAIT)
        .unwrap();
    app.on_dialog(|_| nsh_testing::DialogAnswer::Press("Use as Featured Photo".into()));
    app.press("label:More").unwrap();
    app.wait_for_within("label:More", WAIT).unwrap();
    app.back().unwrap();
    app.wait_for_within("text:Chosen Photo", WAIT).unwrap();
    app.on_dialog(|_| nsh_testing::DialogAnswer::Press("Latest Photo".into()));
    app.press("text:Featured Photo").unwrap();
    app.wait_for_within("text:Latest Photo", WAIT).unwrap();
}

#[test]
fn the_photo_grid_of_a_look_reads_more_as_the_page_scrolls_to_its_end() {
    let _guard = lock_demo();
    set_demo(None);
    unsafe {
        env::set_var("GRKIT_DEMO_SCREEN", "L15");
    }
    let mut app = start_phone();
    let shown = app.wait_for_within("role:button[R0000119.JPG]", WAIT);
    unsafe {
        env::remove_var("GRKIT_DEMO_SCREEN");
    }
    shown.unwrap();
    assert!(!app.screen().matches("role:button[R0000118.JPG]").unwrap());
    app.scroll("role:button[R0000119.JPG]", nsh_core::Points(2000.0))
        .unwrap();
    app.wait_for_within("role:button[R0000118.JPG]", WAIT)
        .unwrap();
}

#[test]
fn a_pending_update_on_the_camera_tab_opens_software_update_under_its_steps() {
    let _guard = lock_demo();
    set_demo(None);
    unsafe {
        env::set_var("GRKIT_DEMO_SCREEN", "U14");
    }
    let mut app = start_phone();
    let shown = app.wait_for_within("GRKit 1.7.0 Waiting to Confirm", WAIT);
    unsafe {
        env::remove_var("GRKIT_DEMO_SCREEN");
    }
    shown.unwrap();
    app.press("GRKit 1.7.0 Waiting to Confirm").unwrap();
    app.wait_for_within("Confirm on the Camera", WAIT).unwrap();
    // Closed, the steps leave Updates, not the camera tab.
    app.press("Close").unwrap();
    app.wait_for_gone("Confirm on the Camera", WAIT).unwrap();
    app.wait_for_within("Update History", WAIT).unwrap();
}

#[test]
fn demo_update_sheet_stays_open_and_closes_without_cancelling() {
    let _guard = lock_demo();
    set_demo(None);
    let mut app = start_phone();
    app.wait_for("Add Your Camera").unwrap();
    app.press("Add Camera").unwrap();
    app.wait_for("Connect").unwrap();
    app.press(SHEET_CONNECT).unwrap();

    app.wait_for_within("GRKit 1.7.0 Available", WAIT).unwrap();
    wait_for_sheet_closed(&mut app);
    app.press("GRKit 1.7.0 Available").unwrap();
    app.press("Update").unwrap();

    // The sheet stays open through the steps on the camera and ends with
    // the installed version.
    app.wait_for_within("Updating GRKit on the Camera", WAIT)
        .unwrap();
    app.wait_for_within("Confirm on the Camera", WAIT).unwrap();
    app.wait_for_within("Restart the Camera", WAIT).unwrap();
    // Closed, the update stays on the camera; its row opens the sheet again.
    app.press("Close").unwrap();
    app.wait_for_gone("Restart the Camera", WAIT).unwrap();
    app.press("GRKit 1.7.0 Ready to Install").unwrap();
    app.wait_for_within("Restart the Camera", WAIT).unwrap();
    app.press("Restart Camera").unwrap();
    app.wait_for_within("GRKit 1.7.0 Is Installed on the Camera", WAIT)
        .unwrap();
    // Done: the camera tab's row says what Updates says.
    app.press("Done").unwrap();
    app.wait_for_within("GRKit on the camera is up to date", WAIT)
        .unwrap();
}

#[test]
fn updates_adds_a_new_module_and_leaves_out_one_from_before() {
    let _guard = lock_demo();
    set_demo(None);
    unsafe {
        env::set_var("GRKIT_DEMO_SCREEN", "U23");
    }
    let mut app = start_phone();
    let shown = app.wait_for_within("Wireless Transfer", WAIT);
    unsafe {
        env::remove_var("GRKIT_DEMO_SCREEN");
    }
    shown.unwrap();
    // The installed GRKit had Flash: the person left it out.
    app.wait_for_gone("Flash", WAIT).unwrap();
    // Dust & Scratches was a setting of Grain, so the update adds it.
    app.wait_for_within("Installs with this update.", WAIT)
        .unwrap();
    app.press("Undo").unwrap();
    app.wait_for_gone("Installs with this update.", WAIT)
        .unwrap();
    app.press("Add >> nth=1").unwrap();
    app.wait_for_within("Installs with this update.", WAIT)
        .unwrap();
    // Its own row shows the change, not a second list.
    app.wait_for_gone("Module Changes", WAIT).unwrap();
    app.press("Undo").unwrap();
    app.wait_for_within("Add", WAIT).unwrap();
}

#[test]
fn demo_card_full_error() {
    let _guard = lock_demo();
    set_demo(Some("card_full"));
    let mut app = start_phone();
    app.wait_for("Add Your Camera").unwrap();
    app.press("Add Camera").unwrap();
    app.press(SHEET_CONNECT).unwrap();
    app.wait_for_within("GRKit 1.7.0 Available", WAIT).unwrap();
    wait_for_sheet_closed(&mut app);
    app.press("GRKit 1.7.0 Available").unwrap();
    app.press("Update").unwrap();
    app.wait_for_within("Card Is Full", WAIT).unwrap();
    app.wait_for("12 MB more is needed. Delete some photos on the camera, then try again.")
        .unwrap();
    // The sheet's close button.
    app.press("Close").unwrap();
    app.wait_for_gone("Card Is Full", WAIT).unwrap();
}

#[test]
fn cancelling_connect_can_start_a_fresh_attempt() {
    let _guard = lock_demo();
    set_demo(None);
    unsafe {
        env::set_var("GRKIT_DEMO_SCREEN", "A4");
    }
    let mut app = start_phone();
    let shown = app.wait_for("Connecting to RICOH GR III");
    unsafe {
        env::remove_var("GRKIT_DEMO_SCREEN");
    }
    shown.unwrap();
    app.press("Cancel").unwrap();
    app.wait_for_gone("Connecting to RICOH GR III", WAIT)
        .unwrap();
    app.press("Add Camera").unwrap();
    app.press(SHEET_CONNECT).unwrap();
    app.wait_for_within("label:Disconnect", WAIT).unwrap();
}

#[test]
fn a_demo_connect_shows_the_look_in_use_and_the_modules() {
    let _guard = lock_demo();
    set_demo(None);
    let mut app = start_phone();
    app.wait_for_within("Add Camera", WAIT).unwrap();
    app.press("Add Camera").unwrap();
    app.wait_for_within("Connect", WAIT).unwrap();
    app.press(SHEET_CONNECT).unwrap();
    app.wait_for_within("label:Current Film Look, Portra 400", WAIT)
        .unwrap();
    app.wait_for_within("label:/^Modules, Framing/", WAIT)
        .unwrap();
}

#[test]
fn a_disconnect_closes_the_grkit_settings_pages() {
    let _guard = lock_demo();
    set_demo(None);
    let mut app = start_phone();
    app.wait_for_within("Add Camera", WAIT).unwrap();
    app.press("Add Camera").unwrap();
    app.wait_for_within("Connect", WAIT).unwrap();
    app.press(SHEET_CONNECT).unwrap();
    app.wait_for_within("label:Disconnect", WAIT).unwrap();
    wait_for_sheet_closed(&mut app);
    app.press("role:button[Settings]").unwrap();
    app.wait_for_within("Shooting Settings", WAIT).unwrap();
    app.press("Shooting Settings").unwrap();
    app.wait_for_within("Uncropped RAW", WAIT).unwrap();
    app.press("role:button[Camera]").unwrap();
    app.on_dialog(|_| nsh_testing::DialogAnswer::Press("Disconnect".into()));
    app.press("label:Disconnect").unwrap();
    app.wait_for_gone("label:Disconnect", WAIT).unwrap();
    // The tab is back at its root, not on a page without settings.
    app.press("role:button[Settings]").unwrap();
    app.wait_for_within("About", WAIT).unwrap();
}

#[test]
fn export_diagnostic_logs_shares_a_file_of_the_log() {
    let _guard = lock_demo();
    set_demo(None);
    unsafe {
        env::set_var("GRKIT_DEMO_SCREEN", "L15");
    }
    let data = env::temp_dir().join(format!("grkit-demo-logs-{}", std::process::id()));
    let mut config = EngineConfig::new(Root::of::<App>().translations(grkit_app::translations()));
    config.environment.os = Os::Web;
    config.clock = Clock::manual(SystemTime::now());
    config.ui_sets.push(nsh_extra::registry());
    config.data_dir = Some(data.clone());
    config.cache = CacheOptions::at(CacheLocation::Dir(data.join("cache")));
    let mut app = Headless::start(config).unwrap();
    let shown = app.wait_for("Show in Camera Menu");
    unsafe {
        env::remove_var("GRKIT_DEMO_SCREEN");
    }
    shown.unwrap();
    app.press("role:button[Settings]").unwrap();
    // The fake share sheet records a share once the test says how it ends.
    app.call_fake(
        "nsh-extra/share",
        "answer",
        &[json!({ "action": "shared" })],
    )
    .unwrap();
    app.press("Export Diagnostic Logs").unwrap();
    let start = Instant::now();
    let shares = loop {
        let shares = app.call_fake("nsh-extra/share", "shares", &[]).unwrap();
        if shares.as_array().is_some_and(|shares| !shares.is_empty()) {
            break shares;
        }
        assert!(start.elapsed() < WAIT, "the logs were not shared");
        app.wait(Duration::from_millis(100)).unwrap();
    };
    let file = shares[0]["files"][0].as_str().unwrap();
    let text = std::fs::read_to_string(file).unwrap();
    assert!(text.starts_with("GRKit app "), "{text}");
    assert!(text.contains("\nLog (UTC):\n"), "{text}");
    let _ = std::fs::remove_dir_all(data);
}

/// The page of a new recipe, with its rows shown.
fn start_new_recipe() -> Headless {
    set_demo(None);
    unsafe {
        env::set_var("GRKIT_DEMO_SCREEN", "R15");
    }
    let mut app = start_phone();
    let shown = app.wait_for_within("text:Halation", WAIT);
    unsafe {
        env::remove_var("GRKIT_DEMO_SCREEN");
    }
    shown.unwrap();
    app
}

/// Set `row` to `value`, and return the value that `setting` then shows.
fn choose(app: &mut Headless, row: &str, value: &'static str, setting: &str) -> Option<String> {
    app.on_dialog(move |_| DialogAnswer::Press(value.into()));
    app.press(&format!("text:{row}")).unwrap();
    app.wait_for_within(&format!("text:{value}"), WAIT).unwrap();
    let texts = app.screen().texts();
    let at = texts.iter().position(|t| *t == setting)?;
    Some(texts[at + 1].to_owned())
}

#[test]
fn a_new_recipe_has_a_halation_size_only_with_halation() {
    let _guard = lock_demo();
    let mut app = start_new_recipe();
    assert!(!app.shows("Halation Size"));

    let mut size = |row, value| choose(&mut app, row, value, "Halation Size");
    assert_eq!(size("Halation", "Strong").as_deref(), Some("Medium"));
    assert_eq!(size("Halation Size", "Large").as_deref(), Some("Large"));
    assert_eq!(size("Halation", "Off"), None);
}

#[test]
fn a_new_recipe_has_dust_only_with_grain() {
    let _guard = lock_demo();
    let mut app = start_new_recipe();
    assert!(!app.shows("Dust & Scratches"));

    let mut dust = |row, value| choose(&mut app, row, value, "Dust & Scratches");
    assert_eq!(dust("Grain", "Strong").as_deref(), Some("Off"));
    assert_eq!(dust("Dust & Scratches", "Heavy").as_deref(), Some("Heavy"));
    // The dust stays with another level, and goes with Grain Unchanged.
    assert_eq!(dust("Grain", "Weak").as_deref(), Some("Heavy"));
    assert_eq!(dust("Grain", "Unchanged"), None);
}

#[test]
fn a_new_recipe_sets_softness_with_bloom_and_halation() {
    let _guard = lock_demo();
    let mut app = start_new_recipe();

    let mut softness = |row, value| choose(&mut app, row, value, "Softness");
    // Softness alone holds Glow, with Bloom and Halation Off.
    assert_eq!(softness("Softness", "Strong").as_deref(), Some("Strong"));
    assert_eq!(softness("Bloom", "Weak").as_deref(), Some("Strong"));
    assert_eq!(
        softness("Halation", "Unchanged").as_deref(),
        Some("Unchanged")
    );
}

#[test]
fn feedback_writes_to_support_or_copies_the_address() {
    let _guard = lock_demo();
    set_demo(None);
    // What the app may open is what nsh.json lets it.
    let manifest: serde_json::Value = serde_json::from_str(include_str!("../nsh.json")).unwrap();
    let capabilities = manifest["capabilities"].to_string();
    let root = Root::of::<App>()
        .translations(grkit_app::translations())
        .capabilities_json(&capabilities);
    let mut config = EngineConfig::new(root);
    config.environment.os = Os::Web;
    config.clock = Clock::manual(SystemTime::now());
    unsafe {
        env::set_var("GRKIT_DEMO_SCREEN", "S10");
    }
    let mut app = Headless::start(config).unwrap();
    let shown = app.wait_for_within("Feedback", WAIT);
    unsafe {
        env::remove_var("GRKIT_DEMO_SCREEN");
    }
    shown.unwrap();

    app.press("Feedback").unwrap();
    assert_eq!(app.screen().opened_urls(), ["mailto:support@grkit.app"]);
    assert!(!app.shows("support@grkit.app copied"));

    app.fail_open_urls("mailto:*").unwrap();
    app.press("Feedback").unwrap();
    app.wait_for_within("support@grkit.app copied", WAIT)
        .unwrap();
}
