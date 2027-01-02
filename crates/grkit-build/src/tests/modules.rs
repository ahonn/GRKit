use super::*;

/// The probe module of `tests/modules` builds into a module that imports only
/// services of the core and the installer, and registers one layer.
#[test]
#[ignore = "Requires ARM-capable Clang and LLD; run with --ignored"]
fn synthetic_probe_module_builds() -> Result<()> {
    let tools = tools()?;
    let directory = tempfile::tempdir()?;
    let bytes = build_module(
        "PROBE",
        1,
        &[Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/modules/probe/probe.c")],
        &directory.path().join("objects"),
        tools.clang.to_str().unwrap(),
        tools.lld.to_str().unwrap(),
    )?;
    let module = grkit_core::grm::Module::decode(&bytes)?;
    assert_eq!(module.id, "PROBE");
    let mut names: Vec<_> = module
        .imports
        .iter()
        .map(|import| import.name.as_str())
        .collect();
    names.sort_unstable();
    assert_eq!(
        names,
        ["grkit_self", "overlay_label", "setting_get", "setting_set"]
    );
    // The descriptor: its size, the ABI, then one registration of a layer.
    let word =
        |offset: u32| u32::from_le_bytes(module.code[offset as usize..][..4].try_into().unwrap());
    assert_eq!(
        word(module.descriptor),
        grkit_core::grm::DESCRIPTOR_LANGUAGES_SIZE
    );
    assert_eq!(
        word(module.descriptor + grkit_core::grm::DESCRIPTOR_LANGUAGES_SIZE - 4),
        grkit_core::language::Language::ALL.len() as u32
    );
    assert_eq!(
        word(module.descriptor + 4),
        grkit_core::grm::ABI_MAJOR << 16 | grkit_core::grm::ABI_MINOR
    );
    assert_eq!(word(module.descriptor + 12), 1);
    assert_eq!(word(word(module.descriptor + 8)), 1);
    Ok(())
}

/// The module folders of the repository (`modules/<id>`).
fn module_folders() -> Vec<std::path::PathBuf> {
    let mut folders: Vec<_> =
        fs::read_dir(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../modules"))
            .unwrap()
            .map(|entry| entry.unwrap().path())
            .filter(|path| path.join("module.toml").is_file())
            .collect();
    folders.sort();
    folders
}

/// A module is one file for every camera, so its code names no firmware
/// address: it reaches the firmware only through the services and capabilities
/// of the core (`runtime/sdk/grkit.h`). Host tests (`test.c`) are exempt.
#[test]
fn a_release_describes_each_official_module_and_a_new_one_in_words() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../modules");
    for official in grkit_core::modules::OFFICIAL {
        let mut info = Default::default();
        crate::module::release_info(&root.join(official.folder), &mut info).unwrap();
        let languages = grkit_core::language::Language::ALL.len();
        assert_eq!(info.titles.len(), languages, "{}", official.id);
        assert!(!info.icon.is_empty(), "{} has no tile", official.id);
        if ["WIRELESS", "DUST"].contains(&official.id) {
            assert_eq!(info.descriptions.len(), languages);
        }
    }
}

/// A camera can have each of its official modules at once.
#[test]
fn the_official_modules_of_a_camera_load_together() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../modules");
    for camera in grkit_core::camera::CAMERAS {
        let modules: Vec<_> = grkit_core::modules::OFFICIAL
            .iter()
            .filter(|module| grkit_core::modules::installs_on(module.id, camera))
            .collect();
        assert!(
            modules.len() <= grkit_core::abi::MODULES_MAX,
            "{}",
            camera.id
        );
        let settings: usize = modules
            .iter()
            .map(|module| {
                std::fs::read_to_string(root.join(module.folder).join("module.toml"))
                    .unwrap()
                    .lines()
                    .filter(|line| line.trim() == "[[settings]]")
                    .count()
            })
            .sum();
        assert!(settings > 0);
        assert!(
            settings <= grkit_core::abi::MODULE_OWN_SETTINGS,
            "{}: {settings}",
            camera.id
        );
    }
}

#[test]
fn official_modules_name_no_firmware_address() {
    for folder in module_folders() {
        for entry in fs::read_dir(&folder).unwrap() {
            let path = entry.unwrap().path();
            let source = path
                .extension()
                .is_some_and(|extension| ["c", "h", "S"].contains(&extension.to_str().unwrap()));
            if !source || path.file_name().unwrap() == "test.c" {
                continue;
            }
            let text = fs::read_to_string(&path).unwrap();
            assert!(
                !text.contains("FIRMWARE("),
                "{} uses FIRMWARE()",
                path.display()
            );
            // The RTOS code and data of the official firmware lie in 0x53000000..0x55000000.
            let address = text.match_indices("0x").find(|&(at, _)| {
                let digits: String = text[at + 2..]
                    .chars()
                    .take_while(char::is_ascii_hexdigit)
                    .collect();
                digits.len() == 8 && (digits.starts_with("53") || digits.starts_with("54"))
            });
            assert!(
                address.is_none(),
                "{} names a firmware address at byte {}",
                path.display(),
                address.unwrap().0
            );
        }
    }
}

/// The official modules of each camera load together on it: what they need
/// of the core, summed over all of them, fits what the core holds. INSTALL
/// skips a module that does not fit with error 54.
#[test]
fn official_modules_fit_together() -> Result<()> {
    use grkit_core::runtime::{
        INDICATORS_MAX, MODULES_MAX, MODULE_FILTERS_MAX, MODULE_LAYERS_MAX, MODULE_PAGES_MAX,
        MODULE_TILES_MAX, STATUS_ICONS_MAX,
    };
    let manifests = module_folders()
        .iter()
        .map(|folder| Ok(module::generate(folder)?.0))
        .collect::<Result<Vec<_>>>()?;
    for camera in grkit_core::camera::CAMERAS {
        let (mut modules, mut pages, mut layers, mut filters) = (0, 0, 0, 0);
        let (mut indicators, mut status_icons, mut tiles) = (0, 0, 0);
        for m in manifests
            .iter()
            .filter(|m| grkit_core::modules::installs_on(&m.id, camera))
        {
            modules += 1;
            // A group page takes a page for itself and one for each child.
            pages += m.page.as_ref().map_or(0, |page| 1 + page.children.len());
            layers += m.layers.len();
            filters += m.filters.len();
            indicators += m.indicators.len();
            status_icons += m
                .indicators
                .iter()
                .filter(|i| matches!(i.placement, module::IndicatorPlacement::StatusRow))
                .count();
            tiles += m.tiles.len();
        }
        for (what, need, room) in [
            ("modules", modules, MODULES_MAX),
            ("pages", pages, MODULE_PAGES_MAX),
            ("layers", layers, MODULE_LAYERS_MAX),
            ("plane filters", filters, MODULE_FILTERS_MAX),
            ("indicators", indicators, INDICATORS_MAX),
            ("status-row icons", status_icons, STATUS_ICONS_MAX),
            ("tiles", tiles, MODULE_TILES_MAX),
        ] {
            assert!(
                need <= room,
                "The official modules of {} need {need} {what}, the core holds {room}",
                camera.name
            );
        }
    }
    Ok(())
}

/// The update service of GRKit 1.8 on the camera checks the package of a later
/// GRKit: it refuses more than 8 status-row icons, and counts those of the
/// first indicator point only.
#[test]
fn grkit_1_8_accepts_the_icons_of_the_official_modules() -> Result<()> {
    let mut modules = Vec::new();
    for folder in module_folders() {
        let (manifest, code, _) = module::generate(&folder)?;
        let slots = code
            .matches(".placement = GRKIT_INDICATOR_NATIVE_SLOT")
            .count();
        let counted = code
            .matches(".point = GRKIT_POINT_VIEWFINDER_INDICATOR")
            .count();
        modules.push((manifest.id, counted - slots));
    }
    for camera in grkit_core::camera::CAMERAS {
        let icons: usize = modules
            .iter()
            .filter(|(id, _)| grkit_core::modules::installs_on(id, camera))
            .map(|(_, icons)| icons)
            .sum();
        assert!(icons <= 8, "{} has {icons} icons", camera.name);
    }
    Ok(())
}

/// Each module folder passes its host test (`grkit module test`). The test
/// needs a host C compiler: `cc`, or GRKIT_HOST_CC.
#[test]
fn module_folders_pass_their_host_tests() -> Result<()> {
    let cc = std::env::var("GRKIT_HOST_CC").unwrap_or_else(|_| "cc".into());
    if std::process::Command::new(&cc)
        .arg("--version")
        .output()
        .is_err()
    {
        assert!(
            std::env::var_os("GRKIT_REQUIRE_NATIVE_TESTS").is_none(),
            "No host C compiler {cc}"
        );
        return Ok(());
    }
    for folder in module_folders() {
        let directory = tempfile::tempdir()?;
        // A module with C sources has a test.
        let tested = test_module_manifest(&folder, &directory.path().join("build"), &cc)
            .with_context(|| format!("Test {}", folder.display()))?;
        assert_eq!(
            tested,
            !module::generate(&folder)?.0.sources.is_empty(),
            "{}",
            folder.display()
        );
    }
    Ok(())
}

/// Write the module template (`grkit module new`) into a new folder.
fn template_folder(directory: &Path, id: &str) -> Result<std::path::PathBuf> {
    let folder = directory.join(id.to_ascii_lowercase());
    for (name, bytes) in grkit_core::grm::template(id)? {
        let path = folder.join(name);
        fs::create_dir_all(path.parent().unwrap())?;
        fs::write(path, bytes)?;
    }
    Ok(folder)
}

