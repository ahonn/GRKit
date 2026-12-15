//! Looks pages with the real store and HTTP transport, against a camera that
//! the test controls. Each mutation must name the camera start that the
//! phone read, and nothing else.

mod support;

use std::{
    env, fs,
    sync::{Arc, Mutex},
    time::Duration,
};

use grkit_core::{cover::Cover, effects};
use grkit_protocol::looks::PendingChange;
use nsh_core::geometry::Point;
use nsh_core::prelude::Points;
use nsh_testing::{DialogAnswer, StubResponse, StubRoute};
use serde_json::{Value, json};
use support::phone::*;

#[test]
fn turning_a_look_off_patches_it_at_once() {
    let _lock = ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let environment = TestEnvironment::new();
    let (mut app, camera, network) = start_phone(&environment, Camera::new());
    open_looks(&mut app);
    app.press("text:Tri-X 400").unwrap();
    app.wait_for_within("Show in Camera Menu", WAIT).unwrap();
    app.press("role:switch[Show in Camera Menu]").unwrap();
    until(&mut app, || !camera.lock().unwrap().looks[1].enabled);
    app.wait_for_within("role:switch[Show in Camera Menu]", WAIT)
        .unwrap();
    assert_eq!(count(&network, "PATCH", "/v1/looks/trix-400-mono-v1"), 1);
    // A change needs no read of its own before it.
    assert!(
        !network
            .requests()
            .iter()
            .any(|r| r.method == "GET" && r.url.ends_with("/v1/looks/trix-400-mono-v1"))
    );
}

#[test]
fn a_look_moves_off_the_camera_and_back() {
    let _lock = ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let environment = TestEnvironment::new();
    let (mut app, camera, network) = start_phone(&environment, Camera::new());
    open_looks(&mut app);
    app.press("text:Night").unwrap();
    app.wait_for_within("Show in Camera Menu", WAIT).unwrap();
    choose_more(&mut app, "Move Off Camera", |_| {
        DialogAnswer::Press("OK".into())
    });
    until(&mut app, || camera.lock().unwrap().looks[2].stored);
    // The page of a Look on the card only puts it back.
    app.wait_for_within("role:button[Put on Camera]", WAIT)
        .unwrap();
    app.press("role:button[Put on Camera]").unwrap();
    until(&mut app, || !camera.lock().unwrap().looks[2].stored);
    let patches: Vec<Value> = network
        .requests()
        .iter()
        .filter(|r| r.method == "PATCH" && r.url.ends_with(&format!("/v1/looks/{CUSTOM}")))
        .map(|r| serde_json::from_slice(body(r)).unwrap())
        .collect();
    assert_eq!(
        patches,
        [
            json!({"place": "card", "activeOff": false}),
            json!({"place": "camera", "activeOff": false})
        ]
    );
}

#[test]
fn the_looks_on_the_card_only_end_the_cameras_list() {
    let _lock = ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let environment = TestEnvironment::new();
    let mut state = Camera::new();
    state.looks[2].stored = true;
    let (mut app, _camera, _network) = start_phone(&environment, state);
    open_looks(&mut app);
    app.wait_for_within("On Card Only", WAIT).unwrap();
    // One list: no part of the tab for the card.
    assert_eq!(app.screen().count("text:Card").unwrap(), 0);
    app.press("text:Night").unwrap();
    app.wait_for_within("role:button[Put on Camera]", WAIT)
        .unwrap();
}

#[test]
fn a_long_card_list_makes_only_the_looks_near_the_screen() {
    let _lock = ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let environment = TestEnvironment::new();
    let mut state = Camera::new();
    let ids: Vec<&'static str> = (0..100)
        .map(|i| &*Box::leak(format!("card-{i}").into_boxed_str()))
        .collect();
    for &id in &ids {
        let mut look = state.looks[2].clone();
        (look.id, look.name, look.stored) = (id, id.into(), true);
        state.looks.push(look);
    }
    let (mut app, _camera, _network) = start_phone(&environment, state);
    open_looks(&mut app);
    app.wait_for_within("On Card Only", WAIT).unwrap();
    // Each cell made starts a preview, which reads the Look's file.
    let made = ids
        .iter()
        .filter(|id| app.screen().count(&format!("id:stored:{id}")).unwrap() > 0)
        .count();
    assert!(made > 0 && made < ids.len(), "{made} of {} made", ids.len());
}

