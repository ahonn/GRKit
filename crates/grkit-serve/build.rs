//! Embeds the official Looks of this build in the service: each effect of
//! `effects/`, compiled as `grkit effects build` compiles it for the release
//! statement, and `effects/history.json`, in one ZIP (`OFFICIAL_LOOKS`). The
//! service brings an official Look of an earlier release on the card up to
//! date with it (`resources::looks::upgrade`).
use std::{
    collections::BTreeMap,
    env, fs,
    io::{Cursor, Write},
    path::PathBuf,
};
use zip::{write::SimpleFileOptions, CompressionMethod, DateTime, ZipWriter};

const OFFICIAL_LOOKS: &str = "official-looks.zip";

fn main() {
    let effects = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap()).join("../../effects");
    println!("cargo:rerun-if-changed={}", effects.display());
    let mut entries = BTreeMap::new();
    // The build host is not the card of the camera.
    #[allow(clippy::disallowed_methods)]
    let directories = fs::read_dir(&effects).expect("read effects/");
    for directory in directories {
        let path = directory.unwrap().path().join("effect.json");
        if !path.is_file() {
            continue;
        }
        let definition = grkit_core::effects::parse_json(&fs::read(&path).unwrap()).unwrap();
        let file = grkit_core::effects::compile_definition(&definition)
            .unwrap_or_else(|error| panic!("{}: {error:#}", path.display()));
        let id = definition["effect_id"].as_str().unwrap();
        entries.insert(format!("{id}.GRF"), file);
    }
    entries.insert(
        "history.json".to_owned(),
        fs::read(effects.join("history.json")).expect("read effects/history.json"),
    );
    // Deflated with a fixed time, so that the same effects give the same bytes.
    let options = SimpleFileOptions::default()
        .compression_method(CompressionMethod::Deflated)
        .last_modified_time(DateTime::default());
    let mut archive = ZipWriter::new(Cursor::new(Vec::new()));
    for (name, bytes) in entries {
        archive.start_file(name, options).unwrap();
        archive.write_all(&bytes).unwrap();
    }
    let zip = archive.finish().unwrap().into_inner();
    let out = PathBuf::from(env::var("OUT_DIR").unwrap()).join(OFFICIAL_LOOKS);
    fs::write(out, zip).unwrap();
}
