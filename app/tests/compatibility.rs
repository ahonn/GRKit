use grkit_app::domain::{
    changes::{ChangeEvent, ChangeKind, parse_event},
    looks::parse_looks,
    modules::{CatalogRead, parse_module_catalog},
    recipes::parse_recipes,
    service::{ProblemCode, read_problem},
};
use serde_json::Value;

#[test]
fn early_camera_lists_and_catalog_are_readable() {
    let fixtures: Value =
        serde_json::from_str(include_str!("../../tests/compatibility/v1.json")).unwrap();
    let wire = |key: &str| serde_json::to_vec(&fixtures[key]).unwrap();
    let looks = parse_looks(&wire("looks170")).unwrap();
    assert_eq!(looks.max_loaded, 40);
    let recipes = parse_recipes(&wire("recipes170")).unwrap();
    assert_eq!(recipes.max_listed, 64);
    assert_eq!(recipes.boot_id, looks.boot_id);
    let CatalogRead::Ready(catalog) = parse_module_catalog(&wire("catalog170")).unwrap() else {
        panic!()
    };
    assert_eq!(catalog.modules[0].id, "GRAIN");
    assert_eq!(
        parse_module_catalog(br#"{"schema":999}"#).unwrap(),
        CatalogRead::TooNew
    );
}

#[test]
fn events_and_problems_tolerate_new_kinds() {
    let samples: Value =
        serde_json::from_str(include_str!("../../tests/compatibility/v1.json")).unwrap();
    let events = &samples["events170"];
    assert_eq!(
        parse_event(&events[0].to_string()),
        Some(ChangeEvent::Hello {
            boot_id: "boot-test".into()
        })
    );
    assert_eq!(
        parse_event(&events[1].to_string()),
        Some(ChangeEvent::Changed(ChangeKind::Settings))
    );
    assert_eq!(
        parse_event(r#"{"type":"changed","changed":"future"}"#),
        None
    );
    assert_eq!(
        read_problem(409, br#"{"code":"future_error"}"#).code,
        ProblemCode::Unknown
    );
}

#[test]
fn a_confirmed_historical_update_still_waits_for_restart() {
    use grkit_app::domain::{JournalState, UpdateResource, waits};
    let samples: Value =
        serde_json::from_str(include_str!("../../tests/compatibility/v1.json")).unwrap();
    let update: UpdateResource = serde_json::from_value(samples["update174"].clone()).unwrap();
    assert_eq!(update.inventory.state, JournalState::Confirmed);
    assert!(waits(update.request.as_ref().unwrap()));
}