#[test]
fn a_disconnected_camera_shows_only_the_phones_looks() {
    let _lock = ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let environment = TestEnvironment::new();
    let mut state = Camera::new();
    state.looks[1].enabled = false;
    let (mut app, _camera, _network) = start_phone(&environment, state);
    open_looks(&mut app);
    app.wait_for_within("Not in Camera Menu", WAIT).unwrap();
    app.press("role:button[Camera]").unwrap();
    app.on_dialog(|_| DialogAnswer::Press("Disconnect".into()));
    app.press("label:Disconnect").unwrap();
    // The saved camera keeps its Updates row: the page says it is not
    // connected.
    app.wait_for_within("Not Connected", WAIT).unwrap();
    app.wait_for_within("role:button[Connect]", WAIT).unwrap();
    // The Film Looks tab stays, without the Film Looks that the phone last read.
    app.press("role:button[Film Looks]").unwrap();
    app.wait_for_within("No Local Film Looks", WAIT).unwrap();
    app.wait_for_gone("Not in Camera Menu", WAIT).unwrap();
}

#[test]
fn a_lost_camera_keeps_the_film_looks_tab() {
    let _lock = ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let environment = TestEnvironment::new();
    let (mut app, camera, _network) = start_phone(&environment, Camera::new());
    open_looks(&mut app);
    camera.lock().unwrap().gone = true;
    // The tab shows what the phone keeps, not the camera tab.
    app.wait_for_within("No Local Film Looks", Duration::from_secs(40))
        .unwrap();
}

#[test]
fn a_restarted_camera_asks_to_check_the_looks_again() {
    let _lock = ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let environment = TestEnvironment::new();
    let mut state = Camera::new();
    state.refuse = Some((409, "context_changed"));
    let (mut app, camera, network) = start_phone(&environment, state);
    open_looks(&mut app);
    app.press("text:Tri-X 400").unwrap();
    app.wait_for_within("Show in Camera Menu", WAIT).unwrap();
    let reads = count(&network, "GET", "/v1/looks");
    let titles = Arc::new(Mutex::new(Vec::new()));
    let seen = titles.clone();
    app.on_dialog(move |dialog| {
        seen.lock()
            .unwrap()
            .push(dialog.title.clone().unwrap_or_default());
        DialogAnswer::Press("OK".into())
    });
    app.press("role:switch[Show in Camera Menu]").unwrap();
    until(&mut app, || !titles.lock().unwrap().is_empty());
    assert_eq!(titles.lock().unwrap().as_slice(), ["Film Looks Changed"]);
    // The phone reads the Looks again, so a second try names the new start.
    until(&mut app, || count(&network, "GET", "/v1/looks") > reads);
    assert!(camera.lock().unwrap().looks[1].enabled);
}

#[test]
fn an_official_look_is_renamed_like_an_imported_one() {
    let _lock = ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let environment = TestEnvironment::new();
    let (mut app, camera, network) = start_phone(&environment, Camera::new());
    open_looks(&mut app);
    app.press("text:Tri-X 400").unwrap();
    app.wait_for_within("Show in Camera Menu", WAIT).unwrap();
    unsafe { std::env::set_var("GRKIT_TEST_NAME", "Tri-X 400 Push") };
    choose_more(&mut app, "Rename", |_| DialogAnswer::Press("OK".into()));
    until(&mut app, || {
        camera.lock().unwrap().looks[1].name == "Tri-X 400 Push"
    });
    unsafe { std::env::remove_var("GRKIT_TEST_NAME") };
    let patches: Vec<Value> = network
        .requests()
        .iter()
        .filter(|r| r.method == "PATCH" && r.url.ends_with(&format!("/v1/looks/{TRIX}")))
        .map(|r| serde_json::from_slice(body(r)).unwrap())
        .collect();
    assert_eq!(patches, [json!({"name": "Tri-X 400 Push"})]);
}