/// The module template passes its host test, as the module folders do.
#[test]
fn module_template_passes_its_host_test() -> Result<()> {
    assert!(grkit_core::grm::template("hello").is_err());
    assert!(grkit_core::grm::template("TOOLONGID").is_err());
    let cc = std::env::var("GRKIT_HOST_CC").unwrap_or_else(|_| "cc".into());
    if std::process::Command::new(&cc)
        .arg("--version")
        .output()
        .is_err()
    {
        assert!(
            std::env::var_os("GRKIT_REQUIRE_NATIVE_TESTS").is_none(),
            "No host C compiler {cc}"
        );
        return Ok(());
    }
    let directory = tempfile::tempdir()?;
    // An ID that starts with a digit and has a character that no tile shows.
    let folder = template_folder(directory.path(), "1_NEW")?;
    assert!(test_module_manifest(
        &folder,
        &directory.path().join("build"),
        &cc
    )?);
    // The camera's Korean font has no 똠, so the build rejects it.
    fs::write(
        folder.join("text/ko.toml"),
        "title = \"똠\"\nrows = [\"꺼짐\", \"켜짐\"]\n",
    )?;
    let error = test_module_manifest(&folder, &directory.path().join("build-ko"), &cc)
        .unwrap_err()
        .to_string();
    assert!(error.contains("cannot draw '똠'"), "{error}");
    Ok(())
}

/// The module template builds for the camera.
#[test]
#[ignore = "Requires ARM-capable Clang and LLD; run with --ignored"]
fn synthetic_module_template_builds() -> Result<()> {
    let tools = tools()?;
    let directory = tempfile::tempdir()?;
    let folder = template_folder(directory.path(), "HELLO")?;
    let built = build_module_manifest(
        &folder,
        &directory.path().join("objects"),
        tools.clang.to_str().unwrap(),
        tools.lld.to_str().unwrap(),
    )?;
    assert_eq!(built.id, "HELLO");
    assert_eq!(built.stack.chain, ["module_paint"]);
    let module = grkit_core::grm::Module::decode(&built.bytes)?;
    assert_eq!(module.id, "HELLO");
    // It needs nothing newer than the floor, so older cores load it. The
    // descriptor has the version of the header.
    assert_eq!((module.abi, built.abi), (2 << 16 | 12, 2 << 16 | 12));
    let at = module.descriptor as usize + grkit_core::grm::DESCRIPTOR_ABI_AT;
    assert_eq!(module.code[at..at + 4], module.abi.to_le_bytes());
    Ok(())
}

/// A module that breaks a code rule does not build, and the error names the
/// function or the source and what to do. A newer service raises the ABI.
#[test]
#[ignore = "Requires ARM-capable Clang and LLD; run with --ignored"]
fn synthetic_module_code_rules() -> Result<()> {
    let tools = tools()?;
    let build = |body: &str| -> Result<BuiltModule> {
        let directory = tempfile::tempdir()?;
        let folder = template_folder(directory.path(), "RULES")?;
        fs::write(
            folder.join("module.c"),
            format!("#include \"grkit.h\"\n#include \"grkit_module.h\"\n{body}"),
        )?;
        build_module_manifest(
            &folder,
            &directory.path().join("objects"),
            tools.clang.to_str().unwrap(),
            tools.lld.to_str().unwrap(),
        )
    };
    let paint = |code: &str| format!("void module_paint(const Surface *s, u32 v) {{ {code} }}\n");
    let nested = format!(
        "__attribute__((noinline)) static u32 inner(u32 v) {{ volatile u8 b[1000]; b[v] = 1; return b[v + 1]; }}\n{}",
        paint("volatile u8 b[1000]; b[v] = (u8)inner(v); SURFACE_PIXEL(s, b[v], 2) = 1;")
    );
    for (body, message) in [
        (
            paint("SURFACE_PIXEL(s, s->area / v, 2) = 1;"),
            "Use divide(n, d)",
        ),
        (nested, "module_paint > inner take"),
        (
            paint("(void)s; *(volatile u32 *)0x50000000 = v;"),
            "module_paint in",
        ),
    ] {
        let error = build(&body).err().context("The module builds")?;
        assert!(format!("{error:#}").contains(message), "{error:#}");
    }
    let built = build(&paint("(void)s; debug_log(\"value\", (s32)v);"))?;
    assert_eq!(built.abi, 2 << 16 | 17);
    Ok(())
}

/// Each module folder builds for the camera, and its file decodes.
#[test]
#[ignore = "Requires ARM-capable Clang and LLD; run with --ignored"]
fn synthetic_module_folders_build() -> Result<()> {
    let tools = tools()?;
    // The installer link and registration checks, built for the host
    // (`tests/runtime/grm_registrations_contract.c`).
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let checker = tempfile::tempdir()?;
    let contract = checker.path().join("grm_registrations_contract");
    let cc = std::env::var("GRKIT_HOST_CC").unwrap_or_else(|_| "cc".into());
    let output = std::process::Command::new(&cc)
        .arg("-I")
        .arg(root.join("runtime"))
        .arg(root.join("tests/runtime/grm_registrations_contract.c"))
        .arg("-o")
        .arg(&contract)
        .output()?;
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    for folder in module_folders() {
        let directory = tempfile::tempdir()?;
        let built = build_module_manifest(
            &folder,
            &directory.path().join("objects"),
            tools.clang.to_str().unwrap(),
            tools.lld.to_str().unwrap(),
        )?;
        let module = grkit_core::grm::Module::decode(&built.bytes)?;
        assert_eq!(module.id, built.id);
        assert!(module
            .imports
            .iter()
            .all(|i| grkit_core::grm::importable(&i.name)));
        // The installer accepts its pages, layers, filters, and indicators.
        let file = directory.path().join("MODULE.GRM");
        fs::write(&file, &built.bytes)?;
        let output = std::process::Command::new(&contract).arg(&file).output()?;
        assert_eq!(
            String::from_utf8_lossy(&output.stdout).trim(),
            "status 0",
            "{}",
            folder.display()
        );
    }
    Ok(())
}

/// The stack frame of each function of a module source, as `-fstack-usage`
/// gives it for the module build flags: (function, bytes).
fn stack_frames(module: &str, source: &str) -> Result<Vec<(String, usize)>> {
    let tools = tools()?;
    let directory = tempfile::tempdir()?;
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let folder = root.join("modules").join(module);
    fs::write(
        directory.path().join("grkit_module.h"),
        module::generate(&folder)?.2,
    )?;
    let object = directory.path().join("source.o");
    let output = std::process::Command::new(&tools.clang)
        .args(crate::toolchain::CAMERA_TARGET)
        .args([
            "-mthumb",
            "-Os",
            "-ffreestanding",
            "-fno-builtin",
            "-fno-common",
            "-fno-stack-protector",
            "-fno-unwind-tables",
            "-fno-asynchronous-unwind-tables",
            "-mlong-calls",
            "-mno-movt",
            "-fstack-usage",
        ])
        .arg("-I")
        .arg(root.join("runtime/sdk"))
        .arg("-I")
        .arg(directory.path())
        .arg("-c")
        .arg(folder.join(source))
        .arg("-o")
        .arg(&object)
        .output()?;
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let usage = fs::read_to_string(object.with_extension("su"))?;
    let mut frames = Vec::new();
    for line in usage.lines() {
        let fields: Vec<_> = line.split('\t').collect();
        let function = fields[0].rsplit(':').next().unwrap_or_default().to_owned();
        frames.push((function, fields[1].parse()?));
    }
    assert!(!frames.is_empty(), "Missing stack measurements of {module}");
    Ok(frames)
}

/// Date blur runs beneath the firmware JPEG encoder. Its line workspace must
/// stay in picture scratch, rather than consume that task's remaining stack.
#[test]
#[ignore = "Requires ARM-capable Clang and LLD; run with --ignored"]
fn date_blur_stays_within_stack_budget() -> Result<()> {
    for (function, bytes) in stack_frames("date", "stamp.c")? {
        // Also catch a large workspace if the compiler inlines the blur.
        assert!(
            bytes <= 1024,
            "Date stack frame exceeds budget: {function} {bytes}"
        );
        if function == "blur_line" {
            assert!(
                bytes <= 128,
                "Date blur stack frame exceeds budget: {bytes}"
            );
        }
    }
    Ok(())
}

/// The bytes that the deepest chain of Date Imprint may take of the stack of
/// the firmware JPEG encoder task. That stack has little room: a 992-byte
/// frame of Glow made the task warn of a low stack. Before this check, the
/// deepest chain took 848 bytes; a derived build whose chain took 976 bytes
/// hung a GR IV 1.11 while it saved a photo with Date Imprint on.
const DATE_STACK_BUDGET: usize = 800;
/// The frame of `date_light_blocks`, the NEON assembly of `stamp.c`, which
/// `-fstack-usage` does not measure: six registers, d8 to d15, and 64 bytes
/// of scratch.
const DATE_LIGHT_BLOCKS_FRAME: usize = 6 * 4 + 8 * 8 + 64;

