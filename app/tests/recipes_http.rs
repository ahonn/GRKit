//! The Recipes tab with the real store and HTTP transport, against a camera
//! that the test controls.

mod support;

use std::time::Duration;

use nsh_core::geometry::Point;
use nsh_core::prelude::Points;
use support::phone::*;

#[test]
fn a_recipe_order_done_during_another_change_goes_after_it() {
    let _lock = ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let environment = TestEnvironment::new();
    let mut state = Camera::new();
    state.recipes = vec![recipe(1, "Alpha"), recipe(2, "Beta"), recipe(3, "Gamma")];
    state.write_delay = Duration::from_millis(600);
    let (mut app, camera, network) = start_phone(&environment, state);
    app.wait_for_within("label:Disconnect", WAIT).unwrap();
    wait_for_sheet_closed(&mut app);
    app.press("role:button[Recipes]").unwrap();
    app.wait_for_within("text:Gamma", WAIT).unwrap();
    // The Looks tab's page behind this one is hidden, and its Edit with it.
    app.press("role:button[Edit]").unwrap();
    app.wait_for_within("Drag to move Gamma", WAIT).unwrap();
    app.drag(
        "label:Drag to move Gamma",
        Point {
            x: Points(0.0),
            y: Points(-128.0),
        },
        nsh_testing::DragOptions::default(),
    )
    .unwrap();
    app.wait(Duration::from_millis(300)).unwrap();
    // Done while a change of the menu runs: the order waits for it.
    app.press("label:Remove Beta from the menu").unwrap();
    app.press("role:button[Done]").unwrap();
    assert_eq!(count(&network, "PUT", "/recipes/order"), 0);
    until(&mut app, || count(&network, "PUT", "/recipes/order") == 1);
    until(&mut app, || camera.lock().unwrap().recipes[0]["id"] == 3);
    let camera = camera.lock().unwrap();
    let beta = camera.recipes.iter().find(|r| r["id"] == 2).unwrap();
    assert_eq!(beta["enabled"], false);
}
