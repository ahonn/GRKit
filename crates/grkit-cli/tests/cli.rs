use grkit_core::{effects, testing};
use serde_json::{json, Value};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

/// The module files of the official modules, for the packages of the tests.
fn official_modules() -> Vec<String> {
    let directory = Path::new(env!("CARGO_TARGET_TMPDIR")).join("official-modules");
    fs::create_dir_all(&directory).unwrap();
    grkit_core::modules::OFFICIAL
        .iter()
        .map(|official| {
            // Tests run in parallel and share the directory: write each file
            // under another name and rename it, so that no grkit process
            // reads a file while a test rewrites it.
            let path = directory.join(format!("{}.GRM", official.id));
            let mut file = tempfile::NamedTempFile::new_in(&directory).unwrap();
            std::io::Write::write_all(&mut file, &testing::module(official.id)).unwrap();
            file.persist(&path).unwrap();
            text(&path).to_owned()
        })
        .collect()
}

/// The runtime build of a stand-in installer for `target`, in `root`: its
/// `build.json` and its `sd/` files.
fn write_build(root: &Path, target: &str) {
    let files = testing::runtime_files(&testing::marked_installer(target), target);
    for (name, bytes) in &files {
        let path = root.join("sd").join(name);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, bytes).unwrap();
    }
    fs::write(root.join("build.json"), testing::manifest(target, &files)).unwrap();
}

/// The shared stand-in build of `gr3-2.21`, which GR III and GR IIIx
/// packages need after the `gr3-2.10` build of a test.
fn gr3_221_build() -> String {
    static BUILD: std::sync::OnceLock<PathBuf> = std::sync::OnceLock::new();
    // Each test run writes the build again, once for all its parallel tests:
    // a build from an earlier run can hold runtime scripts that the
    // templates no longer produce. It is written under another name and
    // then takes the place of the earlier one.
    let root = BUILD.get_or_init(|| {
        let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join("gr3-2.21-build");
        let staging = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).unwrap();
        write_build(staging.path(), "gr3-2.21");
        let _ = fs::remove_dir_all(&root);
        fs::rename(staging.keep(), &root).unwrap();
        root
    });
    text(root).to_owned()
}

/// Run grkit. A `package` command without `--module` gets the official
/// modules, and one with a single `--build` of `gr3-2.10` gets the `gr3-2.21`
/// build too.
fn run(args: &[&str]) -> Output {
    let mut args: Vec<String> = args.iter().map(|arg| (*arg).to_owned()).collect();
    if args.first().is_some_and(|command| command == "package")
        && !args.iter().any(|arg| arg == "--module")
    {
        for module in official_modules() {
            args.extend(["--module".to_owned(), module]);
        }
    }
    let builds: Vec<&String> = args
        .windows(2)
        .filter(|pair| pair[0] == "--build")
        .map(|pair| &pair[1])
        .collect();
    if args.first().is_some_and(|command| command == "package")
        && builds.len() == 1
        && fs::read_to_string(Path::new(builds[0]).join("build.json"))
            .is_ok_and(|manifest| manifest.contains("\"gr3-2.10\""))
    {
        args.extend(["--build".to_owned(), gr3_221_build()]);
    }
    Command::new(env!("CARGO_BIN_EXE_grkit"))
        .args(&args)
        .output()
        .unwrap()
}

fn success(args: &[&str]) -> Value {
    let output = run(args);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    serde_json::from_slice(&output.stdout).unwrap()
}

/// A stand-in for a guide PDF, which the release builds with Typst.
const GUIDE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/guide.pdf");

fn text(path: &Path) -> &str {
    path.to_str().unwrap()
}

fn source() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../effects")
}

/// The number of effect definitions in `effects/`.
fn source_count() -> usize {
    fs::read_dir(source())
        .unwrap()
        .filter(|entry| entry.as_ref().unwrap().path().join("effect.json").is_file())
        .count()
}

fn write_definition(root: &Path, id: &str) {
    let mut definition: Value =
        serde_json::from_slice(&fs::read(source().join("red-filter-mono-v1/effect.json")).unwrap())
            .unwrap();
    definition["effect_id"] = json!(id);
    let directory = root.join(id);
    fs::create_dir_all(&directory).unwrap();
    fs::write(
        directory.join("effect.json"),
        serde_json::to_vec(&definition).unwrap(),
    )
    .unwrap();
}

fn compile(input: &Path, output: &Path) -> Output {
    run(&[
        "effects",
        "build",
        "--source",
        text(input),
        "--out",
        text(output),
    ])
}

fn fixture(root: &Path) -> (PathBuf, PathBuf) {
    let build = root.join("runtime");
    let effects = root.join("effects");
    success(&[
        "effects",
        "build",
        "--source",
        text(&source()),
        "--out",
        text(&effects),
    ]);
    write_build(&build, "gr3-2.10");
    (build, effects)
}

#[test]
fn exports_effects_without_overwriting() {
    let tmp = tempfile::tempdir().unwrap();
    let output = tmp.path().join("effects");
    let source = source();
    let args = [
        "effects",
        "build",
        "--source",
        text(&source),
        "--out",
        text(&output),
    ];
    let result = success(&args);
    assert_eq!(result["effects"], source_count());
    assert_eq!(fs::read_dir(&output).unwrap().count(), source_count());
    assert!(!run(&args).status.success());
}