/// Each call chain of `date_apply` down to a leaf, as `stamp.c` calls them.
/// A function that the compiler inlines has no frame of its own and counts
/// 0; `date_light_blocks` counts DATE_LIGHT_BLOCKS_FRAME.
#[rustfmt::skip]
const DATE_CHAINS: &[&[&str]] = &[
    &["date_apply", "stamp_sample", "light_row", "date_light_blocks"],
    &["date_apply", "stamp_sample", "light_row", "light_pair"],
    &["date_apply", "stamp_sample", "sample_products", "upright"],
    &["date_apply", "stamp_sample", "stored_box"],
    &["date_apply", "stamp", "stamp_draw", "light_row", "date_light_blocks"],
    &["date_apply", "stamp", "stamp_draw", "light_row", "light_pair"],
    &["date_apply", "stamp", "stamp_draw", "blend_row"],
    &["date_apply", "stamp", "light_pair"],
    &["date_apply", "stamp", "stamp_mask", "glyph", "classic_glyph", "bar", "span"],
    &["date_apply", "stamp", "stamp_mask", "glyph", "dots_glyph", "dot"],
    &["date_apply", "stamp", "stamp_mask", "blur_line"],
    &["date_apply", "stamp", "stamp_mask", "text_width", "advance"],
    &["date_apply", "stamp", "mask_view"],
    &["date_apply", "stored_box"],
    &["date_apply", "gr2_paint", "upright"],
    &["date_apply", "gr2_paint", "stored_box"],
    &["date_apply", "date_text", "number"],
];

/// Date Imprint runs beneath the firmware JPEG encoder: each call chain of
/// its camera build stays within DATE_STACK_BUDGET.
#[test]
#[ignore = "Requires ARM-capable Clang and LLD; run with --ignored"]
fn date_chain_stays_within_stack_budget() -> Result<()> {
    let frames = stack_frames("date", "stamp.c")?;
    let frame = |name: &str| -> usize {
        if name == "date_light_blocks" {
            return DATE_LIGHT_BLOCKS_FRAME;
        }
        frames
            .iter()
            .find(|(function, _)| function == name)
            .map_or(0, |(_, bytes)| *bytes)
    };
    for chain in DATE_CHAINS {
        let total: usize = chain.iter().map(|name| frame(name)).sum();
        assert!(
            total <= DATE_STACK_BUDGET,
            "Date call chain {chain:?} takes {total} bytes of the encoder stack, over {DATE_STACK_BUDGET}"
        );
    }
    // A function of stamp.c that no chain names would escape the check.
    for (function, _) in &frames {
        assert!(
            DATE_CHAINS
                .iter()
                .any(|chain| chain.contains(&function.as_str())),
            "Date function {function} is in no call chain of the stack check"
        );
    }
    Ok(())
}

/// Glow also runs beneath the firmware JPEG encoder. Its row workspaces must
/// stay in picture scratch: a 992-byte frame of light_row made the encoder
/// task warn of a low stack.
#[test]
#[ignore = "Requires ARM-capable Clang and LLD; run with --ignored"]
fn glow_stays_within_stack_budget() -> Result<()> {
    for source in ["glow.c", "softness.c"] {
        for (function, bytes) in stack_frames("glow", source)? {
            assert!(
                bytes <= 640,
                "Glow stack frame exceeds budget: {function} {bytes}"
            );
        }
    }
    Ok(())
}

/// A module that needs a compiler helper does not build, because the core does
/// not export it.
#[test]
#[ignore = "Requires ARM-capable Clang and LLD; run with --ignored"]
fn synthetic_module_rejects_unknown_imports() -> Result<()> {
    let tools = tools()?;
    let directory = tempfile::tempdir()?;
    let source = directory.path().join("divide.c");
    fs::write(
        &source,
        "#include \"grkit.h\"\nu32 divide(u32 a, u32 b) { return a / b; }\nstatic const GrkitRegistration r[] = {{0, 0}};\nGRKIT_MODULE(r, 0, 0, 0, 0, 0, 0);\n",
    )?;
    let error = build_module(
        "DIVIDE",
        1,
        &[source],
        &directory.path().join("objects"),
        tools.clang.to_str().unwrap(),
        tools.lld.to_str().unwrap(),
    )
    .unwrap_err();
    assert!(error.to_string().contains("__aeabi_uidiv"), "{error}");
    Ok(())
}

/// The kernels of Glow that have NEON code (`modules/glow/glow_kernels.c` and
/// `modules/glow/softness_kernels.c`)
/// give the bytes of their C code on random inputs and lengths: the test
/// program `modules/glow/neon_parity.c` links the files built with NEON and
/// built with `GLOW_SCALAR` and `SOFTNESS_SCALAR`, and runs under qemu-arm (`GRKIT_QEMU_ARM`).
#[test]
#[ignore = "Requires ARM-capable Clang and LLD and qemu-arm; run with --ignored"]
fn synthetic_glow_neon_parity() -> Result<()> {
    const KERNELS: [&str; 11] = [
        "glow_clip",
        "glow_clip_total",
        "glow_rgb",
        "glow_light",
        "glow_ycc",
        "glow_luma",
        "glow_chroma",
        "softness_halve_luma",
        "softness_halve",
        "softness_enlarge",
        "softness_enlarge_luma",
    ];
    let tools = tools()?;
    let directory = tempfile::tempdir()?;
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let glow = root.join("modules/glow");
    let sdk = root.join("runtime/sdk");
    let compile = |source: &str, object: &str, mode: &str, extra: &[String]| -> Result<()> {
        toolchain::run(
            &tools.clang,
            toolchain::CAMERA_TARGET
                .iter()
                .map(|flag| flag.to_string())
                .chain(
                    [
                        mode,
                        "-O2",
                        "-ffreestanding",
                        "-fno-builtin",
                        "-fno-stack-protector",
                        "-c",
                    ]
                    .map(String::from),
                )
                .chain(extra.iter().cloned())
                .chain([
                    "-I".into(),
                    sdk.display().to_string(),
                    glow.join(source).display().to_string(),
                    "-o".into(),
                    directory.path().join(object).display().to_string(),
                ]),
        )
    };
    let scalar: Vec<String> = ["-DGLOW_SCALAR", "-DSOFTNESS_SCALAR"]
        .map(String::from)
        .into_iter()
        .chain(KERNELS.iter().map(|name| format!("-D{name}=scalar_{name}")))
        .collect();
    compile("glow_kernels.c", "neon.o", "-mthumb", &[])?;
    compile("glow_kernels.c", "scalar.o", "-mthumb", &scalar)?;
    compile("softness_kernels.c", "softness-neon.o", "-mthumb", &[])?;
    compile(
        "softness_kernels.c",
        "softness-scalar.o",
        "-mthumb",
        &scalar,
    )?;
    // ARM mode: the entry point of the program.
    compile("neon_parity.c", "parity.o", "-marm", &[])?;
    let program = directory.path().join("parity");
    toolchain::run(
        &tools.lld,
        ["-static", "-e", "_start", "-o"]
            .map(String::from)
            .into_iter()
            .chain([program.display().to_string()])
            .chain(
                [
                    "parity.o",
                    "neon.o",
                    "scalar.o",
                    "softness-neon.o",
                    "softness-scalar.o",
                ]
                .map(|object| directory.path().join(object).display().to_string()),
            ),
    )?;
    let qemu = std::env::var("GRKIT_QEMU_ARM").unwrap_or_else(|_| "qemu-arm".into());
    let result = std::process::Command::new(&qemu)
        .arg(&program)
        .output()
        .with_context(|| format!("Run {qemu}"))?;
    let output = String::from_utf8_lossy(&result.stdout);
    ensure!(
        result.status.success() && output.contains("NEON == C"),
        "Glow kernels: {output}{}",
        String::from_utf8_lossy(&result.stderr)
    );
    Ok(())
}

/// The NEON code of Date Imprint (`modules/date/stamp.c`) gives the bytes of
/// its C code: the test program `modules/date/neon_parity.c` links the file
/// built with NEON and built with `DATE_SCALAR`, stamps the same random
/// planes with both, and runs under qemu-arm (`GRKIT_QEMU_ARM`).
#[test]
#[ignore = "Requires ARM-capable Clang and LLD and qemu-arm; run with --ignored"]
fn synthetic_date_neon_parity() -> Result<()> {
    let tools = tools()?;
    let directory = tempfile::tempdir()?;
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let date = root.join("modules/date");
    let sdk = root.join("runtime/sdk");
    // The setting handles of modules/date, as `grkit module build` declares them.
    fs::write(
        directory.path().join("grkit_module.h"),
        "#define SETTING_STYLE GRKIT_SETTING(0)\n#define SETTING_LOOK GRKIT_SETTING(1)\n\
         #define SETTING_POSITION GRKIT_SETTING(2)\n",
    )?;
    let compile = |source: &str, object: &str, mode: &str, extra: &[&str]| -> Result<()> {
        toolchain::run(
            &tools.clang,
            toolchain::CAMERA_TARGET
                .iter()
                .map(|flag| flag.to_string())
                .chain(
                    [
                        mode,
                        "-Os",
                        "-ffreestanding",
                        "-fno-builtin",
                        "-fno-stack-protector",
                        "-c",
                    ]
                    .map(String::from),
                )
                .chain(extra.iter().map(|flag| flag.to_string()))
                .chain([
                    "-I".into(),
                    sdk.display().to_string(),
                    "-I".into(),
                    directory.path().display().to_string(),
                    date.join(source).display().to_string(),
                    "-o".into(),
                    directory.path().join(object).display().to_string(),
                ]),
        )
    };
    compile("stamp.c", "neon.o", "-mthumb", &[])?;
    compile(
        "stamp.c",
        "scalar.o",
        "-mthumb",
        &["-DDATE_SCALAR", "-Ddate_apply=scalar_date_apply"],
    )?;
    // ARM mode: the entry point of the program.
    compile("neon_parity.c", "parity.o", "-marm", &[])?;
    let program = directory.path().join("parity");
    toolchain::run(
        &tools.lld,
        ["-static", "-e", "_start", "-o"]
            .map(String::from)
            .into_iter()
            .chain([program.display().to_string()])
            .chain(
                ["parity.o", "neon.o", "scalar.o"]
                    .map(|object| directory.path().join(object).display().to_string()),
            ),
    )?;
    let qemu = std::env::var("GRKIT_QEMU_ARM").unwrap_or_else(|_| "qemu-arm".into());
    let result = std::process::Command::new(&qemu)
        .arg(&program)
        .output()
        .with_context(|| format!("Run {qemu}"))?;
    let output = String::from_utf8_lossy(&result.stdout);
    ensure!(
        result.status.success() && output.contains("NEON == C"),
        "Date stamp: {output}{}",
        String::from_utf8_lossy(&result.stderr)
    );
    Ok(())
}

