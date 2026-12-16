// Frozen consumers. A round trip through only the current types cannot catch a rename.
#[path = "../../../tests/compatibility/props_v100.rs"]
mod old_props;
#[path = "../../../tests/compatibility/update_v121.rs"]
mod old_update;
use grkit_protocol::{photos::PhotosResponse, props::PropsResponse, update::UpdateResource};
use serde_json::Value;

fn samples() -> Value {
    serde_json::from_str(include_str!("../../../tests/compatibility/v1.json")).unwrap()
}

#[test]
fn old_and_current_phones_agree_on_required_props() {
    let samples = samples();
    for (key, features) in [("props170", 123), ("props173", 251)] {
        let props: PropsResponse = serde_json::from_value(samples[key].clone()).unwrap();
        assert_eq!(props.capabilities.look_features(), features);
        let wire = serde_json::to_value(&props).unwrap();
        let old: old_props::PropsResponse = serde_json::from_value(wire).unwrap();
        assert_eq!(old.boot_id, "boot-test");
        assert!(old.capabilities.module_settings.write);
        assert_eq!(old.grkit.version, props.grkit.version);
    }
}

#[test]
fn update_waiting_for_restart_survives_a_phone_upgrade() {
    let resource: UpdateResource = serde_json::from_value(samples()["update174"].clone()).unwrap();
    let old: old_update::UpdateResource =
        serde_json::from_value(serde_json::to_value(resource).unwrap()).unwrap();
    assert_eq!(old.inventory.state, old_update::JournalState::Confirmed);
    let request = old.request.unwrap();
    assert_eq!(request.request_id, "update-1");
    assert_eq!(request.phase, old_update::RequestPhase::AwaitingRestart);
    assert!(!request.cancellable);
}

#[test]
fn photos_without_orientation_or_next_cursor_are_complete() {
    let response: PhotosResponse = serde_json::from_value(samples()["photos175"].clone()).unwrap();
    assert_eq!(response.photos[0].tone, Some(32768));
    assert_eq!(response.photos[0].orientation, None);
    assert!(response.next.is_none());
}