#[test]
fn an_official_look_changes_its_cover_and_only_its_icon() {
    let _lock = ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let environment = TestEnvironment::new();
    let (mut app, camera, network) = start_phone(&environment, Camera::new());
    open_looks(&mut app);
    app.press("text:Tri-X 400").unwrap();
    app.wait_for_within("Show in Camera Menu", WAIT).unwrap();
    app.press("role:button[Cover]").unwrap();
    app.wait_for_within("Film Name", WAIT).unwrap();
    // The second color set of the editor, named by its look.
    app.press("label:Kodak Yellow").unwrap();
    app.press("role:button[Save]").unwrap();
    until(&mut app, || {
        camera.lock().unwrap().looks[1].pending.is_some()
    });
    let puts = content_puts(&network, TRIX);
    let [(Some(cover), body)] = puts.as_slice() else {
        panic!("one PUT with a cover: {puts:?}");
    };
    let Cover::Film(film) = cover else {
        panic!("a film cover: {cover:?}");
    };
    let second = grkit_core::cover::find_look(grkit_core::cover::EDITOR_LOOKS[1]).unwrap();
    assert_eq!(film.colors, Some(second.colors()));
    // Same ID, name and effect: only the icon changes, to the cover.
    let (original, _) = effects::decode(&grf(TRIX)).unwrap();
    let (effect, icon) = effects::decode(body).unwrap();
    assert_eq!(effect, original);
    assert_eq!(icon, cover.pixels().unwrap());
    // Back on the Look, which the camera shows after it starts again.
    app.wait_for_within("Built-in · B&W · Needs Restart", WAIT)
        .unwrap();
}

/// The Look goes with its film to a camera that takes film data, and without
/// it to a GRKit from before.
#[test]
fn an_official_look_comes_with_the_film_box_cover_of_the_card() {
    let _lock = ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let velvia: Value = grkit_core::effects::parse_json(
        include_str!("../../effects/velvia-100-v1/effect.json").as_bytes(),
    )
    .unwrap();
    let file = grkit_core::effects::compile_definition(&velvia).unwrap();
    let name = effects::filename("velvia-100-v1").unwrap();
    let catalog = json!({
        "schema": grkit_core::site::CATALOG_SCHEMA, "target": "gr3-2.21",
        "base_gamma": vec![0u16; 256],
        "effects": [{"id": "velvia-100-v1", "name": "Velvia 100", "monochrome": false,
            "file": name, "sha256": grkit_core::packaging::sha256(&file),
            "cover": velvia["icon"]}]
    });
    let site = |path: &str, body: Vec<u8>| {
        let mut answer = StubResponse::default();
        answer.status = 200;
        answer.body = body;
        (
            format!("GET https://release.test/effects/gr3-2.21/{path}"),
            StubRoute::Response(answer),
        )
    };
    for film_looks in [true, false] {
        let environment = TestEnvironment::new();
        // App 1.2 kept the cache with the data; the app removes that copy.
        let old_cache = environment.directory.join("look-cache-v1");
        std::fs::create_dir_all(&old_cache).unwrap();
        let mut camera = Camera::new();
        // Color Looks have the film box cover, B&W Looks the gray one.
        camera.official_covers = "colorFilmBox";
        camera.film_looks = film_looks;
        let (mut app, camera, network) = start_phone_with(
            &environment,
            camera,
            vec![
                site("catalog.json", serde_json::to_vec(&catalog).unwrap()),
                site(&name, file.clone()),
            ],
        );
        open_looks(&mut app);
        app.on_dialog(|_| DialogAnswer::Press("Add".into()));
        app.press("label:Add Film Looks").unwrap();
        app.wait_for_within("Velvia 100", WAIT).unwrap();
        app.press("label:Add Velvia 100").unwrap();
        until(&mut app, || camera.lock().unwrap().looks.len() == 4);
        assert!(!old_cache.exists());
        let film_box = Cover::from_json(&velvia["icon"]).unwrap().film_box();
        let puts = content_puts(&network, "velvia-100-v1");
        let [(Some(cover), body)] = puts.as_slice() else {
            panic!("one PUT with a cover: {puts:?}");
        };
        assert_eq!(cover, &film_box);
        let sent = if film_looks {
            file.clone()
        } else {
            effects::without_film(&file).unwrap()
        };
        let (effect, icon) = effects::decode(body).unwrap();
        assert_eq!(effect, effects::decode(&sent).unwrap().0);
        assert_eq!(icon, film_box.pixels().unwrap());
    }
}