#[test]
fn effect_compilation_is_independent_of_target_capacity() {
    let tmp = tempfile::tempdir().unwrap();
    let input = tmp.path().join("input");
    fs::create_dir(&input).unwrap();
    let empty = tmp.path().join("empty");
    assert!(compile(&input, &empty).status.success());
    assert_eq!(fs::read_dir(empty).unwrap().count(), 0);
    for index in 0..=grkit_core::abi::MAX_COUNT {
        write_definition(&input, &format!("custom-{index:04}"));
    }
    let output = tmp.path().join("compiled");
    let result = compile(&input, &output);
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    assert_eq!(
        serde_json::from_slice::<Value>(&result.stdout).unwrap()["effects"],
        grkit_core::abi::MAX_COUNT + 1
    );
    assert_eq!(
        fs::read_dir(&output).unwrap().count(),
        grkit_core::abi::MAX_COUNT + 1
    );

    let (build, _) = fixture(&tmp.path().join("package-input"));
    let archive = tmp.path().join("overflow.zip");
    let result = run(&[
        "package",
        "--guide",
        GUIDE,
        "--build",
        text(&build),
        "--effects",
        text(&output),
        "--out",
        text(&archive),
    ]);
    assert!(!result.status.success());
    assert!(String::from_utf8_lossy(&result.stderr)
        .contains(&format!("at most {}", grkit_core::abi::MAX_COUNT)));
    assert!(!archive.exists());
}

#[test]
fn actual_filename_collision_and_directory_identity_fail_before_output() {
    let tmp = tempfile::tempdir().unwrap();
    let input = tmp.path().join("input");
    let output = tmp.path().join("compiled");
    // These distinct IDs share the first 32 SHA-256 bits used by FAT filenames.
    for id in ["collision-55045", "collision-70885"] {
        assert_eq!(effects::filename(id).unwrap(), "45560C60.GRF");
        write_definition(&input, id);
    }
    let result = compile(&input, &output);
    assert!(!result.status.success());
    assert!(String::from_utf8_lossy(&result.stderr).contains("filename hash collision"));
    assert!(!output.exists());

    let input = tmp.path().join("mismatched");
    write_definition(&input, "custom-v1");
    fs::rename(input.join("custom-v1"), input.join("wrong-name")).unwrap();
    let result = compile(&input, &output);
    assert!(!result.status.success());
    assert!(String::from_utf8_lossy(&result.stderr).contains("directory must match"));
    assert!(!output.exists());
}

#[test]
fn compiled_directory_extras_and_changed_runtime_bytes_are_rejected() {
    for mutation in ["extra", "runtime"] {
        let tmp = tempfile::tempdir().unwrap();
        let (build, effects) = fixture(tmp.path());
        if mutation == "extra" {
            fs::write(effects.join("extra.txt"), b"unexpected").unwrap();
        } else {
            fs::write(build.join("sd/SCRIPT/STARTUP.TTL"), b"changed").unwrap();
        }
        let output = tmp.path().join("package.zip");
        let result = run(&[
            "package",
            "--guide",
            GUIDE,
            "--build",
            text(&build),
            "--effects",
            text(&effects),
            "--out",
            text(&output),
        ]);
        assert!(!result.status.success());
        let message = String::from_utf8_lossy(&result.stderr);
        assert!(
            message.contains(if mutation == "extra" {
                "Unexpected compiled effect entry"
            } else {
                "Runtime hash or size mismatch"
            }),
            "{message}"
        );
        assert!(!output.exists());
    }
}

#[cfg(unix)]
#[test]
fn symlink_definitions_and_compiled_effects_are_rejected() {
    use std::os::unix::fs::symlink;
    let tmp = tempfile::tempdir().unwrap();
    let input = tmp.path().join("input/red-filter-mono-v1");
    fs::create_dir_all(&input).unwrap();
    symlink(
        source().join("red-filter-mono-v1/effect.json"),
        input.join("effect.json"),
    )
    .unwrap();
    let output = tmp.path().join("compiled");
    assert!(!compile(input.parent().unwrap(), &output).status.success());
    assert!(!output.exists());

    let (build, effects) = fixture(&tmp.path().join("package-input"));
    let path = fs::read_dir(&effects)
        .unwrap()
        .next()
        .unwrap()
        .unwrap()
        .path();
    let target = tmp.path().join("external.grf");
    fs::rename(&path, &target).unwrap();
    symlink(&target, &path).unwrap();
    let result = run(&[
        "package",
        "--guide",
        GUIDE,
        "--build",
        text(&build),
        "--effects",
        text(&effects),
        "--out",
        text(&output),
    ]);
    assert!(!result.status.success());
    assert!(String::from_utf8_lossy(&result.stderr).contains("Expected a regular file"));
    assert!(!output.exists());
}