/// The NEON code of the film grain (`modules/grain/grain.c`) gives the
/// bytes of its C code: the test program `modules/grain/neon_parity.c` links
/// the file built with NEON and built with `GRAIN_SCALAR`, draws the grain on
/// the same random planes with both, and runs under qemu-arm
/// (`GRKIT_QEMU_ARM`).
#[test]
#[ignore = "Requires ARM-capable Clang and LLD and qemu-arm; run with --ignored"]
fn synthetic_grain_film_neon_parity() -> Result<()> {
    let tools = tools()?;
    let directory = tempfile::tempdir()?;
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let grain = root.join("modules/grain");
    let sdk = root.join("runtime/sdk");
    // The setting handles of modules/grain, as `grkit module build` declares them.
    fs::write(
        directory.path().join("grkit_module.h"),
        "#include \"grkit.h\"\n#define SETTING_STYLE GRKIT_SETTING(0)\n\
         #define SETTING_ICON GRKIT_SETTING(1)\n\
         #define USED_CORE_GRAIN GRKIT_USED(0)\n\
         #define USED_CORE_GRAIN_SIZE GRKIT_USED(1)\n",
    )?;
    let compile = |source: &str, object: &str, mode: &str, extra: &[String]| -> Result<()> {
        toolchain::run(
            &tools.clang,
            toolchain::CAMERA_TARGET
                .iter()
                .map(|flag| flag.to_string())
                .chain(
                    [
                        mode,
                        "-Os",
                        "-ffreestanding",
                        "-fno-builtin",
                        "-fno-stack-protector",
                        "-c",
                    ]
                    .map(String::from),
                )
                .chain(extra.iter().cloned())
                .chain([
                    "-I".into(),
                    sdk.display().to_string(),
                    "-I".into(),
                    directory.path().display().to_string(),
                    grain.join(source).display().to_string(),
                    "-o".into(),
                    directory.path().join(object).display().to_string(),
                ]),
        )
    };
    compile("grain.c", "neon.o", "-mthumb", &[])?;
    // The C build names each global scalar_*, so both link into one program.
    let scalar: Vec<String> = std::iter::once("-DGRAIN_SCALAR".to_string())
        .chain(
            [
                "grain_draw",
                "grain_apply",
                "grain_tone_of",
                "grain_auto_size",
                "grain_kernel_table",
                "grain_blend_weight",
                "grain_blend_norm",
                "grain_luma_blocks",
                "grain_chroma_blocks",
                "grain_vblend",
                "grain_hblend",
                "grain_film_blocks",
                "grain_mono_blocks",
            ]
            .map(|name| format!("-D{name}=scalar_{name}")),
        )
        .collect();
    compile("grain.c", "scalar.o", "-mthumb", &scalar)?;
    // ARM mode: the entry point of the program.
    compile("neon_parity.c", "parity.o", "-marm", &[])?;
    let program = directory.path().join("parity");
    toolchain::run(
        &tools.lld,
        ["-static", "-e", "_start", "-o"]
            .map(String::from)
            .into_iter()
            .chain([program.display().to_string()])
            .chain(
                ["parity.o", "neon.o", "scalar.o"]
                    .map(|object| directory.path().join(object).display().to_string()),
            ),
    )?;
    let qemu = std::env::var("GRKIT_QEMU_ARM").unwrap_or_else(|_| "qemu-arm".into());
    let result = std::process::Command::new(&qemu)
        .arg(&program)
        .output()
        .with_context(|| format!("Run {qemu}"))?;
    let output = String::from_utf8_lossy(&result.stdout);
    ensure!(
        result.status.success() && output.contains("NEON == C"),
        "Film grain: {output}{}",
        String::from_utf8_lossy(&result.stderr)
    );
    Ok(())
}

/// The NEON code of the grain noise (`runtime/grain_noise.h`) gives the bytes
/// of its C code: the test program `tests/runtime/grain_neon_parity.c` links
/// the noise built with its assembly part and built with `GRAIN_SCALAR`,
/// fills the same planes with both, and runs under qemu-arm
/// (`GRKIT_QEMU_ARM`).
#[test]
#[ignore = "Requires ARM-capable Clang and LLD and qemu-arm; run with --ignored"]
fn synthetic_grain_neon_parity() -> Result<()> {
    let tools = tools()?;
    let directory = tempfile::tempdir()?;
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let source = root.join("tests/runtime/grain_neon_parity.c");
    let compile = |object: &str, mode: &str, extra: &[&str]| -> Result<()> {
        toolchain::run(
            &tools.clang,
            toolchain::CAMERA_TARGET
                .iter()
                .map(|flag| flag.to_string())
                .chain(
                    [
                        mode,
                        "-Os",
                        "-ffreestanding",
                        "-fno-builtin",
                        "-fno-stack-protector",
                        "-c",
                    ]
                    .map(String::from),
                )
                .chain(extra.iter().map(|flag| flag.to_string()))
                .chain([
                    "-I".into(),
                    root.join("runtime").display().to_string(),
                    source.display().to_string(),
                    "-o".into(),
                    directory.path().join(object).display().to_string(),
                ]),
        )
    };
    // Thumb, as the camera builds the noise (runtime/picture.c).
    compile("neon.o", "-mthumb", &["-DGRAIN_PARITY_PLANE=neon_plane"])?;
    compile(
        "scalar.o",
        "-mthumb",
        &["-DGRAIN_SCALAR", "-DGRAIN_PARITY_PLANE=scalar_plane"],
    )?;
    // ARM mode: the entry point of the program.
    compile("parity.o", "-marm", &[])?;
    let program = directory.path().join("parity");
    toolchain::run(
        &tools.lld,
        ["-static", "-e", "_start", "-o"]
            .map(String::from)
            .into_iter()
            .chain([program.display().to_string()])
            .chain(
                ["parity.o", "neon.o", "scalar.o"]
                    .map(|object| directory.path().join(object).display().to_string()),
            ),
    )?;
    let qemu = std::env::var("GRKIT_QEMU_ARM").unwrap_or_else(|_| "qemu-arm".into());
    let result = std::process::Command::new(&qemu)
        .arg(&program)
        .output()
        .with_context(|| format!("Run {qemu}"))?;
    let output = String::from_utf8_lossy(&result.stdout);
    ensure!(
        result.status.success() && output.contains("NEON == C"),
        "Grain noise: {output}{}",
        String::from_utf8_lossy(&result.stderr)
    );
    Ok(())
}

/// Defaults are optional, bounded by the setting range, and emitted into the SDK descriptor.
#[test]
fn module_setting_defaults_are_validated() -> Result<()> {
    let directory = tempfile::tempdir()?;
    let folder = template_folder(directory.path(), "DEFAULT")?;
    let path = folder.join("module.toml");
    let original = fs::read_to_string(&path)?;
    let (manifest, _, _) = module::generate(&folder)?;
    assert!(manifest.settings.iter().all(|s| s.default == 0));
    let text = original.replace("[[settings]]", "[[settings]]\ndefault = 1");
    fs::write(&path, &text)?;
    let (manifest, code, _) = module::generate(&folder)?;
    assert!(manifest.settings.iter().all(|s| s.default == 1));
    assert!(code.contains(".default_value = 1"));
    fs::write(&path, text.replace("default = 1", "default = 65536"))?;
    assert!(module::generate(&folder)
        .unwrap_err()
        .to_string()
        .contains("default is outside"));
    Ok(())
}

#[test]
fn settings_page_has_independent_rows_and_one_tile() -> Result<()> {
    let directory = tempfile::tempdir()?;
    let folder = template_folder(directory.path(), "SETTINGS")?;
    let manifest = r#"id = "SETTINGS"
version = 1
tiles = ["tiles/0-module.png"]
[[settings]]
key = "FIRST"
values = 4
[[settings]]
key = "SECOND"
values = 4
[page]
kind = "settings"
settings = ["FIRST", "SECOND"]
"#;
    fs::write(folder.join("module.toml"), manifest)?;
    for language in grkit_core::language::Language::ALL {
        fs::write(
            folder.join(format!("text/{}.toml", language.code())),
            r#"title = "Settings"
[settings.FIRST]
label = "First"
values = ["Off", "Weak", "Medium", "Strong"]
[settings.SECOND]
label = "Second"
values = ["Off", "Weak", "Medium", "Strong"]
"#,
        )?;
    }
    let (_, code, _) = module::generate(&folder)?;
    assert!(code.contains(".kind = GRKIT_PAGE_SETTINGS"));
    assert!(code.contains(".setting_rows = 2"));
    assert!(!code.contains("page_summaries"));
    for invalid in [
        manifest.replace(
            "kind = \"settings\"",
            "kind = \"settings\"\nsetting = \"FIRST\"",
        ),
        manifest.replace("settings = [\"FIRST\", \"SECOND\"]", "settings = []"),
        manifest.replace("tiles = [\"tiles/0-module.png\"]", "tiles = []"),
    ] {
        fs::write(folder.join("module.toml"), invalid)?;
        assert!(module::generate(&folder).is_err());
    }
    Ok(())
}