#[test]
fn the_default_cover_puts_an_official_look_back_on_the_scheme() {
    let _lock = ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let environment = TestEnvironment::new();
    let film_box = Cover::from_json(&definition(TRIX)["icon"])
        .unwrap()
        .film_box();
    let mut camera = Camera::new();
    camera.looks[1].default_cover = film_box.to_json();
    let (mut app, camera, network) = start_phone(&environment, camera);
    open_looks(&mut app);
    app.press("text:Tri-X 400").unwrap();
    app.wait_for_within("Show in Camera Menu", WAIT).unwrap();
    app.press("role:button[Cover]").unwrap();
    app.wait_for_within("Restore Default Cover", WAIT).unwrap();
    app.press("role:button[Restore Default Cover]").unwrap();
    until(&mut app, || {
        camera.lock().unwrap().looks[1].pending.is_some()
    });
    let puts = content_puts(&network, TRIX);
    let [(Some(cover), body)] = puts.as_slice() else {
        panic!("one PUT with a cover: {puts:?}");
    };
    assert_eq!(cover, &film_box);
    assert_eq!(effects::decode(body).unwrap().1, film_box.pixels().unwrap());
}

#[test]
fn a_busy_camera_asks_for_the_shooting_screen() {
    let _lock = ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let environment = TestEnvironment::new();
    let mut state = Camera::new();
    state.refuse = Some((503, "camera_busy"));
    let (mut app, camera, _network) = start_phone(&environment, state);
    open_looks(&mut app);
    app.press("text:Tri-X 400").unwrap();
    app.wait_for_within("Show in Camera Menu", WAIT).unwrap();
    let titles = Arc::new(Mutex::new(Vec::new()));
    let seen = titles.clone();
    app.on_dialog(move |dialog| {
        seen.lock()
            .unwrap()
            .push(dialog.title.clone().unwrap_or_default());
        DialogAnswer::Press("OK".into())
    });
    app.press("role:switch[Show in Camera Menu]").unwrap();
    until(&mut app, || !titles.lock().unwrap().is_empty());
    assert_eq!(titles.lock().unwrap().as_slice(), ["Camera Busy"]);
    assert!(camera.lock().unwrap().looks[1].enabled);
}

#[test]
fn a_look_that_waits_for_a_restart_says_so() {
    let _lock = ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let environment = TestEnvironment::new();
    let mut state = Camera::new();
    // A Look that the phone added: the camera does not list it yet.
    state.looks[2].pending = Some(PendingChange::Add);
    let (mut app, _camera, network) = start_phone(&environment, state);
    open_looks(&mut app);
    app.wait_for_within("1 Change Applies After Restart", WAIT)
        .unwrap();
    app.wait_for_within("label:Night, Needs Restart", WAIT)
        .unwrap();
    app.press("text:Night").unwrap();
    app.wait_for_within("Show in Camera Menu", WAIT).unwrap();
    // The camera cannot show or hide a Look that it does not list.
    let _ = app.press("role:switch[Show in Camera Menu]");
    app.wait(Duration::from_millis(300)).unwrap();
    assert_eq!(count(&network, "PATCH", "/v1/looks/lut-night"), 0);
}

/// Choose `action` in the More menu of a Look's page, and answer the
/// dialog that it opens, by its title, with `answer`.
fn choose_more(
    app: &mut nsh_testing::Headless,
    action: &'static str,
    answer: impl Fn(Option<&str>) -> DialogAnswer + Send + 'static,
) {
    app.on_dialog(move |dialog| {
        if dialog.sheet {
            DialogAnswer::Press(action.into())
        } else {
            answer(dialog.title.as_deref())
        }
    });
    app.press("label:More").unwrap();
}

#[test]
fn deleting_the_look_in_use_switches_the_camera_to_off() {
    let _lock = ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let environment = TestEnvironment::new();
    let mut state = Camera::new();
    state.looks[0].used_by = 0;
    let (mut app, camera, network) = start_phone(&environment, state);
    open_looks(&mut app);
    app.press("text:Portra 400").unwrap();
    app.wait_for_within("Show in Camera Menu", WAIT).unwrap();
    choose_more(&mut app, "Delete Film Look", |_| {
        DialogAnswer::Press("Delete".into())
    });
    app.wait_for_within("In Camera Menu", WAIT).unwrap();
    app.wait_for_gone("text:Portra 400", WAIT).unwrap();
    assert!(camera.lock().unwrap().selected.is_none());
    assert!(
        network.requests().iter().any(|r| r.method == "DELETE"
            && r.url.ends_with("/v1/looks/portra-400-endura-v1?active=off"))
    );
}