#[test]
fn package_roundtrip_and_output_ownership() {
    let tmp = tempfile::tempdir().unwrap();
    let (build, effects) = fixture(tmp.path());
    let zip = tmp.path().join("package.zip");
    let args = [
        "package",
        "--guide",
        GUIDE,
        "--build",
        text(&build),
        "--effects",
        text(&effects),
        "--out",
        text(&zip),
    ];
    let packaged = success(&args);
    // Fifteen runtime, package list, and document entries (a core file for
    // each GR III build), the official modules that GR III installs, then one
    // per effect.
    let modules = grkit_core::modules::OFFICIAL
        .iter()
        .filter(|module| grkit_core::modules::installs_on(module.id, &grkit_core::camera::GR3))
        .count();
    assert!(modules < grkit_core::modules::OFFICIAL.len());
    assert_eq!(packaged["entries"], 15 + modules + source_count());
    assert_eq!(success(&["verify", text(&zip)])["effects"], source_count());
    let before = fs::read(&zip).unwrap();
    assert!(!run(&args).status.success());
    assert_eq!(fs::read(&zip).unwrap(), before);
    fs::write(build.join("sd/unlisted"), b"unexpected").unwrap();
    let rejected = tmp.path().join("rejected.zip");
    assert!(!run(&[
        "package",
        "--guide",
        GUIDE,
        "--build",
        text(&build),
        "--effects",
        text(&effects),
        "--out",
        text(&rejected)
    ])
    .status
    .success());
    assert!(!rejected.exists());
}

#[test]
fn package_targets_the_selected_camera() {
    let tmp = tempfile::tempdir().unwrap();
    let (build, effects) = fixture(tmp.path());
    let zip = tmp.path().join("gr3x.zip");
    let packaged = success(&[
        "package",
        "--guide",
        GUIDE,
        "--build",
        text(&build),
        "--effects",
        text(&effects),
        "--camera",
        "gr3x",
        "--out",
        text(&zip),
    ]);
    assert_eq!(packaged["camera"], "gr3x");
    assert_eq!(packaged["language"], "en");
    let verified = success(&["verify", text(&zip)]);
    assert_eq!(verified["camera"], "gr3x");
    assert_eq!(
        verified["targets"],
        serde_json::json!(["gr3-2.10", "gr3-2.21"])
    );
    // The language names the guide.
    let chinese = tmp.path().join("zh-Hans.zip");
    let packaged = success(&[
        "package",
        "--guide",
        GUIDE,
        "--build",
        text(&build),
        "--language",
        "zh-Hans",
        "--out",
        text(&chinese),
    ]);
    assert_eq!(packaged["language"], "zh-Hans");
    assert_eq!(success(&["verify", text(&chinese)])["language"], "zh-Hans");
    assert!(!run(&[
        "package",
        "--guide",
        GUIDE,
        "--build",
        text(&build),
        "--language",
        "fr",
        "--out",
        text(&tmp.path().join("fr.zip"))
    ])
    .status
    .success());
    let rejected = tmp.path().join("gr4.zip");
    let output = run(&[
        "package",
        "--guide",
        GUIDE,
        "--build",
        text(&build),
        "--camera",
        "gr4",
        "--out",
        text(&rejected),
    ]);
    assert!(!output.status.success());
    assert!(!rejected.exists());
}

/// `grkit effects native` writes the native looks of each camera into one directory, and a
/// package holds only those of its camera.
#[test]
fn package_leaves_out_the_native_looks_of_other_cameras() {
    let tmp = tempfile::tempdir().unwrap();
    let source = tmp.path().join("source");
    for id in [
        "gr2-positive-film",
        "gr2-positive-film-gr4",
        "gr4-cinema-yellow",
        "gr4-mono-solid",
    ] {
        write_definition(&source, id);
    }
    let effects = tmp.path().join("effects");
    assert!(compile(&source, &effects).status.success());
    let package = |camera: &str, targets: &[&str]| {
        let zip = tmp.path().join(format!("{camera}.zip"));
        let mut args = vec!["package", "--guide", GUIDE, "--camera", camera];
        let builds: Vec<PathBuf> = targets.iter().map(|t| tmp.path().join(t)).collect();
        for (target, build) in targets.iter().zip(&builds) {
            write_build(build, target);
        }
        for build in &builds {
            args.extend(["--build", text(build)]);
        }
        args.extend(["--effects", text(&effects), "--out", text(&zip)]);
        success(&args);
        let mut ids = grkit_core::packaging::verify_package(&fs::read(&zip).unwrap())
            .unwrap()
            .effect_ids;
        ids.sort();
        ids
    };
    assert_eq!(
        package("gr3", &["gr3-2.10", "gr3-2.21"]),
        ["gr2-positive-film", "gr4-cinema-yellow", "gr4-mono-solid"]
    );
    let gr4 = grkit_core::camera::GR4.targets();
    assert_eq!(
        package("gr4", &gr4),
        ["gr2-positive-film-gr4", "gr4-mono-solid"]
    );
}

