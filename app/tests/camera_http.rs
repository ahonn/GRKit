//! The camera tab with the real store and HTTP transport, against a camera
//! that the test controls: Updates and the More menu as the link
//! ends.

mod support;

use std::{
    sync::{Arc, Mutex},
    time::Duration,
};

use grkit_protocol::looks::PendingChange;
use nsh_testing::DialogAnswer;
use support::phone::*;

#[test]
fn software_update_closes_when_the_link_goes_down() {
    let _lock = ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let environment = TestEnvironment::new();
    let mut state = Camera::new();
    state.looks[2].pending = Some(PendingChange::Add);
    let (mut app, _camera, _network) = start_phone(&environment, state);
    app.wait_for_within("label:More", WAIT).unwrap();
    app.press("label:/^Updates/").unwrap();
    app.wait_for_within("Couldn’t check for updates", WAIT)
        .unwrap();
    // The Looks tab restarts the camera, which ends the link as expected.
    app.press("role:button[Film Looks]").unwrap();
    app.wait_for_within("role:button[Restart Camera]", WAIT)
        .unwrap();
    app.on_dialog(|_| DialogAnswer::Press("Restart".into()));
    app.press("role:button[Restart Camera]").unwrap();
    // The restart keeps the tab it started on, which says the camera
    // restarts.
    app.wait_for_within("Restarting the Camera", WAIT).unwrap();
    // Without a camera the camera tab is Connect.
    app.press("role:button[Connect]").unwrap();
    app.wait_for_within("Add Camera", WAIT).unwrap();
    app.wait_for_gone("Couldn’t check for updates", WAIT)
        .unwrap();
}

#[test]
fn the_more_menu_turns_the_camera_off_after_a_confirm() {
    let _lock = ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let environment = TestEnvironment::new();
    let mut state = Camera::new();
    state.write_delay = Duration::from_millis(800);
    let (mut app, _camera, network) = start_phone(&environment, state);
    app.wait_for_within("label:More", WAIT).unwrap();
    let dialogs = Arc::new(Mutex::new(Vec::new()));
    let seen = dialogs.clone();
    app.on_dialog(move |dialog| {
        let title = dialog.title.clone().unwrap_or_default();
        let menu = title == "RICOH GR III";
        seen.lock().unwrap().push(title);
        DialogAnswer::Press(if menu { "Turn Off Camera" } else { "Turn Off" }.into())
    });
    app.press("label:More").unwrap();
    // The control works in place until the camera answers.
    let mut busy = false;
    for _ in 0..40 {
        if let Ok(state) = app.screen().accessibility_state("label:More") {
            busy = state.busy;
        }
        if busy {
            break;
        }
        app.wait(Duration::from_millis(25)).unwrap();
    }
    assert!(busy, "More reports busy while the camera turns off");
    // It takes no press meanwhile.
    let _ = app.press("label:More");
    assert_eq!(
        dialogs.lock().unwrap().len(),
        2,
        "the menu, then its confirm"
    );
    app.wait_for_gone("label:/^Updates/", WAIT).unwrap();
    assert_eq!(count(&network, "POST", "/v1/device/finish"), 1);
}

#[test]
fn a_camera_that_ran_grkit_asks_for_a_restart_not_an_install() {
    let _lock = ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let environment = TestEnvironment::new();
    let (mut app, camera, _network) = start_phone(&environment, Camera::new());
    app.wait_for_within("label:More", WAIT).unwrap();
    app.on_dialog(|_| DialogAnswer::Press("Disconnect".into()));
    app.press("label:More").unwrap();
    app.wait_for_within("role:button[Connect]", WAIT).unwrap();
    camera.lock().unwrap().grkit_version = None;
    app.press("role:button[Connect] >> nth=0").unwrap();
    app.wait_for_within("GRKit Not Responding", WAIT).unwrap();
}