#[test]
fn the_look_in_use_opens_over_the_camera_tab_and_closes_when_deleted() {
    let _lock = ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let environment = TestEnvironment::new();
    let mut state = Camera::new();
    state.looks[0].used_by = 0;
    let (mut app, _camera, _network) = start_phone(&environment, state);
    app.wait_for_within("label:Disconnect", WAIT).unwrap();
    wait_for_sheet_closed(&mut app);
    app.press("label:Current Film Look, Portra 400").unwrap();
    app.wait_for_within("Show in Camera Menu", WAIT).unwrap();
    choose_more(&mut app, "Delete Film Look", |_| {
        DialogAnswer::Press("Delete".into())
    });
    app.wait_for_gone("Show in Camera Menu", WAIT).unwrap();
    // Back on the camera tab, which the page opened over.
    assert!(app.screen().matches("label:Disconnect").unwrap());
    assert!(!app.screen().matches("In Camera Menu").unwrap());
}

#[test]
fn a_look_that_recipes_use_is_not_deleted() {
    let _lock = ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let environment = TestEnvironment::new();
    let (mut app, _camera, network) = start_phone(&environment, Camera::new());
    open_looks(&mut app);
    app.press("text:Portra 400").unwrap();
    app.wait_for_within("Show in Camera Menu", WAIT).unwrap();
    choose_more(&mut app, "Delete Film Look", |title| {
        assert_eq!(title, Some("Can’t Delete Portra 400"));
        DialogAnswer::Press("OK".into())
    });
    app.wait(Duration::from_millis(300)).unwrap();
    assert_eq!(count(&network, "DELETE", "portra-400-endura-v1"), 0);
}

#[test]
fn a_refused_change_explains_the_pending_update() {
    let _lock = ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let environment = TestEnvironment::new();
    let mut state = Camera::new();
    state.refuse = Some((409, "software_pending"));
    let (mut app, camera, _network) = start_phone(&environment, state);
    open_looks(&mut app);
    app.press("text:Tri-X 400").unwrap();
    app.wait_for_within("Show in Camera Menu", WAIT).unwrap();
    let titles = Arc::new(Mutex::new(Vec::new()));
    let seen = titles.clone();
    app.on_dialog(move |dialog| {
        seen.lock()
            .unwrap()
            .push(dialog.title.clone().unwrap_or_default());
        DialogAnswer::Press("OK".into())
    });
    app.press("role:switch[Show in Camera Menu]").unwrap();
    until(&mut app, || !titles.lock().unwrap().is_empty());
    assert_eq!(titles.lock().unwrap().as_slice(), ["GRKit Update Waiting"]);
    assert!(camera.lock().unwrap().looks[1].enabled);
}

#[test]
fn the_moves_of_edit_go_to_the_camera_as_one_order_on_done() {
    let _lock = ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let environment = TestEnvironment::new();
    let (mut app, camera, network) = start_phone(&environment, Camera::new());
    open_looks(&mut app);
    // In Edit, the handle of Night, the third row, dragged up two rows.
    app.press("role:button[Edit]").unwrap();
    app.wait_for_within("Drag to move Night", WAIT).unwrap();
    app.drag(
        "label:Drag to move Night",
        Point {
            x: Points(0.0),
            y: Points(-128.0),
        },
        nsh_testing::DragOptions::default(),
    )
    .unwrap();
    // The move shows at once; the camera hears of it on Done, once.
    app.wait(Duration::from_millis(400)).unwrap();
    assert_eq!(count(&network, "PUT", "/looks/order"), 0);
    // The let-go row slides into its gap before the move counts.
    app.wait(Duration::from_millis(300)).unwrap();
    app.press("role:button[Done]").unwrap();
    until(&mut app, || camera.lock().unwrap().order_revision > 1);
    let ids: Vec<&str> = camera.lock().unwrap().looks.iter().map(|e| e.id).collect();
    assert_eq!(ids, [CUSTOM, PORTRA, TRIX]);
    assert_eq!(count(&network, "PUT", "/looks/order"), 1);
}