#[test]
fn package_installs_the_given_modules() {
    let tmp = tempfile::tempdir().unwrap();
    let (build, effects) = fixture(tmp.path());
    let modules = tmp.path().join("modules");
    fs::create_dir(&modules).unwrap();
    let module = |id: &str| {
        let path = modules.join(format!("{id}.GRM"));
        fs::write(&path, testing::module(id)).unwrap();
        text(&path).to_owned()
    };
    let (imgctl, date) = (module("FILMLOOK"), module("DATE"));
    let zip = tmp.path().join("selected.zip");
    let packaged = success(&[
        "package",
        "--guide",
        GUIDE,
        "--build",
        text(&build),
        "--effects",
        text(&effects),
        "--module",
        &imgctl,
        "--module",
        &date,
        "--out",
        text(&zip),
    ]);
    assert_eq!(packaged["entries"], 17 + source_count());
    assert_eq!(packaged["modules"], json!(["DATE", "FILMLOOK"]));
    let verified = success(&["verify", text(&zip)]);
    assert_eq!(verified["modules"], json!(["DATE", "FILMLOOK"]));

    // Without effects, Date Imprint alone shows a menu.
    let stamp_only = tmp.path().join("stamp.zip");
    let packaged = success(&[
        "package",
        "--guide",
        GUIDE,
        "--build",
        text(&build),
        "--module",
        &date,
        "--out",
        text(&stamp_only),
    ]);
    assert_eq!(packaged["entries"], 16);
    assert_eq!(success(&["verify", text(&stamp_only)])["effects"], 0);
    // Image Control alone without effects, effects without Image Control, a
    // module twice, and a missing module file show nothing or fail.
    let missing = text(&modules.join("NONE.GRM")).to_owned();
    let effects = text(&effects).to_owned();
    for case in [
        vec!["--module", imgctl.as_str()],
        vec!["--module", date.as_str(), "--effects", effects.as_str()],
        vec!["--module", date.as_str(), "--module", date.as_str()],
        vec!["--module", missing.as_str()],
    ] {
        let rejected = tmp.path().join("rejected.zip");
        let mut args = vec![
            "package",
            "--guide",
            GUIDE,
            "--build",
            text(&build),
            "--out",
            text(&rejected),
        ];
        args.extend(&case);
        let output = run(&args);
        assert!(!output.status.success(), "{case:?}");
        assert!(!rejected.exists(), "{case:?}");
    }
}

#[test]
fn invalid_archive_and_firmware_fail_without_panicking() {
    let tmp = tempfile::tempdir().unwrap();
    let bad = tmp.path().join("invalid");
    fs::write(&bad, b"invalid input").unwrap();
    let verify = run(&["verify", text(&bad)]);
    assert_eq!(verify.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&verify.stderr).starts_with("grkit:"));
    let output = tmp.path().join("output");
    let build = run(&[
        "build",
        "--target",
        "gr3-2.10",
        "--firmware",
        text(&bad),
        "--out",
        text(&output),
        "--clang",
        "absent-compiler",
    ]);
    assert_eq!(build.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&build.stderr).contains("SHA-256"));
    assert!(!output.exists());
}

#[cfg(unix)]
#[test]
fn symlink_inputs_are_rejected() {
    use std::os::unix::fs::symlink;
    let tmp = tempfile::tempdir().unwrap();
    let linked_source = tmp.path().join("source");
    symlink(source(), &linked_source).unwrap();
    let output = tmp.path().join("output");
    assert!(!run(&[
        "effects",
        "build",
        "--source",
        text(&linked_source),
        "--out",
        text(&output)
    ])
    .status
    .success());
    assert!(!output.exists());
}

#[test]
fn malformed_definition_is_rejected_before_output() {
    let tmp = tempfile::tempdir().unwrap();
    let input = tmp.path().join("input/test");
    fs::create_dir_all(&input).unwrap();
    fs::write(input.join("effect.json"), b"{\"schema\":1,\"schema\":2}").unwrap();
    let output = tmp.path().join("output");
    let result = run(&[
        "effects",
        "build",
        "--source",
        text(&tmp.path().join("input")),
        "--out",
        text(&output),
    ]);
    assert_eq!(result.status.code(), Some(1));
    assert!(!output.exists());
}

#[cfg(unix)]
#[test]
fn literal_backslash_cannot_alias_manifest_path() {
    let tmp = tempfile::tempdir().unwrap();
    let (build, effects) = fixture(tmp.path());
    fs::write(build.join("sd/SCRIPT\\STARTUP.TTL"), b"unlisted").unwrap();
    let output = tmp.path().join("package.zip");
    assert!(!run(&[
        "package",
        "--guide",
        GUIDE,
        "--build",
        text(&build),
        "--effects",
        text(&effects),
        "--out",
        text(&output)
    ])
    .status
    .success());
    assert!(!output.exists());
}

fn warm_cube(path: &Path) {
    let mut text = String::from("TITLE \"Warm\"\nLUT_3D_SIZE 5\n");
    for b in 0..5 {
        for g in 0..5 {
            for r in 0..5 {
                let [r, g, b] = [r, g, b].map(|v| v as f64 / 4.0);
                let row = [r * 0.94 + 0.05, g * 0.92 + 0.04, b * 0.86 + 0.03];
                text.push_str(&format!("{:.6} {:.6} {:.6}\n", row[0], row[1], row[2]));
            }
        }
    }
    fs::write(path, text).unwrap();
}