/// `order` lists the values of a row in another order, each value once: the
/// first row of a page with `GrkitPage.order`, a later row with
/// `GrkitPage.row_orders`.
#[test]
fn setting_order_lists_a_row_in_its_order() -> Result<()> {
    let directory = tempfile::tempdir()?;
    let folder = template_folder(directory.path(), "ORDER")?;
    let manifest = r#"id = "ORDER"
version = 1
tiles = ["tiles/0-module.png"]
[[settings]]
key = "FIRST"
values = 4
order = [0, 3, 1, 2]
[[settings]]
key = "SECOND"
values = 4
[page]
kind = "settings"
settings = ["FIRST", "SECOND"]
"#;
    fs::write(folder.join("module.toml"), manifest)?;
    for language in grkit_core::language::Language::ALL {
        fs::write(
            folder.join(format!("text/{}.toml", language.code())),
            r#"title = "Order"
[settings.FIRST]
label = "First"
values = ["Off", "Weak", "Strong", "Extra Weak"]
[settings.SECOND]
label = "Second"
values = ["Off", "Weak", "Medium", "Strong"]
"#,
        )?;
    }
    let (_, code, _) = module::generate(&folder)?;
    assert!(code.contains("static const u8 page_order[] = {0, 3, 1, 2};"));
    assert!(code
        .contains(".rows = 4, .setting_rows = 2, .settings = page_settings, .order = page_order}"));
    for (invalid, error) in [
        ("order = [0, 3, 1, 1]", "each of its values once"),
        ("order = [0, 3, 1]", "each of its values once"),
        ("order = [0, 4, 1, 2]", "each of its values once"),
    ] {
        fs::write(
            folder.join("module.toml"),
            manifest.replace("order = [0, 3, 1, 2]", invalid),
        )?;
        let message = module::generate(&folder).unwrap_err().to_string();
        assert!(message.contains(error), "{message}");
    }
    fs::write(
        folder.join("module.toml"),
        manifest.replace(
            "settings = [\"FIRST\", \"SECOND\"]",
            "settings = [\"SECOND\", \"FIRST\"]",
        ),
    )?;
    let (_, code, _) = module::generate(&folder)?;
    assert!(!code.contains("page_order"));
    assert!(code.contains("static const u8 row_1_order[] = {0, 3, 1, 2};"));
    assert!(code.contains("static const u8 *const row_orders[] = {0, row_1_order};"));
    assert!(code.contains(".settings = page_settings, .row_orders = row_orders}"));
    // A later row of a core setting has its order in `orders` of the page.
    let core = manifest
        .replace("order = [0, 3, 1, 2]\n", "")
        .replace("tiles =", "uses = [\"CORE.GRAIN_SIZE\"]\ntiles =")
        .replace(
            "settings = [\"FIRST\", \"SECOND\"]",
            "settings = [\"FIRST\", \"CORE.GRAIN_SIZE\"]\norders = { \"CORE.GRAIN_SIZE\" = [0, 3, 1, 2] }",
        );
    for language in grkit_core::language::Language::ALL {
        let path = folder.join(format!("text/{}.toml", language.code()));
        let text = fs::read_to_string(&path)?
            .replace("[settings.SECOND]", "[settings.\"CORE.GRAIN_SIZE\"]");
        fs::write(path, text)?;
    }
    fs::write(folder.join("module.toml"), &core)?;
    let (_, code, _) = module::generate(&folder)?;
    assert!(code.contains("static const u8 row_1_order[] = {0, 3, 1, 2};"));
    for invalid in ["[0, 3, 1]", "[0, 3, 1, 1]"] {
        fs::write(
            folder.join("module.toml"),
            core.replace("[0, 3, 1, 2] }", &format!("{invalid} }}")),
        )?;
        let message = module::generate(&folder).unwrap_err().to_string();
        assert!(message.contains("each of its values once"), "{message}");
    }
    Ok(())
}

/// `abbreviations` names each value of a later settings row
/// (`GrkitPage.row_abbreviations`), of a setting of the module or a used
/// one. A row without abbreviations has entry 0, and so has the first row.
#[test]
fn abbreviations_name_each_value_of_a_later_row() -> Result<()> {
    let directory = tempfile::tempdir()?;
    let folder = template_folder(directory.path(), "NAMES")?;
    let line = "abbreviations = { SECOND = [\"A\", \"GR1S\", \"SLD\"], \"CORE.GRAIN_SIZE\" = [\"AUTO\", \"S\", \"M\", \"L\"] }";
    let manifest = format!(
        r#"id = "NAMES"
version = 1
tiles = ["tiles/0-module.png"]
uses = ["CORE.GRAIN_SIZE"]
[[settings]]
key = "FIRST"
values = 2
[[settings]]
key = "SECOND"
values = 3
[[settings]]
key = "THIRD"
values = 2
[page]
kind = "settings"
settings = ["FIRST", "SECOND", "THIRD", "CORE.GRAIN_SIZE"]
{line}
"#
    );
    fs::write(folder.join("module.toml"), &manifest)?;
    for language in grkit_core::language::Language::ALL {
        fs::write(
            folder.join(format!("text/{}.toml", language.code())),
            r#"title = "Names"
[settings.FIRST]
label = "First"
values = ["Off", "On"]
[settings.SECOND]
label = "Second"
values = ["A", "B", "C"]
[settings.THIRD]
label = "Third"
values = ["Off", "On"]
[settings."CORE.GRAIN_SIZE"]
label = "Size"
values = ["Auto", "Small", "Medium", "Large"]
"#,
        )?;
    }
    let (_, code, _) = module::generate(&folder)?;
    assert!(code.contains("static const u32 row_1_abbreviations[] = {GRKIT_ABBREVIATION('A', 0, 0, 0), GRKIT_ABBREVIATION('G', 'R', '1', 'S'), GRKIT_ABBREVIATION('S', 'L', 'D', 0)};"));
    assert!(code.contains(
        "static const u32 row_3_abbreviations[] = {GRKIT_ABBREVIATION('A', 'U', 'T', 'O'), "
    ));
    assert!(code.contains(
        "static const u32 *const row_abbreviations[] = {0, row_1_abbreviations, 0, row_3_abbreviations};"
    ));
    assert!(code.contains(".settings = page_settings, .row_abbreviations = row_abbreviations}"));
    for (invalid, error) in [
        // The first row has the icons of the page.
        (
            "abbreviations = { FIRST = [\"A\", \"B\"] }",
            "not a later settings row",
        ),
        (
            "abbreviations = { MISSING = [\"A\"] }",
            "not a later settings row",
        ),
        (
            "abbreviations = { SECOND = [\"A\", \"B\"] }",
            "one for each of its 3 values",
        ),
        (
            "abbreviations = { SECOND = [\"A\", \"B\", \"Slide\"] }",
            "1 to 4 characters",
        ),
        (
            "abbreviations = { SECOND = [\"A\", \"B\", \"\"] }",
            "1 to 4 characters",
        ),
        (
            "abbreviations = { SECOND = [\"A\", \"B\", \"A\"] }",
            "\"A\" twice",
        ),
    ] {
        fs::write(folder.join("module.toml"), manifest.replace(line, invalid))?;
        let message = module::generate(&folder).unwrap_err().to_string();
        assert!(message.contains(error), "{message}");
    }
    // A page without abbreviations has no field.
    fs::write(folder.join("module.toml"), manifest.replace(line, ""))?;
    let (_, code, _) = module::generate(&folder)?;
    assert!(!code.contains("row_abbreviations"));
    Ok(())
}

/// A child of a group has its own `abbreviations`; the group itself has
/// none.
#[test]
fn a_group_child_has_its_own_abbreviations() -> Result<()> {
    let directory = tempfile::tempdir()?;
    let folder = group_folder(directory.path())?;
    let child = "settings = [\"SECOND_ENABLED\", \"SECOND_STRENGTH\"]";
    let manifest = GROUP_MANIFEST.replace(
        child,
        &format!("{child}\nabbreviations = {{ SECOND_STRENGTH = [\"W\", \"M\", \"S\"] }}"),
    );
    fs::write(folder.join("module.toml"), &manifest)?;
    let (_, code, _) = module::generate(&folder)?;
    assert!(code.contains(
        "static const u32 *const child_1_row_abbreviations[] = {0, child_1_row_1_abbreviations};"
    ));
    assert!(code.contains(
        ".settings = child_1_page_settings, .row_abbreviations = child_1_row_abbreviations"
    ));
    assert!(!code.contains("child_0_row_abbreviations"));
    fs::write(
        folder.join("module.toml"),
        manifest.replace(
            "kind = \"group\"",
            "kind = \"group\"\nabbreviations = { FIRST_STRENGTH = [\"W\", \"M\", \"S\"] }",
        ),
    )?;
    let message = module::generate(&folder).unwrap_err().to_string();
    assert!(
        message.contains("A group page has no abbreviations"),
        "{message}"
    );
    Ok(())
}