#[test]
fn a_disconnect_ends_edit() {
    let _lock = ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let environment = TestEnvironment::new();
    let (mut app, _camera, _network) = start_phone(&environment, Camera::new());
    open_looks(&mut app);
    app.press("role:button[Edit]").unwrap();
    app.wait_for_within("role:button[Done]", WAIT).unwrap();
    app.press("role:button[Camera]").unwrap();
    app.on_dialog(|_| DialogAnswer::Press("Disconnect".into()));
    app.press("label:Disconnect").unwrap();
    app.wait_for_gone("label:/^Updates/", WAIT).unwrap();
    app.press("role:button[Connect] >> nth=0").unwrap();
    // The next connection opens the list in Browse.
    open_looks(&mut app);
    app.wait_for_within("role:button[Edit]", WAIT).unwrap();
    app.wait_for_gone("role:button[Done]", WAIT).unwrap();
}

#[test]
fn a_second_add_during_a_download_is_not_left_adding() {
    let _lock = ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let environment = TestEnvironment::new();
    let effect = |id: &str| -> (Value, Vec<u8>, String) {
        let path = format!("{}/../effects/{id}/effect.json", env!("CARGO_MANIFEST_DIR"));
        let value = grkit_core::effects::parse_json(&fs::read(path).unwrap()).unwrap();
        let file = grkit_core::effects::compile_definition(&value).unwrap();
        (value, file, effects::filename(id).unwrap())
    };
    let (velvia, velvia_file, velvia_name) = effect("velvia-100-v1");
    let (astia, astia_file, astia_name) = effect("astia-100f-v1");
    let entry = |id: &str, name: &str, value: &Value, file: &[u8], path: &str| {
        json!({"id": id, "name": name, "monochrome": false, "file": path,
            "sha256": grkit_core::packaging::sha256(file), "cover": value["icon"]})
    };
    let catalog = json!({
        "schema": grkit_core::site::CATALOG_SCHEMA, "target": "gr3-2.21",
        "base_gamma": vec![0u16; 256],
        "effects": [
            entry("velvia-100-v1", "Velvia 100", &velvia, &velvia_file, &velvia_name),
            entry("astia-100f-v1", "Astia 100F", &astia, &astia_file, &astia_name),
        ]
    });
    let site = |path: &str, body: Vec<u8>, delay: Duration| {
        let mut answer = StubResponse::default();
        answer.status = 200;
        answer.body = body;
        answer.delay = delay;
        (
            format!("GET https://release.test/effects/gr3-2.21/{path}"),
            StubRoute::Response(answer),
        )
    };
    let (mut app, camera, _network) = start_phone_with(
        &environment,
        Camera::new(),
        vec![
            site(
                "catalog.json",
                serde_json::to_vec(&catalog).unwrap(),
                Duration::ZERO,
            ),
            site(&velvia_name, velvia_file, Duration::from_millis(600)),
            site(&astia_name, astia_file, Duration::ZERO),
        ],
    );
    open_looks(&mut app);
    // Each add is confirmed.
    app.on_dialog(|_| DialogAnswer::Press("Add".into()));
    app.press("label:Add Film Looks").unwrap();
    app.wait_for_within("Astia 100F", WAIT).unwrap();
    app.press("label:Add Velvia 100").unwrap();
    // The second tile waits for the first; a press on it does nothing.
    let _ = app.press("label:Add Astia 100F");
    until(&mut app, || camera.lock().unwrap().looks.len() == 4);
    app.wait_for_within("label:Add Astia 100F", WAIT).unwrap();
    app.wait(Duration::from_millis(200)).unwrap();
    app.press("label:Add Astia 100F").unwrap();
    until(&mut app, || camera.lock().unwrap().looks.len() == 5);
}

#[test]
fn an_order_done_during_another_change_goes_after_it() {
    let _lock = ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let environment = TestEnvironment::new();
    let mut state = Camera::new();
    state.write_delay = Duration::from_millis(600);
    let (mut app, camera, network) = start_phone(&environment, state);
    open_looks(&mut app);
    app.press("role:button[Edit]").unwrap();
    app.wait_for_within("Drag to move Night", WAIT).unwrap();
    app.drag(
        "label:Drag to move Night",
        Point {
            x: Points(0.0),
            y: Points(-128.0),
        },
        nsh_testing::DragOptions::default(),
    )
    .unwrap();
    app.wait(Duration::from_millis(300)).unwrap();
    // Done while a change of the menu runs: the order waits for it.
    app.press("label:Hide Tri-X 400 in the camera menu")
        .unwrap();
    app.press("role:button[Done]").unwrap();
    assert_eq!(count(&network, "PUT", "/looks/order"), 0);
    until(&mut app, || count(&network, "PUT", "/looks/order") == 1);
    until(&mut app, || camera.lock().unwrap().order_revision > 1);
    assert!(
        !camera
            .lock()
            .unwrap()
            .looks
            .iter()
            .any(|l| l.id == TRIX && l.enabled)
    );
    assert_eq!(camera.lock().unwrap().looks[0].id, CUSTOM);
}