/// Imports `cube` into `effects`, and into the import library next to `effects`.
fn import(cube: &Path, firmware: &Path, id: &str, label: &str, effects: &Path) -> Output {
    let library = effects.with_file_name("IMPORTS.BIN");
    run(&[
        "effects",
        "import",
        "--cube",
        text(cube),
        "--firmware",
        text(firmware),
        "--input",
        "srgb",
        "--exposure",
        "-0.5",
        "--id",
        id,
        "--name",
        "Warm",
        "--label",
        label,
        "--shape",
        "film",
        "--out",
        text(effects),
        "--library",
        text(&library),
    ])
}

#[test]
fn cube_import_rejects_invalid_firmware_and_ids_before_output() {
    let tmp = tempfile::tempdir().unwrap();
    let cube = tmp.path().join("warm.cube");
    warm_cube(&cube);
    let firmware = tmp.path().join("firmware.bin");
    fs::write(&firmware, b"not firmware").unwrap();
    let effects = tmp.path().join("effects");
    let failed = import(&cube, &firmware, "warm-v1", "FV", &effects);
    assert_eq!(failed.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&failed.stderr).contains("SHA-256"));
    let failed = import(&cube, &firmware, "../warm", "FV", &effects);
    assert!(String::from_utf8_lossy(&failed.stderr).contains("Invalid effect ID"));
    assert!(!effects.exists());
    assert!(!tmp.path().join("IMPORTS.BIN").exists());
}

#[test]
fn standard_base_gamma_is_read_and_checked() {
    use grkit_build::{firmware, target};
    let offset = (target::GR3_IMAGE_CONTROL.base_gamma - target::RTOS_BASE) as usize;
    let image = |table: &[u16; 256]| firmware::FirmwareImage {
        target: &target::GR3_210,
        body: [
            vec![0; offset],
            table.iter().flat_map(|v| v.to_le_bytes()).collect(),
        ]
        .concat(),
        sha256: "synthetic".into(),
        decoded_sha256: "synthetic".into(),
    };
    let mut table: [u16; 256] = std::array::from_fn(|i| match i {
        0 => 0,
        1..=8 => 944 * i as u16,
        _ => 7552 + ((i - 8) * 8832 / 247) as u16,
    });
    assert_eq!(
        firmware::standard_base_gamma(&image(&table)).unwrap(),
        table
    );
    for (index, value) in [(8, 7551), (0, 1), (255, 15999), (100, 0)] {
        let saved = table[index];
        table[index] = value;
        assert!(
            firmware::standard_base_gamma(&image(&table)).is_err(),
            "{index}"
        );
        table[index] = saved;
    }
}

/// End to end with the official firmware, which the repository cannot contain.
#[test]
fn imports_a_cube_into_a_buildable_effect_without_overwriting() {
    let Ok(firmware) = std::env::var("GRKIT_TEST_FIRMWARE") else {
        eprintln!(
            "SKIPPED cube import end to end: set GRKIT_TEST_FIRMWARE to GR III 2.10 firmware"
        );
        return;
    };
    let firmware = PathBuf::from(firmware);
    let tmp = tempfile::tempdir().unwrap();
    let cube = tmp.path().join("warm.cube");
    warm_cube(&cube);
    let effects = tmp.path().join("effects");
    let output = import(&cube, &firmware, "warm-v1", "FV", &effects);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let summary: Value = serde_json::from_slice(&output.stdout).unwrap();
    eprintln!("{summary}");
    assert_eq!(summary["effect_id"], "warm-v1");
    assert!(summary["fit"]["mean_de"].as_f64().unwrap() < 2.0);
    assert!(summary["fit"]["csp_max"].as_i64().unwrap() <= 240);
    let path = effects.join("warm-v1/effect.json");
    let written = fs::read(&path).unwrap();
    let definition = effects::parse_json(&written).unwrap();
    assert_eq!(definition["attribution"]["source"], "warm.cube");
    assert_eq!(definition["attribution"]["exposure"], -0.5);
    assert_eq!(
        definition.get("post_matrix").is_some(),
        summary["post_matrix"] == true
    );

    let library = fs::read(tmp.path().join("IMPORTS.BIN")).unwrap();
    let failed = import(&cube, &firmware, "warm-v1", "FV", &effects);
    assert_eq!(failed.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&failed.stderr).contains("already exists"));
    assert_eq!(fs::read(&path).unwrap(), written);
    assert_eq!(fs::read(tmp.path().join("IMPORTS.BIN")).unwrap(), library);
    assert!(!import(&cube, &firmware, "bad-v1", "ab", &effects)
        .status
        .success());
    assert!(!effects.join("bad-v1").exists());

    let compiled = tmp.path().join("compiled");
    let built = success(&[
        "effects",
        "build",
        "--source",
        text(&effects),
        "--out",
        text(&compiled),
    ]);
    assert_eq!(built["effects"], 1);
    let name = effects::filename("warm-v1").unwrap();
    let blob = fs::read(compiled.join(name)).unwrap();
    let (effect, _) = effects::decode(&blob).unwrap();
    assert_eq!(effect.to_json()["matrix"], definition["matrix"]);
    // The import library holds the same effect, with its label tile.
    let library = grkit_core::imports::decode(&library).unwrap();
    assert_eq!(library.len(), 1);
    assert_eq!(library[0].effect, blob);
    assert_eq!(
        library[0].cover().unwrap().to_json(),
        json!({"label": "FV", "shape": "film"})
    );
}

