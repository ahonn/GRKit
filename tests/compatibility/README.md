# GRKit v1 compatibility fixtures

The Rust files freeze the consumer types that shipped with older apps. Keep them independent of the live protocol crate. To reproduce them from the repository root, run

```sh
git show app-v1.0.0:crates/grkit-protocol/src/props.rs > tests/compatibility/props_v100.rs
git show app-v1.2.1:crates/grkit-protocol/src/update.rs > tests/compatibility/update_v121.rs
```

The JSON cases are small synthetic examples with test identifiers. The suffix names the runtime version. They preserve the following wire shapes.

| Case | Source |
| --- | --- |
| props170, catalog170 | app-v1.0.0 app/tests/modules_http.rs with module settings enabled and two Grain levels |
| looks170, recipes170, events170 | v1.7.0 crates/grkit-protocol/src/{looks,recipes,changes}.rs with empty lists |
| props173 | v1.7.3 crates/grkit-protocol/src/props.rs and the feature mask in crates/grkit-serve/src/api.rs |
| update174 | app-v1.2.1 app/tests/update_http.rs summary and inventory with a confirmed 1.7.4 update |
| photos175 | v1.7.5 crates/grkit-protocol/src/photos.rs and app-v1.3.0 app/tests/support/phone.rs |
| requests | app-v1.0.0 app/tests/modules_http.rs, app-v1.2.1 app/src/camera_api/modules.rs and app-v1.3.0 app/tests/looks_http.rs with representative identifiers |

Run `cargo test --locked -p grkit-protocol -p grkit-serve --test compatibility` at the root and `cargo test --locked --test compatibility` in app. Existing CI test jobs discover these targets. No camera, historical checkout or network is needed with dependencies cached.

These tests exercise current app parsers, historical deserializers, route dispatch and request admission. They do not execute old app binaries or emulate firmware. Keep older cases intact when adding another generation.