/// A settings row after the first can have more values than a native value
/// page holds (runtime/menu_settings.h: settings_long), up to
/// NATIVE_SETTING_VALUES.
#[test]
fn a_later_settings_row_can_have_a_long_value_list() -> Result<()> {
    let directory = tempfile::tempdir()?;
    let folder = template_folder(directory.path(), "LONG")?;
    let write = |values: usize| -> Result<()> {
        fs::write(
            folder.join("module.toml"),
            format!(
                "id = \"LONG\"\nversion = 1\ntiles = [\"tiles/0-module.png\"]\n\
                 [[settings]]\nkey = \"FIRST\"\nvalues = 2\n\
                 [[settings]]\nkey = \"SECOND\"\nvalues = {values}\n\
                 [page]\nkind = \"settings\"\nsettings = [\"FIRST\", \"SECOND\"]\n"
            ),
        )?;
        let names: Vec<String> = (0..values).map(|value| format!("\"{value}\"")).collect();
        for language in grkit_core::language::Language::ALL {
            fs::write(
                folder.join(format!("text/{}.toml", language.code())),
                format!(
                    "title = \"Long\"\n[settings.FIRST]\nlabel = \"First\"\nvalues = [\"Off\", \"On\"]\n\
                     [settings.SECOND]\nlabel = \"Second\"\nvalues = [{}]\n",
                    names.join(", ")
                ),
            )?;
        }
        Ok(())
    };
    write(12)?;
    let (_, code, _) = module::generate(&folder)?;
    assert!(code.contains(".setting_rows = 2"));
    write(grkit_core::runtime::NATIVE_SETTING_VALUES + 1)?;
    assert!(module::generate(&folder).is_err());
    Ok(())
}

const GROUP_MANIFEST: &str = r#"id = "GROUP"
version = 1
tiles = ["tiles/0-module.png", "tiles/0-module.png", "tiles/0-module.png"]
[[settings]]
key = "FIRST_ENABLED"
values = 2
[[settings]]
key = "FIRST_STRENGTH"
values = 3
default = 1
[[settings]]
key = "SECOND_ENABLED"
values = 2
[[settings]]
key = "SECOND_STRENGTH"
values = 3
default = 1
[page]
kind = "group"
[[page.children]]
key = "FIRST"
settings = ["FIRST_ENABLED", "FIRST_STRENGTH"]
[[page.children]]
key = "SECOND"
settings = ["SECOND_ENABLED", "SECOND_STRENGTH"]
"#;

const GROUP_TEXT: &str = r#"title = "Group"
[children.FIRST]
title = "First"
[children.SECOND]
title = "Second"
[settings.FIRST_ENABLED]
label = "Enable"
values = ["Off", "On"]
[settings.FIRST_STRENGTH]
label = "Strength"
values = ["Weak", "Medium", "Strong"]
[settings.SECOND_ENABLED]
label = "Enable"
values = ["Off", "On"]
[settings.SECOND_STRENGTH]
label = "Strength"
values = ["Weak", "Medium", "Strong"]
"#;

fn group_folder(directory: &Path) -> Result<std::path::PathBuf> {
    let folder = template_folder(directory, "GROUP")?;
    fs::write(folder.join("module.toml"), GROUP_MANIFEST)?;
    for language in grkit_core::language::Language::ALL {
        fs::write(
            folder.join(format!("text/{}.toml", language.code())),
            GROUP_TEXT,
        )?;
    }
    Ok(folder)
}

#[test]
fn group_page_registers_ordered_children_with_independent_settings() -> Result<()> {
    let directory = tempfile::tempdir()?;
    let folder = group_folder(directory.path())?;
    let (manifest, code, _) = module::generate(&folder)?;
    let page = manifest.page.unwrap();
    assert_eq!(page.kind, module::PageKind::Group);
    assert_eq!(page.children[0].key, "FIRST");
    assert_eq!(page.children[1].key, "SECOND");
    assert!(code.contains(".kind = GRKIT_PAGE_GROUP, .setting = GRKIT_NO_SETTING"));
    assert!(code.contains(".rows = 2, .children = page_children"));
    assert!(code.contains("page_children[] = {&page_child_0, &page_child_1}"));
    assert!(
        code.contains(".setting = 0, .flags = GRKIT_PAGE_MENU_ONLY, .title = child_0_page_title")
    );
    assert!(
        code.contains(".setting = 2, .flags = GRKIT_PAGE_MENU_ONLY, .title = child_1_page_title")
    );
    assert!(
        code.contains(".setting = 1, .label = child_0_row_1_label, .values = child_0_row_1_values")
    );
    assert!(
        code.contains(".setting = 3, .label = child_1_row_1_label, .values = child_1_row_1_values")
    );
    assert!(code.contains(".registration_count = 3"));
    let registrations = code
        .split("GrkitRegistration registrations[] = ")
        .nth(1)
        .unwrap();
    assert!(registrations.find("&page}").unwrap() < registrations.find("&page_child_0}").unwrap());
    assert!(
        registrations.find("&page_child_0}").unwrap()
            < registrations.find("&page_child_1}").unwrap()
    );
    assert!(!code.contains("page_labels") && !code.contains("page_summaries"));
    Ok(())
}

/// A color-only module gets the flag in its descriptor; others have none.
#[test]
fn color_only_modules_get_the_descriptor_flag() -> Result<()> {
    let directory = tempfile::tempdir()?;
    let folder = group_folder(directory.path())?;
    let (_, code, _) = module::generate(&folder)?;
    assert!(!code.contains(".flags = GRKIT_MODULE_COLOR_ONLY"));
    fs::write(
        folder.join("module.toml"),
        GROUP_MANIFEST.replace("version = 1\n", "version = 1\ncolor_only = true\n"),
    )?;
    let (manifest, code, _) = module::generate(&folder)?;
    assert!(manifest.color_only);
    assert!(code.contains(".flags = GRKIT_MODULE_COLOR_ONLY}"));
    Ok(())
}

/// A color-only setting gets its flag. It may be a later row of a page, but
/// not the first row of a page or of a group child.
#[test]
fn color_only_settings_are_later_rows() -> Result<()> {
    let directory = tempfile::tempdir()?;
    let folder = group_folder(directory.path())?;
    let path = folder.join("module.toml");
    let color = GROUP_MANIFEST.replace(
        "key = \"FIRST_STRENGTH\"\nvalues = 3",
        "key = \"FIRST_STRENGTH\"\nvalues = 3\nsaved = true\ncolor_only = true",
    );
    fs::write(&path, &color)?;
    let (_, code, _) = module::generate(&folder)?;
    assert!(code.contains(
        ".key = \"FIRST_STRENGTH\", .values = 3, .flags = GRKIT_SETTING_SAVED | GRKIT_SETTING_COLOR_ONLY"
    ));
    assert!(code.contains(".key = \"FIRST_ENABLED\", .values = 2, .flags = 0"));
    fs::write(
        &path,
        color.replace(
            "settings = [\"FIRST_ENABLED\", \"FIRST_STRENGTH\"]",
            "settings = [\"FIRST_STRENGTH\", \"FIRST_ENABLED\"]",
        ),
    )?;
    assert!(module::generate(&folder)
        .unwrap_err()
        .to_string()
        .contains("cannot be the first row"));
    Ok(())
}

const INDICATOR: &str = r#"
[[indicators]]
id = "first"
placement = "status_row"
enabled = { setting = "FIRST_ENABLED", equals = 1 }
icon = { setting = "FIRST_STRENGTH" }
"#;

#[test]
fn layers_share_enabled_conditions_and_allow_unconditional_declarations() -> Result<()> {
    let directory = tempfile::tempdir()?;
    let folder = group_folder(directory.path())?;
    let layers = r#"
[[layers]]
paint = "draw_guides"
setting = "FIRST_STRENGTH"
order = 20
follow_disp = true
enabled = { all = [{ setting = "FIRST_ENABLED", equals = 0 }, { setting = "SECOND_ENABLED", not_equals = 1 }] }
[[layers]]
paint = "draw_mask"
order = 10
"#;
    fs::write(
        folder.join("module.toml"),
        format!("{GROUP_MANIFEST}{layers}"),
    )?;
    let (_, code, _) = module::generate(&folder)?;
    assert!(code.contains(".setting = 0, .comparison = GRKIT_CONDITION_EQUALS, .value = 0"));
    assert!(code.contains(".setting = 2, .comparison = GRKIT_CONDITION_NOT_EQUALS, .value = 1"));
    assert!(code.contains(".condition_count = 2, .conditions = layer_0_conditions"));
    assert!(code.contains(".condition_count = 0, .conditions = 0"));
    Ok(())
}

#[test]
fn layers_reject_invalid_enabled_conditions() -> Result<()> {
    let directory = tempfile::tempdir()?;
    let folder = group_folder(directory.path())?;
    let invalid = [
        "{ all = [] }".to_owned(),
        "{ setting = \"MISSING\", equals = 0 }".to_owned(),
        "{ setting = \"FIRST_ENABLED\", equals = 2 }".to_owned(),
        "{ setting = \"FIRST_ENABLED\" }".to_owned(),
        "{ setting = \"FIRST_ENABLED\", equals = 0, not_equals = 1 }".to_owned(),
        format!(
            "{{ all = [{}] }}",
            ["{ setting = \"FIRST_ENABLED\", equals = 1 }"; 5].join(",")
        ),
    ];
    for enabled in invalid {
        fs::write(
            folder.join("module.toml"),
            format!(
                "{GROUP_MANIFEST}\n[[layers]]\npaint = \"draw\"\norder = 0\nenabled = {enabled}\n"
            ),
        )?;
        assert!(module::generate(&folder).is_err(), "accepted {enabled}");
    }
    Ok(())
}