#[test]
fn site_export_publishes_only_the_verified_runtime() {
    let tmp = tempfile::tempdir().unwrap();
    let (build, effects) = fixture(tmp.path());
    fs::create_dir(build.join("objects")).unwrap();
    fs::write(build.join("objects/module_payload.h"), b"firmware bytes").unwrap();
    let site = tmp.path().join("site");
    let result = success(&["site", "--build", text(&build), "--out", text(&site)]);
    assert_eq!(result["target"], "gr3-2.10");
    assert_eq!(result["files"], 8);

    let exported = site.join("runtime/gr3-2.10");
    assert_eq!(
        fs::read(exported.join("build.json")).unwrap(),
        fs::read(build.join("build.json")).unwrap()
    );
    assert!(!exported.join("objects").exists());
    let mut entries: Vec<_> = fs::read_dir(&exported)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .collect();
    entries.sort();
    assert_eq!(entries, ["build.json", "sd"]);

    // The exported tree is itself a valid build input.
    let package = tmp.path().join("package.zip");
    success(&[
        "package",
        "--guide",
        GUIDE,
        "--build",
        text(&exported),
        "--effects",
        text(&effects),
        "--out",
        text(&package),
    ]);
    // A second runtime for the same target is refused.
    assert!(
        !run(&["site", "--build", text(&build), "--out", text(&site)])
            .status
            .success()
    );
    assert_eq!(fs::read_dir(site.join("runtime")).unwrap().count(), 1);
}

#[test]
fn site_export_rejects_changed_runtime_files() {
    let tmp = tempfile::tempdir().unwrap();
    let (build, _) = fixture(tmp.path());
    fs::write(build.join("sd/SCRIPT/STARTUP.TTL"), b"changed").unwrap();
    let site = tmp.path().join("site");
    let result = run(&["site", "--build", text(&build), "--out", text(&site)]);
    assert!(!result.status.success());
    assert!(String::from_utf8_lossy(&result.stderr).contains("Runtime hash or size mismatch"));
    assert!(!site.exists());
}

#[test]
fn effect_publish_rejects_unknown_firmware_before_writing() {
    let tmp = tempfile::tempdir().unwrap();
    let firmware = tmp.path().join("fwdc239b.bin");
    fs::write(&firmware, b"not firmware").unwrap();
    let out = tmp.path().join("site/effects/gr3-2.10");
    let output = run(&[
        "effects",
        "publish",
        "--source",
        text(&source()),
        "--firmware",
        text(&firmware),
        "--out",
        text(&out),
    ]);
    assert_eq!(output.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&output.stderr).contains("does not match GR III 2.10"));
    assert!(!out.exists());
}

/// End to end with the official firmware, which the repository cannot contain.
#[test]
fn effect_publish_writes_the_site_catalog() {
    let Ok(firmware) = std::env::var("GRKIT_TEST_FIRMWARE") else {
        eprintln!("SKIPPED effect publish: set GRKIT_TEST_FIRMWARE to GR III 2.10 firmware");
        return;
    };
    let tmp = tempfile::tempdir().unwrap();
    let out = tmp.path().join("site/effects/gr3-2.10");
    let effects_source = source();
    let args = [
        "effects",
        "publish",
        "--source",
        text(&effects_source),
        "--firmware",
        &firmware,
        "--out",
        text(&out),
    ];
    let result = success(&args);
    assert_eq!(result["target"], "gr3-2.10");
    assert_eq!(result["effects"], source_count());
    let catalog = effects::parse_json(&fs::read(out.join("catalog.json")).unwrap()).unwrap();
    // The table that `effects import` reads from the same firmware.
    let base: Vec<u16> = catalog["base_gamma"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| u16::try_from(v.as_u64().unwrap()).unwrap())
        .collect();
    assert_eq!(grkit_core::site::base_gamma(&base).unwrap()[8], 7552);
    let compiled = tmp.path().join("compiled");
    compile(&source(), &compiled);
    for entry in catalog["effects"].as_array().unwrap() {
        let file = entry["file"].as_str().unwrap();
        assert_eq!(
            fs::read(out.join(file)).unwrap(),
            fs::read(compiled.join(file)).unwrap()
        );
        let preview = fs::read(out.join(entry["preview"].as_str().unwrap())).unwrap();
        assert_eq!(preview.len(), 33 * 33 * 33 * 3);
    }
    assert!(!run(&args).status.success(), "an existing output is kept");
}