#[test]
fn a_refused_rename_keeps_the_typed_name() {
    let _lock = ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let environment = TestEnvironment::new();
    let mut state = Camera::new();
    state.refuse = Some((409, "software_pending"));
    let (mut app, camera, _network) = start_phone(&environment, state);
    open_looks(&mut app);
    app.press("text:Tri-X 400").unwrap();
    app.wait_for_within("Show in Camera Menu", WAIT).unwrap();
    let titles = Arc::new(Mutex::new(Vec::new()));
    let seen = titles.clone();
    unsafe { std::env::set_var("GRKIT_TEST_NAME", "Tri-X 400 Push") };
    choose_more(&mut app, "Rename", move |title| {
        seen.lock()
            .unwrap()
            .push(title.unwrap_or_default().to_owned());
        DialogAnswer::Press("OK".into())
    });
    until(&mut app, || !titles.lock().unwrap().is_empty());
    app.wait(Duration::from_millis(300)).unwrap();
    // The next alert opens with the refused text.
    unsafe { std::env::set_var("GRKIT_TEST_NAME", "<keep>") };
    app.press("label:More").unwrap();
    until(&mut app, || {
        camera.lock().unwrap().looks[1].name == "Tri-X 400 Push"
    });
    unsafe { std::env::remove_var("GRKIT_TEST_NAME") };
}

#[test]
fn a_drag_saves_the_order_at_a_large_text_size() {
    let _lock = ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let environment = TestEnvironment::new();
    let mut state = Camera::new();
    state.font_scale = 2.0;
    let (mut app, camera, _network) = start_phone(&environment, state);
    open_looks(&mut app);
    app.press("role:button[Edit]").unwrap();
    app.wait_for_within("Drag to move Night", WAIT).unwrap();
    app.drag(
        "label:Drag to move Night",
        Point {
            x: Points(0.0),
            y: Points(-600.0),
        },
        nsh_testing::DragOptions::default(),
    )
    .unwrap();
    // The let-go row slides into its gap before the move counts.
    app.wait(Duration::from_millis(300)).unwrap();
    app.press("role:button[Done]").unwrap();
    until(&mut app, || camera.lock().unwrap().order_revision > 1);
    let ids: Vec<&str> = camera.lock().unwrap().looks.iter().map(|e| e.id).collect();
    assert_eq!(ids, [CUSTOM, PORTRA, TRIX]);
}

#[test]
fn a_look_page_shows_the_photos_taken_with_the_look() {
    let _lock = ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let environment = TestEnvironment::new();
    let mut camera = Camera::new();
    camera.photo = Some(TRIX);
    let (mut app, _camera, network) = start_phone(&environment, camera);
    open_looks(&mut app);
    app.press("text:Tri-X 400").unwrap();
    app.wait_for_within("Photos", WAIT).unwrap();
    until(&mut app, || {
        count(&network, "GET", "/v1/photos/100RICOH/R0000001.JPG/preview") == 1
    });
    assert!(network.requests().iter().any(|r| {
        r.method == "GET" && r.url.ends_with(&format!("/v1/photos?look={TRIX}&limit=12"))
    }));
}

#[test]
fn a_camera_without_the_photos_route_still_edits_looks() {
    let _lock = ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let environment = TestEnvironment::new();
    let mut state = Camera::new();
    state.photos_unavailable = true;
    state.grkit_version = Some("1.7.4");
    let (mut app, camera, network) = start_phone(&environment, state);
    open_looks(&mut app);
    app.press("text:Tri-X 400").unwrap();
    until(&mut app, || {
        network
            .requests()
            .iter()
            .any(|r| r.url.contains("/v1/photos?look="))
    });
    app.wait_for_gone("text:Photos", WAIT).unwrap();
    app.press("role:switch[Show in Camera Menu]").unwrap();
    until(&mut app, || !camera.lock().unwrap().looks[1].enabled);
}