#[test]
fn indicators_and_adj_children_share_strength_icons_without_using_strength_as_enabled() -> Result<()>
{
    let directory = tempfile::tempdir()?;
    let folder = group_folder(directory.path())?;
    let manifest = GROUP_MANIFEST.replace(
        "key = \"FIRST\"\nsettings =",
        "key = \"FIRST\"\nicon = { setting = \"FIRST_STRENGTH\" }\nsettings =",
    );
    fs::write(folder.join("module.toml"), format!("{manifest}{INDICATOR}"))?;
    let (_, code, _) = module::generate(&folder)?;
    assert!(code.contains("GrkitIcon child_0_icon"));
    assert!(code.contains(".icon = &child_0_icon"));
    assert!(code.contains(".kind = GRKIT_ICON_TILE, .setting = 1, .first_tile = 0"));
    assert!(code.contains(".setting = 0, .comparison = GRKIT_CONDITION_EQUALS, .value = 1"));
    assert!(code.contains(".placement = GRKIT_INDICATOR_STATUS_ROW, .slot = 0"));
    assert!(code.contains(".point = GRKIT_POINT_VIEWFINDER_INDICATOR"));
    assert!(code.contains(".registration_count = 4"));
    Ok(())
}

#[test]
fn indicators_accept_fixed_tiles_combined_conditions_and_native_tone() -> Result<()> {
    let directory = tempfile::tempdir()?;
    let folder = group_folder(directory.path())?;
    let manifest = GROUP_MANIFEST.replace("version = 1", "version = 1\nuses = [\"CORE.TONE\"]");
    let indicators = r#"
[[indicators]]
id = "combined"
placement = "status_row"
enabled = { all = [{ setting = "FIRST_ENABLED", not_equals = 0 }, { setting = "SECOND_ENABLED", equals = 0 }] }
icon = { tile = 2 }
[[indicators]]
id = "tone"
placement = "native_slot"
slot = "image_control"
enabled = { setting = "CORE.TONE", not_equals = 0 }
icon = { setting = "CORE.TONE" }
"#;
    fs::write(
        folder.join("module.toml"),
        format!("{manifest}{indicators}"),
    )?;
    let (_, code, _) = module::generate(&folder)?;
    assert!(code.contains(".condition_count = 2"));
    assert!(code.contains(".kind = GRKIT_ICON_TILE, .setting = GRKIT_NO_SETTING, .first_tile = 2"));
    assert!(code.contains(".kind = GRKIT_ICON_TONE, .setting = GRKIT_USE(0), .first_tile = 0"));
    assert!(
        code.contains(".placement = GRKIT_INDICATOR_NATIVE_SLOT, .slot = GRKIT_SLOT_IMAGE_CONTROL")
    );
    Ok(())
}

#[test]
fn status_row_indicators_show_core_labels() -> Result<()> {
    let directory = tempfile::tempdir()?;
    let folder = group_folder(directory.path())?;
    let manifest = GROUP_MANIFEST.replace("version = 1", "version = 1\nuses = [\"CORE.ASPECT\"]");
    let indicators = r#"
[[indicators]]
id = "date"
placement = "status_row"
enabled = { setting = "FIRST_ENABLED", equals = 1 }
icon = { label = "DATE" }
[[indicators]]
id = "ratio"
placement = "status_row"
enabled = { setting = "CORE.ASPECT", not_equals = 0 }
icon = { setting = "CORE.ASPECT", label = "ratio" }
"#;
    fs::write(
        folder.join("module.toml"),
        format!("{manifest}{indicators}"),
    )?;
    let (_, code, _) = module::generate(&folder)?;
    assert!(code.contains(".kind = GRKIT_ICON_LABEL, .setting = GRKIT_NO_SETTING, .first_tile = 8"));
    assert!(code.contains(".kind = GRKIT_ICON_LABEL, .setting = GRKIT_USE(0), .first_tile = 0"));
    // With a setting of the module, value n shows the nth label after the named one.
    let style = format!(
        "{manifest}\n[[indicators]]\nid = \"strength\"\nplacement = \"status_row\"\nenabled = {{ setting = \"FIRST_ENABLED\", equals = 1 }}\nicon = {{ setting = \"FIRST_STRENGTH\", label = \"DATE\" }}\n"
    );
    fs::write(folder.join("module.toml"), style)?;
    let (_, code, _) = module::generate(&folder)?;
    assert!(code.contains(".kind = GRKIT_ICON_LABEL, .setting = 1, .first_tile = 8"));
    let invalid = [
        // Not a core label, the load cue, a tile offset, or another setting.
        "icon = { label = \"XYZ\" }",
        "icon = { label = \"GRKit Loaded\" }",
        "icon = { label = \"DATE\", first_tile = 1 }",
        "icon = { setting = \"FIRST_STRENGTH\", label = \"ratio\" }",
        "icon = { setting = \"CORE.ASPECT\", label = \"DATE\" }",
        // Three values from the last label run past the labels.
        "icon = { setting = \"FIRST_STRENGTH\", label = \"DMY HM\" }",
    ];
    for icon in invalid {
        let manifest = format!(
            "{manifest}\n[[indicators]]\nid = \"bad\"\nplacement = \"status_row\"\nenabled = {{ setting = \"FIRST_ENABLED\", equals = 1 }}\n{icon}\n"
        );
        fs::write(folder.join("module.toml"), manifest)?;
        assert!(module::generate(&folder).is_err(), "accepted {icon}");
    }
    // Only the status row draws a label: not the Image Control slot or ADJ.
    let slot = format!(
        "{manifest}\n[[indicators]]\nid = \"slot\"\nplacement = \"native_slot\"\nslot = \"image_control\"\nenabled = {{ setting = \"FIRST_ENABLED\", equals = 1 }}\nicon = {{ label = \"DATE\" }}\n"
    );
    fs::write(folder.join("module.toml"), slot)?;
    assert!(module::generate(&folder).is_err());
    let child = manifest.replace(
        "key = \"FIRST\"\nsettings =",
        "key = \"FIRST\"\nicon = { label = \"DATE\" }\nsettings =",
    );
    fs::write(folder.join("module.toml"), child)?;
    assert!(module::generate(&folder).is_err());
    Ok(())
}

#[test]
fn indicators_reject_invalid_conditions_icons_and_placements() -> Result<()> {
    let directory = tempfile::tempdir()?;
    let folder = group_folder(directory.path())?;
    let invalid = [
        INDICATOR.replace("id = \"first\"", "id = \"\""),
        INDICATOR.replace("status_row", "append"),
        INDICATOR.replace("status_row", "native_slot"),
        INDICATOR.replace(
            "placement = \"status_row\"",
            "placement = \"status_row\"\nslot = \"image_control\"",
        ),
        INDICATOR.replace(
            "placement = \"status_row\"",
            "placement = \"native_slot\"\nslot = \"unknown\"",
        ),
        INDICATOR.replace("equals = 1", "equals = 2"),
        INDICATOR.replace("equals = 1", "equals = 1, not_equals = 0"),
        INDICATOR.replace(", equals = 1", ""),
        INDICATOR.replace("FIRST_ENABLED", "MISSING"),
        INDICATOR.replace(
            "{ setting = \"FIRST_ENABLED\", equals = 1 }",
            "{ all = [] }",
        ),
        INDICATOR.replace(
            "{ setting = \"FIRST_ENABLED\", equals = 1 }",
            &format!(
                "{{ all = [{}] }}",
                ["{ setting = \"FIRST_ENABLED\", equals = 1 }"; 5].join(",")
            ),
        ),
        INDICATOR.replace(
            "icon = { setting = \"FIRST_STRENGTH\" }",
            "icon = { tile = 3 }",
        ),
        INDICATOR.replace(
            "icon = { setting = \"FIRST_STRENGTH\" }",
            "icon = { tile = 1, first_tile = 0 }",
        ),
        INDICATOR.replace(
            "icon = { setting = \"FIRST_STRENGTH\" }",
            "icon = { setting = \"FIRST_STRENGTH\", first_tile = 1 }",
        ),
        INDICATOR.replace(
            "icon = { setting = \"FIRST_STRENGTH\" }",
            "icon = { setting = \"FIRST_STRENGTH\", first_tile = 4294967295 }",
        ),
        INDICATOR.replace(
            "icon = { setting = \"FIRST_STRENGTH\" }",
            "icon = { setting = \"FIRST_STRENGTH\", tile = 0 }",
        ),
        INDICATOR.replace(
            "icon = { setting = \"FIRST_STRENGTH\" }",
            "icon = { setting = \"MISSING\" }",
        ),
        format!("{INDICATOR}{INDICATOR}"),
        (0..7)
            .map(|i| INDICATOR.replace("id = \"first\"", &format!("id = \"item{i}\"")))
            .collect(),
    ];
    for indicators in invalid {
        fs::write(
            folder.join("module.toml"),
            format!("{GROUP_MANIFEST}{indicators}"),
        )?;
        assert!(module::generate(&folder).is_err(), "accepted {indicators}");
    }
    let native = INDICATOR.replace(
        "placement = \"status_row\"",
        "placement = \"native_slot\"\nslot = \"image_control\"",
    );
    fs::write(
        folder.join("module.toml"),
        format!(
            "{GROUP_MANIFEST}{native}{}",
            native.replace("id = \"first\"", "id = \"second\"")
        ),
    )?;
    assert!(module::generate(&folder)
        .unwrap_err()
        .to_string()
        .contains("image_control"));

    let invalid_child = GROUP_MANIFEST.replace(
        "key = \"FIRST\"\nsettings =",
        "key = \"FIRST\"\nicon = { setting = \"FIRST_STRENGTH\", first_tile = 1 }\nsettings =",
    );
    fs::write(folder.join("module.toml"), invalid_child)?;
    assert!(module::generate(&folder)
        .unwrap_err()
        .to_string()
        .contains("needs 3 tiles"));
    Ok(())
}

