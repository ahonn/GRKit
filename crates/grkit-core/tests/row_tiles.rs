//! The tiles of the values of later settings rows (module.toml `row_icons`)
//! are those that `examples/module-icons.rs` draws.

#[path = "../examples/module-icons.rs"]
#[allow(dead_code)]
mod icons;

use grkit_core::png;
use std::path::PathBuf;

#[test]
fn row_tiles_are_those_of_the_generator() {
    let modules = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../modules");
    for (module, name, label) in icons::ROW_TILES {
        let pixels = icons::text_tile(label).unwrap();
        let file = std::fs::read(modules.join(module).join("tiles").join(name)).unwrap();
        let expected = png::encode_rgba8(40, 40, &pixels).unwrap();
        assert_eq!(
            png::decode_rgba8(&file).unwrap().2,
            pixels,
            "{module}/{name}"
        );
        assert_eq!(
            file, expected,
            "{module}/{name} is the encoding of the generator"
        );
    }
}