#[test]
fn guides_writes_one_typst_source_for_each_camera_and_language() {
    let tmp = tempfile::tempdir().unwrap();
    let out = tmp.path().join("guides");
    assert_eq!(success(&["guides", "--out", text(&out)])["guides"], 18);
    let source = fs::read_to_string(out.join("gr3x/zh-Hans/guide.typ")).unwrap();
    assert!(
        source.contains("仅适用于 RICOH GR IIIx 和 GR IIIx HDF 固件 1.60、1.70、1.71 或 1.72。")
    );
    assert!(source.contains("#link(<recovery>)") && source.contains("= 恢复 <recovery>"));
    assert!(out.join("gr3x/zh-Hans/images/grkit-root.jpg").is_file());
    assert!(out.join("gr3x/zh-Hans/images/modeset.png").is_file());
    // The GR IV guides show the Mode Set screen but no GR III menu screenshot.
    assert!(out.join("gr4/en/images/modeset.png").is_file());
    assert!(!out.join("gr4/en/images/grkit-root.jpg").exists());
    // The output must be new.
    assert!(!run(&["guides", "--out", text(&out)]).status.success());
}

#[test]
fn cameras_lists_the_runtime_build_of_each_release() {
    let cameras = success(&["cameras"])["cameras"].clone();
    let gr3x = cameras
        .as_array()
        .unwrap()
        .iter()
        .find(|camera| camera["id"] == "gr3x")
        .unwrap();
    assert_eq!(gr3x["modeset"], "00078490.609");
    assert_eq!(
        gr3x["releases"],
        serde_json::json!([
            {"firmware": "1.60", "target": "gr3-2.10"},
            {"firmware": "1.70", "target": "gr3-2.10"},
            {"firmware": "1.71", "target": "gr3-2.21"},
            {"firmware": "1.72", "target": "gr3-2.21"},
        ])
    );
}

#[test]
fn writes_an_identity_hald_without_overwriting() {
    let tmp = tempfile::tempdir().unwrap();
    let out = tmp.path().join("identity.png");
    let summary = success(&["effects", "hald", "--level", "4", "--out", text(&out)]);
    assert_eq!(
        (summary["level"].as_u64(), summary["side"].as_u64()),
        (Some(4), Some(64))
    );
    let cube = grkit_core::cube::Cube::read(&fs::read(&out).unwrap()).unwrap();
    assert_eq!(cube.size, 16);
    let again = run(&["effects", "hald", "--level", "4", "--out", text(&out)]);
    assert!(!again.status.success());
    assert!(!run(&[
        "effects",
        "hald",
        "--level",
        "17",
        "--out",
        text(&tmp.path().join("b.png"))
    ])
    .status
    .success());
}

#[test]
fn release_plan_builds_each_target_and_packages_each_camera() {
    let plan = success(&["release-plan"]);
    let targets: Vec<_> = plan["runtimes"]
        .as_array()
        .unwrap()
        .iter()
        .map(|runtime| runtime["target"].as_str().unwrap())
        .collect();
    assert_eq!(
        targets,
        [
            "gr3-2.10",
            "gr3-2.21",
            "gr4-1.11",
            "gr4-1.20",
            "gr4-1.20-0528",
            "gr4-1.21"
        ]
    );
    assert_eq!(plan["runtimes"][1]["zip"], "gr3_v221.zip");
    assert_eq!(plan["runtimes"][1]["wireless"], true);
    assert_eq!(plan["runtimes"][5]["wireless"], true);
    assert_eq!(plan["runtimes"][3]["zip"], "gr4_v120.zip");
    assert_eq!(plan["runtimes"][3]["file"], "fwdc248b.bin");
    assert_eq!(plan["runtimes"][3]["official"], true);
    // A build that Ricoh does not publish comes only from the private backup.
    assert_eq!(plan["runtimes"][4]["zip"], "gr4_v120_0528.zip");
    assert_eq!(plan["runtimes"][4]["file"], "RTOS.BIN");
    assert_eq!(plan["runtimes"][4]["official"], false);
    assert_eq!(plan["runtimes"][5]["zip"], "gr4_v121.zip");
    assert_eq!(plan["runtimes"][5]["official"], true);
    // Each camera has one package, with each of its builds. The names are
    // those of the release assets.
    assert_eq!(
        plan["packages"],
        serde_json::json!([
            {"camera": "gr3", "targets": ["gr3-2.10", "gr3-2.21"], "name": "gr3"},
            {"camera": "gr3x", "targets": ["gr3-2.10", "gr3-2.21"], "name": "gr3x"},
            {"camera": "gr4", "targets": ["gr4-1.11", "gr4-1.20", "gr4-1.20-0528", "gr4-1.21"], "name": "gr4"},
        ])
    );
}

#[test]
fn native_looks_need_a_supported_gr4_file() {
    let tmp = tempfile::tempdir().unwrap();
    let file = tmp.path().join("fwdc248b.bin");
    std::fs::write(&file, [0u8; 256]).unwrap();
    let output = run(&[
        "effects",
        "native",
        "--firmware",
        file.to_str().unwrap(),
        "--out",
        tmp.path().join("out").to_str().unwrap(),
    ]);
    assert!(!output.status.success());
    let error = String::from_utf8_lossy(&output.stderr);
    assert!(error.contains("1.11, 1.20"), "{error}");
    assert!(!tmp.path().join("out").exists());
}

#[test]
fn firmware_patch_takes_only_an_official_update_file() {
    let directory = tempfile::tempdir().unwrap();
    let input = directory.path().join("fwdc239b.bin");
    fs::write(&input, vec![0u8; 4096]).unwrap();
    let out = directory.path().join("out.bin");
    let output = run(&[
        "firmware",
        "patch",
        "--firmware",
        text(&input),
        "--out",
        text(&out),
    ]);
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("Not an official update file"));
    assert!(!out.exists());
}