#[test]
fn indicator_only_module_needs_no_page_or_text_files() -> Result<()> {
    let directory = tempfile::tempdir()?;
    fs::write(
        directory.path().join("module.toml"),
        r#"id = "TONE"
version = 1
uses = ["CORE.TONE"]
[[indicators]]
id = "tone"
placement = "native_slot"
slot = "image_control"
enabled = { setting = "CORE.TONE", not_equals = 0 }
icon = { setting = "CORE.TONE" }
"#,
    )?;
    let (_, code, _) = module::generate(directory.path())?;
    assert!(code.contains(".registration_count = 1"));
    Ok(())
}

#[test]
fn group_page_rejects_invalid_structure_and_text() -> Result<()> {
    let directory = tempfile::tempdir()?;
    let folder = group_folder(directory.path())?;
    let manifest_path = folder.join("module.toml");
    let invalid_manifests = [
        GROUP_MANIFEST.split("[[page.children]]").next().unwrap().to_owned(),
        GROUP_MANIFEST.replace("kind = \"group\"", "kind = \"settings\""),
        GROUP_MANIFEST.replace("kind = \"group\"", "kind = \"group\"\nsetting = \"FIRST_ENABLED\""),
        GROUP_MANIFEST.replace("kind = \"group\"", "kind = \"group\"\nsettings = [\"FIRST_ENABLED\"]"),
        GROUP_MANIFEST.replace("kind = \"group\"", "kind = \"group\"\noptions = true"),
        GROUP_MANIFEST.replace("key = \"SECOND\"", "key = \"FIRST\""),
        GROUP_MANIFEST.replace("values = 2", "values = 3"),
        GROUP_MANIFEST.replace("key = \"FIRST\"", "key = \"first\""),
        GROUP_MANIFEST.replace("settings = [\"FIRST_ENABLED\", \"FIRST_STRENGTH\"]", "settings = []"),
        GROUP_MANIFEST.replace("settings = [\"FIRST_ENABLED\", \"FIRST_STRENGTH\"]", "settings = [\"MISSING\"]"),
        GROUP_MANIFEST.replace("settings = [\"FIRST_ENABLED\", \"FIRST_STRENGTH\"]", "settings = [\"FIRST_ENABLED\", \"FIRST_ENABLED\", \"FIRST_ENABLED\", \"FIRST_ENABLED\", \"FIRST_ENABLED\", \"FIRST_ENABLED\"]"),
        GROUP_MANIFEST.replace("tiles = [\"tiles/0-module.png\", \"tiles/0-module.png\", \"tiles/0-module.png\"]", "tiles = [\"tiles/0-module.png\", \"tiles/0-module.png\"]"),
        GROUP_MANIFEST.replace("version = 1", "version = 1\nuses = [\"?OPTION.ENABLED\"]").replace("settings = [\"FIRST_ENABLED\", \"FIRST_STRENGTH\"]", "settings = [\"OPTION.ENABLED\"]"),
        format!("{GROUP_MANIFEST}{}", (0..3).map(|i| format!("[[page.children]]\nkey = \"EXTRA{i}\"\nsettings = [\"FIRST_ENABLED\"]\n")).collect::<String>()),
    ];
    for manifest in invalid_manifests {
        fs::write(&manifest_path, &manifest)?;
        assert!(module::generate(&folder).is_err(), "accepted {manifest}");
    }
    fs::write(&manifest_path, GROUP_MANIFEST)?;
    let text_path = folder.join("text/en.toml");
    for text in [
        GROUP_TEXT.replace("children.FIRST", "children.MISSING"),
        GROUP_TEXT.replace("settings.FIRST_ENABLED", "settings.MISSING"),
        GROUP_TEXT.replace(
            "title = \"Group\"",
            "title = \"Group\"\nrows = [\"First\", \"Second\"]",
        ),
        GROUP_TEXT.replace("values = [\"Off\", \"On\"]", "values = [\"Off\"]"),
        GROUP_TEXT.replace(
            "title = \"First\"",
            &format!("title = \"{}\"", "A".repeat(65)),
        ),
        format!("{GROUP_TEXT}\n[children.EXTRA]\ntitle = \"Extra\"\n"),
    ] {
        fs::write(&text_path, &text)?;
        assert!(module::generate(&folder).is_err(), "accepted {text}");
    }
    fs::write(&text_path, GROUP_TEXT)?;
    fs::write(
        folder.join("text/ko.toml"),
        GROUP_TEXT.replace("title = \"First\"", "title = \"똠\""),
    )?;
    assert!(module::generate(&folder)
        .unwrap_err()
        .to_string()
        .contains("camera cannot draw"));
    Ok(())
}

/// A copy of the Guides module folder, whose page has an `fn_cycle`.
fn guides_folder(directory: &Path) -> Result<std::path::PathBuf> {
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../modules/guides");
    let folder = directory.join("guides");
    for sub in ["text", "tiles"] {
        fs::create_dir_all(folder.join(sub))?;
        for entry in fs::read_dir(source.join(sub))? {
            let entry = entry?;
            fs::copy(entry.path(), folder.join(sub).join(entry.file_name()))?;
        }
    }
    for file in ["module.toml", "guides.c", "test.c"] {
        fs::copy(source.join(file), folder.join(file))?;
    }
    Ok(folder)
}

/// Fn on the row of one page value steps another setting (ABI 2.5). The
/// value is a row other than Off, and the setting is another one with at
/// least two values.
#[test]
fn fn_cycle_names_a_page_value_and_another_setting() -> Result<()> {
    let directory = tempfile::tempdir()?;
    let folder = guides_folder(directory.path())?;
    let path = folder.join("module.toml");
    let original = fs::read_to_string(&path)?;
    let (_, code, _) = module::generate(&folder)?;
    assert!(code.contains(".fn_value = 6, .fn_setting = 4}"));
    let line = "fn_cycle = { value = 6, setting = \"SPIRAL\" }";
    for (replacement, error) in [
        (
            "fn_cycle = { value = 0, setting = \"SPIRAL\" }",
            "other than Off",
        ),
        (
            "fn_cycle = { value = 8, setting = \"SPIRAL\" }",
            "other than Off",
        ),
        (
            "fn_cycle = { value = 6, setting = \"STYLE\" }",
            "other than the page setting",
        ),
        (
            "fn_cycle = { value = 6, setting = \"NONE\" }",
            "has no setting NONE",
        ),
    ] {
        fs::write(&path, original.replace(line, replacement))?;
        let message = module::generate(&folder).unwrap_err().to_string();
        assert!(message.contains(error), "{message}");
    }
    fs::write(
        &path,
        original.replace(
            "key = \"SPIRAL\"\nvalues = 4\ndefault = 2",
            "key = \"SPIRAL\"\nvalues = 1",
        ),
    )?;
    assert!(module::generate(&folder)
        .unwrap_err()
        .to_string()
        .contains("at least 2 values"));
    Ok(())
}

/// Each setting that a recipe holds (`grkit_core::recipes::SETTINGS`) is a
/// setting of its module, or a capability that its module uses, with the
/// values of the setting. A setting of a module is color-only as its manifest
/// says, so a recipe on GR IV Monochrome leaves out what its rows leave out.
#[test]
fn recipe_settings_are_those_of_their_modules() -> Result<()> {
    use grkit_core::capabilities::CAPABILITIES;
    use grkit_core::recipes::SETTINGS;
    let modules = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../modules");
    let mut found = 0;
    for entry in fs::read_dir(&modules)? {
        let path = entry?.path().join("module.toml");
        if !path.exists() {
            continue;
        }
        let manifest: module::Manifest = toml::from_str(&fs::read_to_string(&path)?)?;
        for (index, setting) in SETTINGS
            .iter()
            .enumerate()
            .filter(|(_, setting)| setting.module == manifest.id)
        {
            let name = setting.name();
            // It holds more values of another, or tells them apart, which
            // counts them.
            if let Some(of) = setting
                .more_of
                .map(|more| more.of)
                .or(setting.refines.map(|refine| refine.of))
            {
                assert_eq!(SETTINGS[of].name(), name);
                found += 1;
                continue;
            }
            if let Some(capability) = CAPABILITIES.iter().find(|c| c.name() == setting.key) {
                assert!(manifest.uses.contains(&name), "{} uses {name}", manifest.id);
                assert_eq!(u32::from(setting.values), capability.values, "{name}");
                assert!(!setting.color_only, "{name}");
            } else {
                let own = manifest
                    .settings
                    .iter()
                    .find(|own| own.key == setting.key)
                    .unwrap_or_else(|| panic!("{} has no setting {name}", manifest.id));
                assert_eq!(grkit_core::recipes::all_values(index), own.values, "{name}");
                assert_eq!(setting.color_only, own.color_only, "{name}");
            }
            found += 1;
        }
    }
    assert_eq!(found, SETTINGS.len());
    Ok(())
}