#[test]
fn sign_records_the_official_looks_with_their_covers() {
    use grkit_core::{camera, release};
    let tmp = tempfile::tempdir().unwrap();
    let (_, compiled) = fixture(tmp.path());
    let mut args = vec!["sign".to_owned(), "--camera".into(), "gr3".into()];
    for runtime in testing::release_runtimes(&camera::GR3, "1.7.0") {
        let build = tmp.path().join(runtime.target());
        for (name, bytes) in runtime.files() {
            let path = build.join("sd").join(name);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, bytes).unwrap();
        }
        let manifest = testing::manifest(runtime.target(), runtime.files());
        fs::write(build.join("build.json"), manifest).unwrap();
        args.extend(["--build".into(), text(&build).into()]);
    }
    for module in official_modules() {
        args.extend(["--module".into(), module]);
    }
    let out = tmp.path().join("release");
    args.extend(
        [
            "--effects",
            text(&compiled),
            "--source",
            text(&source()),
            "--out",
            text(&out),
        ]
        .map(str::to_owned),
    );
    let output = Command::new(env!("CARGO_BIN_EXE_grkit"))
        .args(&args)
        .env("GRKIT_SIGNING_KEY", testing::RELEASE_SEED)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let signed: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(
        (signed["looks"].as_u64(), signed["covers"].as_u64()),
        (Some(source_count() as u64), Some(source_count() as u64))
    );
    let statement =
        release::Statement::parse(&fs::read(out.join(release::STATEMENT_ENTRY)).unwrap()).unwrap();
    let id = "portra-400-endura-v1";
    let definition =
        effects::parse_json(&fs::read(source().join(id).join("effect.json")).unwrap()).unwrap();
    assert_eq!(statement.official_covers[id], definition["icon"]);
    let blob = fs::read(compiled.join(effects::filename(id).unwrap())).unwrap();
    assert_eq!(
        statement.official_look_bodies[id],
        effects::body_hash(&blob).unwrap()
    );
    assert_eq!(statement.official_look_bodies.len(), source_count());

    // The site of the release lists the package runtime that `sign` wrote.
    let site = tmp.path().join("site");
    fs::create_dir_all(site.join("release")).unwrap();
    fs::rename(&out, site.join("release/gr3")).unwrap();
    fs::create_dir_all(site.join("runtime")).unwrap();
    for target in camera::GR3.targets() {
        fs::rename(tmp.path().join(target), site.join("runtime").join(target)).unwrap();
        let effects = site.join("effects").join(target);
        fs::create_dir_all(&effects).unwrap();
        fs::write(effects.join("standard.lut"), [0; 12]).unwrap();
        let catalog = json!({"schema": grkit_core::site::CATALOG_SCHEMA,
            "preview": {"baseline": "standard.lut"}, "effects": []});
        fs::write(effects.join("catalog.json"), catalog.to_string()).unwrap();
    }
    fs::create_dir_all(site.join("guides/gr3")).unwrap();
    fs::write(site.join("guides/gr3/en.pdf"), b"%PDF-1.7\n").unwrap();
    fs::create_dir_all(site.join("modules")).unwrap();
    for module in official_modules() {
        let module = Path::new(&module);
        fs::copy(
            module,
            site.join("modules").join(module.file_name().unwrap()),
        )
        .unwrap();
    }
    let index_path = site.join("release/index.json");
    let output = run(&[
        "release-index",
        "--site",
        text(&site),
        "--out",
        text(&index_path),
    ]);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let index = grkit_core::release_index::Index::parse(&fs::read(&index_path).unwrap()).unwrap();
    assert!(statement.runtime.iter().all(|(path, hash)| {
        index.files[&grkit_core::release_index::package_path("gr3", path)].sha256 == *hash
    }));
}

#[test]
fn mono_lut_command_writes_a_camera_grf_without_overwriting() {
    let scratch = tempfile::tempdir().unwrap();
    let lut = scratch.path().join("FP4P125.CUB");
    let out = scratch.path().join("EFFECTS");
    fs::write(
        &lut,
        b"TITLE \"Camera Test\"\nLUT_1D_SIZE 2\n0 0 0\n1 1 1\n",
    )
    .unwrap();
    let args = [
        "effects",
        "mono-lut",
        "--lut",
        text(&lut),
        "--id",
        "fp4-plus",
        "--out",
        text(&out),
    ];
    let result = success(&args);
    assert_eq!(result["effect_id"], "fp4-plus");
    let grf = out.join(effects::filename("fp4-plus").unwrap());
    let original = fs::read(&grf).unwrap();
    let (effect, _) = effects::decode(&original).unwrap();
    assert_eq!(effect.name, "Camera Test");
    assert!(effect.monochrome());

    fs::write(&lut, b"LUT_1D_SIZE 2\n1 1 1\n0 0 0\n").unwrap();
    assert!(!run(&args).status.success());
    assert_eq!(fs::read(grf).unwrap(), original);
}
