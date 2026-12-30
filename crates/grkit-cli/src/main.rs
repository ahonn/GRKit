//! Native command-line adapter. Formats and package rules live in grkit-core.

mod storage;

use anyhow::{ensure, Context, Result};
use clap::{Parser, Subcommand};
use grkit_core::{
    card,
    cover::{Cover, Scheme},
    cube::Encoding,
    effects, fit,
    language::Language,
    packaging, release, release_index, site, Files,
};
use serde_json::{json, Value};
use std::{collections::BTreeMap, path::PathBuf};

/// Room for a 256-point 3D table written with generous precision.
const MAX_LUT_SIZE: usize = 1024 * 1024 * 1024;

#[derive(Parser)]
#[command(
    name = "grkit",
    version,
    about = "Build GRKit runtimes, modules, and SD effects"
)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Check the local ARM toolchain.
    Doctor {
        #[arg(long, default_value = "clang")]
        clang: String,
        #[arg(long, default_value = "ld.lld")]
        lld: String,
    },
    /// Build the production runtime from official firmware.
    Build {
        #[arg(long, value_parser = clap::builder::PossibleValuesParser::new(grkit_build::target::names()))]
        target: String,
        #[arg(long)]
        firmware: PathBuf,
        #[arg(long)]
        out: PathBuf,
        #[arg(long, default_value = "clang")]
        clang: String,
        #[arg(long, default_value = "ld.lld")]
        lld: String,
        /// SERVE.BIN of the runtime: the service on the camera's Linux, which
        /// `cargo build -p grkit-serve --profile serve --target
        /// armv7-unknown-linux-musleabi` makes. Without it, the runtime has
        /// no service.
        #[arg(long)]
        serve: Option<PathBuf>,
        /// WIRELESS.BIN of the runtime: the program of the Wireless Transfer module,
        /// which builds as SERVE.BIN does, from `grkit-wireless`.
        #[arg(long, requires = "serve", requires = "supplicant")]
        wireless: Option<PathBuf>,
        /// WPASUP of the runtime, which .github/scripts/build-supplicant.sh
        /// makes for WIRELESS.BIN.
        #[arg(long, requires = "wireless")]
        supplicant: Option<PathBuf>,
    },
    /// Build a module file (.GRM) from C sources that include runtime/sdk/grkit.h.
    Module {
        #[command(subcommand)]
        command: ModuleCommand,
    },
    /// Port the firmware addresses of a runtime build to another build of the
    /// firmware, such as a new version (docs/architecture.md, Porting).
    Port {
        /// The runtime build to port.
        #[arg(long, value_parser = clap::builder::PossibleValuesParser::new(grkit_build::target::names()))]
        target: String,
        /// The official firmware of the runtime build.
        #[arg(long)]
        firmware: PathBuf,
        /// The official firmware of the other build.
        #[arg(long, required_unless_present = "to_rtos", conflicts_with = "to_rtos")]
        to: Option<PathBuf>,
        /// The RTOS image of the other build, such as a GRDUMP capture.
        #[arg(long)]
        to_rtos: Option<PathBuf>,
        /// The search range on each side of an address, in bytes, such as
        /// 0x80000.
        #[arg(long, default_value_t = grkit_build::port::RADIUS, value_parser = parse_u32)]
        radius: u32,
        /// A runtime build of the other firmware to compare the port with.
        #[arg(long, value_parser = clap::builder::PossibleValuesParser::new(grkit_build::target::names()))]
        check: Option<String>,
        /// A new directory for report.json, the draft build header (header.h),
        /// and the draft target module (target.rs).
        #[arg(long)]
        out: Option<PathBuf>,
    },
    /// Compile effect definitions.
    Effects {
        #[command(subcommand)]
        command: EffectsCommand,
    },
    /// Make the fast-boot firmware from an official firmware update file
    /// (docs/fastboot.md).
    Firmware {
        #[command(subcommand)]
        command: FirmwareCommand,
    },
    /// Package verified local runtimes and effects.
    Package {
        /// The runtime build of each firmware build of the camera, in release
        /// order (`grkit cameras`). Repeat it for a camera with several builds.
        #[arg(long, required = true)]
        build: Vec<PathBuf>,
        /// Compiled effects. They need the Film Look module. The package
        /// leaves out a native look that the camera cannot use.
        #[arg(long)]
        effects: Option<PathBuf>,
        /// A module file (.GRM) that the package installs. Repeat it for each
        /// module. `grkit module build` makes the files of the official
        /// modules in `modules/`.
        #[arg(long = "module", required = true)]
        modules: Vec<PathBuf>,
        /// The camera that the package enables SD scripts on.
        #[arg(long, default_value = "gr3", value_parser = grkit_core::camera::CAMERAS.map(|camera| camera.id))]
        camera: String,
        /// The language of the installation guide.
        #[arg(long, default_value = "en", value_parser = Language::ALL.map(Language::code))]
        language: String,
        /// The PDF of the installation guide for the camera, in the language of
        /// `--language`. `grkit guides` writes its source.
        #[arg(long)]
        guide: PathBuf,
        /// Package one `--build` for a camera that runs more builds, as a
        /// local build for one firmware. The package installs only on that
        /// firmware.
        #[arg(long)]
        single_build: bool,
        /// The folder of the signed statement of the release for the camera
        /// (`grkit sign`). The service on the camera installs a package over
        /// Wi-Fi only with it.
        #[arg(long)]
        release: Option<PathBuf>,
        #[arg(long)]
        out: PathBuf,
    },
    /// Write a new signing key for the releases: the 32-byte seed as
    /// hexadecimal digits, readable only by the owner. Prints its public key.
    Key {
        #[arg(long)]
        out: PathBuf,
    },
    /// Sign the release for a camera: write RELEASE.JSON, the SHA-256 of each
    /// runtime file of its package and of each official module, and
    /// RELEASE.SIG to OUT. The key is the hexadecimal seed in the environment
    /// variable GRKIT_SIGNING_KEY.
    Sign {
        /// The runtime build of each firmware build of the camera, in release
        /// order, as for `grkit package`.
        #[arg(long, required = true)]
        build: Vec<PathBuf>,
        /// Each official module file (.GRM) of the release.
        #[arg(long = "module", required = true)]
        modules: Vec<PathBuf>,
        /// Compiled official GRFs whose identity the release signs.
        #[arg(long)]
        effects: Option<PathBuf>,
        /// The effect definitions of --effects (`grkit effects build --source`). The
        /// release signs the cover of each definition whose icon is the icon of its GRF.
        #[arg(long, requires = "effects")]
        source: Option<PathBuf>,
        #[arg(long, value_parser = grkit_core::camera::CAMERAS.map(|camera| camera.id))]
        camera: String,
        #[arg(long)]
        out: PathBuf,
    },
    /// Write the Typst source of each installation guide to
    /// OUT/<camera>/<language>/guide.typ, next to the images that it shows.
    Guides {
        #[arg(long)]
        out: PathBuf,
    },
    /// Write a recipe library (RECIPES.BIN, which a package holds as
    /// SCRIPT/GRKIT/RECIPES.BIN) from a JSON array of recipes, or with
    /// --decode, print the recipes of a RECIPES.BIN as JSON.
    Recipes {
        input: PathBuf,
        #[arg(long, conflicts_with = "decode")]
        out: Option<PathBuf>,
        #[arg(long)]
        decode: bool,
    },
    /// Check package layout, profiles and checksums.
    Verify {
        archive: PathBuf,
        /// Accept a package from `grkit package --single-build`. Without this
        /// option, a package must hold each build of its camera.
        #[arg(long)]
        single_build: bool,
    },
    /// List the cameras, the firmware releases that each runs, and the runtime
    /// build for each release.
    Cameras,
    /// List the runtime builds and the camera packages of a release, with the
    /// firmware download of each build. The release workflow builds from it.
    ReleasePlan,
    /// Write the ZIP that turns SD scripts off on a camera: its ModeSet file
    /// with the disable command and DEVELOP.MOD.
    ScriptsOff {
        #[arg(long, value_parser = grkit_core::camera::CAMERAS.map(|camera| camera.id))]
        camera: String,
        #[arg(long)]
        out: PathBuf,
    },
    /// Write the ZIP of the firmware dump tool, which copies the running RTOS
    /// image of a camera to its SD card. One ZIP serves each camera.
    Dump {
        #[arg(long)]
        out: PathBuf,
        #[arg(long, default_value = "clang")]
        clang: String,
        #[arg(long, default_value = "ld.lld")]
        lld: String,
    },
    /// Write a verified runtime build into a static site directory. The site
    /// must not have a runtime for the same target yet.
    Site {
        #[arg(long)]
        build: PathBuf,
        #[arg(long)]
        out: PathBuf,
    },
    /// Write the release index of a site: the GRKit version, each signed
    /// camera, and the SHA-256 and size of every file a phone may download.
    ReleaseIndex {
        #[arg(long)]
        site: PathBuf,
        #[arg(long)]
        out: PathBuf,
        /// Release notes: a JSON list of `{"version", "body"}`, each body in
        /// Markdown, as GitHub releases hold them. The index keeps the bullet
        /// items as plain text.
        #[arg(long)]
        notes: Option<PathBuf>,
        /// The descriptions of the recipe presets: a JSON object of language
        /// codes, each an object of preset IDs and their text. The index
        /// holds each preset of the site, with these descriptions.
        #[arg(long)]
        preset_text: Option<PathBuf>,
        /// The `modules/` source folder, for the titles, descriptions and
        /// tiles of the official modules, which a phone shows before a camera
        /// has them.
        #[arg(long)]
        module_text: Option<PathBuf>,
    },
    /// Write a release index with other release notes: the index given, with
    /// the notes of `--notes` (as for `release-index`) in place of its own.
    ReleaseNotes {
        #[arg(long)]
        index: PathBuf,
        #[arg(long)]
        notes: PathBuf,
        #[arg(long)]
        out: PathBuf,
    },
}

#[derive(Subcommand)]
enum ModuleCommand {
    /// Write a new module folder: a working module with one setting, a menu
    /// page, a layer, its text, its tiles, and a host test.
    New {
        /// The module ID: 1 to 8 characters A-Z, 0-9, or _.
        #[arg(long)]
        id: String,
        /// The new folder.
        #[arg(long)]
        out: PathBuf,
    },
    /// Build a module from a folder with module.toml, or a module whose C
    /// sources define its descriptor (GRKIT_MODULE) with --id and --source.
    Build {
        /// A module folder with module.toml.
        #[arg(long, conflicts_with_all = ["id", "sources"], required_unless_present = "id")]
        dir: Option<PathBuf>,
        /// The module ID: 1 to 8 characters A-Z, 0-9, or _. The file is <ID>.GRM.
        #[arg(long, requires = "sources")]
        id: Option<String>,
        #[arg(long, default_value_t = 1)]
        version: u32,
        /// A C source file of the module. Repeat it for each file.
        #[arg(long = "source")]
        sources: Vec<PathBuf>,
        /// The module file to write.
        #[arg(long)]
        out: PathBuf,
        /// A new directory for the objects. The default is next to the output.
        #[arg(long)]
        objects: Option<PathBuf>,
        #[arg(long, default_value = "clang")]
        clang: String,
        #[arg(long, default_value = "ld.lld")]
        lld: String,
    },
    /// Run the host test of a module folder: its test.c, with the harness of
    /// runtime/sdk/grkit_test.h.
    Test {
        /// A module folder with module.toml and test.c.
        #[arg(long)]
        dir: PathBuf,
        /// A new directory for the build. The default is a temporary one.
        #[arg(long)]
        objects: Option<PathBuf>,
        /// The host C compiler.
        #[arg(long, default_value = "cc")]
        cc: String,
    },
}

#[derive(Subcommand)]
enum FirmwareCommand {
    /// Write the fast-boot update file of an official update file, such as
    /// fwdc239b.bin of GR III 2.10, or of the official ZIP that holds it. The
    /// command refuses any other file.
    Patch {
        #[arg(long)]
        firmware: PathBuf,
        /// A new file, with the name of the official file for the camera.
        #[arg(long)]
        out: PathBuf,
    },
}

#[derive(Subcommand)]
enum EffectsCommand {
    Build {
        #[arg(long)]
        source: PathBuf,
        #[arg(long)]
        out: PathBuf,
    },
    /// Write effects, preview tables, and their catalog into a new site directory.
    Publish {
        #[arg(long)]
        source: PathBuf,
        /// The runtime target whose catalog this is.
        #[arg(long, default_value = site::PREVIEW_TARGET)]
        target: String,
        /// The official firmware of the target, the source of the Standard base gamma.
        #[arg(long)]
        firmware: PathBuf,
        #[arg(long)]
        out: PathBuf,
    },
    /// Write an identity HALD image, to turn an editor preset into a LUT for `import`.
    ///
    /// 1. Write the image, for example with `--level 12`.
    /// 2. Open it in Lightroom or another editor as an ordinary image, not a raw file.
    /// 3. Apply the preset or profile. Turn off grain, sharpening, clarity, texture, dehaze,
    ///    vignette, lens corrections, and noise reduction: they act on neighbouring pixels,
    ///    not on colors, and corrupt the table.
    /// 4. Export at full size in sRGB, as 16-bit TIFF or PNG, without resizing or
    ///    output sharpening.
    /// 5. Import the export with `grkit effects import --lut <file> --input standard`.
    #[command(verbatim_doc_comment)]
    Hald {
        /// The HALD level, 2 to 16. Level L gives an L^3 x L^3 image of L^2 points per axis.
        #[arg(long, default_value_t = 12)]
        level: usize,
        #[arg(long)]
        out: PathBuf,
    },
    /// Read native looks from your camera firmware into new effect definitions at
    /// OUT/ID/effect.json: the Cinema and Monochrome looks from an official GR IV zip or its
    /// fwdc248b.bin (1.11, 1.20, or 1.21), or GR II Positive (for GR III and for GR IV) from the official GR II zip or its
    /// rg2_v003.frm (3.00). GRKit ships none of this data.
    Native {
        #[arg(long)]
        firmware: PathBuf,
        #[arg(long)]
        out: PathBuf,
    },
    /// Convert a display-referred .cube or .cub LUT for GR IV Monochrome live view and JPEGs.
    MonoLut {
        #[arg(long)]
        lut: PathBuf,
        /// The camera label, up to 16 printable ASCII characters. Defaults to TITLE or the stem.
        #[arg(long)]
        name: Option<String>,
        /// The effect ID: lowercase letters, digits, and hyphens. Recipes name an effect
        /// by its ID, so an updated LUT keeps it.
        #[arg(long)]
        id: String,
        /// The effect directory, for example GRKIT/EFFECTS on the SD card.
        #[arg(long)]
        out: PathBuf,
    },
    /// Fit a .cube LUT, a LUT image (PNG or TIFF), or a Lightroom / Camera Raw .xmp preset
    /// into a new effect definition at OUT/ID/effect.json.
    Import {
        /// A .cube LUT, a LUT image (PNG or TIFF), or a Lightroom / Camera Raw .xmp preset.
        #[arg(long, visible_alias = "cube")]
        lut: PathBuf,
        /// Official GR III 2.10 firmware, the source of the Standard base gamma.
        #[arg(long)]
        firmware: PathBuf,
        /// What the LUT expects: standard for a GR JPEG in Standard, srgb for sRGB-encoded
        /// scene light without a tone curve, or a log encoding. auto guesses it from the LUT
        /// data (`fit::guess_input`): Standard or a log encoding, never srgb or linear.
        #[arg(long, default_value = "auto", value_parser = input_names())]
        input: String,
        /// Exposure offset in EV, applied to scene-linear light before the LUT.
        #[arg(long, default_value_t = 0.0, allow_negative_numbers = true)]
        exposure: f64,
        /// Fit no post-curve matrix.
        #[arg(long)]
        no_post: bool,
        /// For an XMP preset: skip the Standard→reference tone bridge (keep the preset on
        /// the camera Standard rendering as-is).
        #[arg(long)]
        no_base_bridge: bool,
        #[arg(long)]
        id: String,
        #[arg(long)]
        name: String,
        #[arg(long)]
        label: String,
        #[arg(long, value_parser = ["film", "filter", "plain"])]
        shape: String,
        #[arg(long)]
        out: PathBuf,
        /// An import library (IMPORTS.BIN) to put the effect and its cover in. It is
        /// created when it does not exist.
        #[arg(long)]
        library: Option<PathBuf>,
    },
}

/// `auto`, then the name of each input encoding of a LUT.
fn input_names() -> clap::builder::PossibleValuesParser {
    clap::builder::PossibleValuesParser::new(
        std::iter::once("auto").chain(Encoding::ALL.map(Encoding::name)),
    )
}

/// A number in decimal or with a 0x prefix.
fn parse_u32(text: &str) -> Result<u32, std::num::ParseIntError> {
    match text.strip_prefix("0x") {
        Some(hex) => u32::from_str_radix(hex, 16),
        None => text.parse(),
    }
}

fn run(command: Command) -> Result<Value> {
    match command {
        Command::Doctor { clang, lld } => {
            let tools = grkit_build::Toolchain::discover(&clang, &lld)?;
            Ok(json!({"toolchain": tools.manifest(), "grkit_version": env!("CARGO_PKG_VERSION")}))
        }
        Command::Build {
            target,
            firmware,
            out,
            clang,
            lld,
            serve,
            wireless,
            supplicant,
        } => {
            let target = grkit_build::target::find(&target)?;
            let programs: Vec<_> = [
                (card::SERVE_FILE, &serve),
                (card::WIRELESS_FILE, &wireless),
                (card::SUPPLICANT_FILE, &supplicant),
            ]
            .into_iter()
            .filter_map(|(name, path)| Some((name, path.as_deref()?)))
            .collect();
            let result =
                grkit_build::build_runtime(target, &firmware, &out, &clang, &lld, &programs)?;
            Ok(
                json!({"output": result.output, "target": result.manifest["target"], "files": result.files.len()}),
            )
        }
        Command::Module {
            command:
                ModuleCommand::Build {
                    dir,
                    id,
                    version,
                    sources,
                    out,
                    objects,
                    clang,
                    lld,
                },
        } => {
            storage::validate_output(&out)?;
            let objects = objects.unwrap_or_else(|| out.with_extension("objects"));
            let mut found = json!({});
            let (id, bytes) = match (dir, id) {
                (Some(dir), _) => {
                    let built = grkit_build::build_module_manifest(&dir, &objects, &clang, &lld)?;
                    found = json!({
                        "abi": format!("{}.{}", built.abi >> 16, built.abi & 0xffff),
                        "stack": {"bytes": built.stack.bytes, "calls": built.stack.chain},
                    });
                    (built.id, built.bytes)
                }
                (None, Some(id)) => {
                    let bytes =
                        grkit_build::build_module(&id, version, &sources, &objects, &clang, &lld)?;
                    (id, bytes)
                }
                (None, None) => anyhow::bail!("Give --dir, or --id and --source"),
            };
            std::fs::write(&out, &bytes)?;
            // The installer loads a module only from <ID>.GRM.
            let card_name = format!("{id}.GRM");
            let named = out
                .file_name()
                .and_then(|name| name.to_str())
                .is_some_and(|name| name.eq_ignore_ascii_case(&card_name));
            if !named {
                eprintln!(
                    "Name the file {card_name} on the card: GRKit loads a module only from its ID."
                );
            }
            let mut result =
                json!({"output": out, "id": id, "bytes": bytes.len(), "card_name": card_name});
            if let (Some(result), Some(found)) = (result.as_object_mut(), found.as_object_mut()) {
                result.append(found);
            }
            Ok(result)
        }
        Command::Module {
            command: ModuleCommand::New { id, out },
        } => {
            storage::validate_output(&out)?;
            let files = grkit_core::grm::template(&id)?;
            for (name, bytes) in &files {
                let path = out.join(name);
                std::fs::create_dir_all(path.parent().unwrap_or(&out))?;
                std::fs::write(&path, bytes)?;
            }
            Ok(json!({"output": out, "id": id, "files": files.len()}))
        }
        Command::Module {
            command: ModuleCommand::Test { dir, objects, cc },
        } => {
            let temporary = tempfile::tempdir()?;
            let objects = objects.unwrap_or_else(|| temporary.path().join("build"));
            // A module without sources has no test: its manifest is checked.
            let test = if grkit_build::test_module_manifest(&dir, &objects, &cc)? {
                "passed"
            } else {
                "manifest checked"
            };
            Ok(json!({"module": dir, "test": test}))
        }
        Command::Port {
            target,
            firmware,
            to,
            to_rtos,
            radius,
            check,
            out,
        } => {
            let target = grkit_build::target::find(&target)?;
            if let Some(out) = &out {
                storage::validate_output(out)?;
            }
            let base = grkit_build::verify_firmware(&firmware, target)?;
            let other = match (to, to_rtos) {
                (Some(path), _) => {
                    let decoded = grkit_build::firmware::decode(
                        &std::fs::read(&path)
                            .with_context(|| format!("Read {}", path.display()))?,
                    )?;
                    grkit_build::firmware::rtos_section(&decoded)?.to_vec()
                }
                (None, Some(path)) => {
                    std::fs::read(&path).with_context(|| format!("Read {}", path.display()))?
                }
                (None, None) => anyhow::bail!("Give --to or --to-rtos"),
            };
            let port = grkit_build::port::port(&base, &other, radius)?;
            let check = check
                .map(|name| grkit_build::port::check(&port, grkit_build::target::find(&name)?))
                .transpose()?;
            if let Some(out) = &out {
                let files: Files = [
                    ("report.json", serde_json::to_vec_pretty(&port.report())?),
                    ("header.h", port.draft_header()?.into_bytes()),
                    ("target.rs", port.draft_target()?.into_bytes()),
                ]
                .into_iter()
                .map(|(name, bytes)| (name.to_string(), bytes))
                .collect();
                storage::write_directory(out, &files)?;
            }
            let unported: Vec<Value> = port
                .unported()
                .map(|ported| {
                    json!({"name": ported.address.name, "base": format!("{:#x}", ported.address.address),
                        "error": ported.port.as_ref().err()})
                })
                .collect();
            Ok(json!({
                "target": target.name,
                "addresses": port.addresses.len(),
                "ported": port.addresses.len() - unported.len(),
                "unported": unported,
                "largest_move": format!("{:#x}", port.largest_move()),
                "relocatable": port.relocatable,
                "check": check,
                "output": out,
            }))
        }
        Command::Effects {
            command: EffectsCommand::Hald { level, out },
        } => {
            let png = grkit_core::lut_image::identity_png(level)?;
            storage::write_new(&out, &png)?;
            Ok(json!({"output": out, "level": level, "side": level.pow(3)}))
        }
        Command::Effects {
            command: EffectsCommand::MonoLut { lut, name, id, out },
        } => {
            ensure!(
                lut.extension()
                    .and_then(|ext| ext.to_str())
                    .is_some_and(
                        |ext| ext.eq_ignore_ascii_case("cube") || ext.eq_ignore_ascii_case("cub")
                    ),
                "Expected a .cube or .cub LUT"
            );
            // Bound the file read before the shared parser allocates its table.
            let cube =
                grkit_core::cube::Cube::parse(&storage::read_bounded(&lut, 16 * 1024 * 1024)?)?;
            let name = name
                .as_deref()
                .or(cube.title.as_deref())
                .or_else(|| lut.file_stem().and_then(|stem| stem.to_str()))
                .context("Expected a LUT label")?;
            let effect = effects::mono_lut(&cube, &id, name.trim())?;
            let icon = effects::icon_pixels(&json!({"label": "LUT", "shape": "plain"}))?;
            let output = out.join(effects::filename(&effect.id)?);
            storage::write_new(&output, &effect.encode(&icon)?)?;
            Ok(json!({"output": output, "effect_id": effect.id, "name": effect.name}))
        }
        Command::Effects {
            command: EffectsCommand::Build { source, out },
        } => {
            let compiled = storage::compile_directory(&source)?;
            storage::validate_output(&out)?;
            storage::write_directory(&out, &compiled)?;
            Ok(json!({"output": out, "effects": compiled.len()}))
        }
        Command::Effects {
            command:
                EffectsCommand::Publish {
                    source,
                    target,
                    firmware,
                    out,
                },
        } => {
            let target = grkit_build::target::find(&target)?;
            let definitions = storage::read_definitions(&source)?;
            storage::validate_output(&out)?;
            let image = grkit_build::verify_firmware(&firmware, target)?;
            let base_gamma = grkit_build::firmware::standard_base_gamma(&image)?;
            let files = site::publish_effects(&definitions, &base_gamma, target.name)?;
            storage::write_directory(&out, &files)?;
            Ok(json!({"output": out, "target": target.name, "effects": definitions.len()}))
        }
        Command::Effects {
            command: EffectsCommand::Native { firmware, out },
        } => {
            let bytes = storage::read_bounded(&firmware, grkit_core::gr4_looks::MAX_FILE_SIZE)?;
            let (version, definitions) = if grkit_core::gr2_looks::detect(&bytes) {
                let image = grkit_core::gr2_looks::Image::read(&bytes)?;
                (image.version(), image.definitions()?)
            } else {
                let image = grkit_core::gr4_looks::Image::read(&bytes)?;
                (image.source.version, image.definitions()?)
            };
            let ids: Vec<String> = definitions
                .iter()
                .map(|d| d["effect_id"].as_str().unwrap_or_default().to_owned())
                .collect();
            for id in &ids {
                storage::validate_output(&out.join(id))?;
            }
            for (id, definition) in ids.iter().zip(&definitions) {
                effects::compile_definition(definition)?;
                let text = serde_json::to_string_pretty(definition)? + "\n";
                storage::write_directory(
                    &out.join(id),
                    &Files::from([("effect.json".to_owned(), text.into_bytes())]),
                )?;
            }
            Ok(json!({"output": out, "version": version, "effects": ids}))
        }
        Command::Effects {
            command:
                EffectsCommand::Import {
                    lut,
                    firmware,
                    input,
                    exposure,
                    no_post,
                    no_base_bridge,
                    id,
                    name,
                    label,
                    shape,
                    out,
                    library,
                },
        } => {
            ensure!(effects::valid_id(&id), "Invalid effect ID");
            let output = out.join(&id);
            storage::validate_output(&output)?;
            let mut imports = library.as_deref().map(storage::read_imports).transpose()?;
            let target = grkit_build::target::find(site::PREVIEW_TARGET)?;
            let image = grkit_build::verify_firmware(&firmware, target)?;
            let base_gamma = grkit_build::firmware::standard_base_gamma(&image)?;
            let bytes = storage::read_bounded(&lut, MAX_LUT_SIZE)?;
            let input = if input == "auto" {
                None
            } else {
                Some(input.parse()?)
            };
            // A label tile. The site import also makes film covers (`effects::icon_pixels`).
            let icon = json!({"label": label, "shape": shape});
            let request = fit::Import {
                effect_id: &id,
                name: &name,
                icon: &icon,
                source: lut
                    .file_name()
                    .and_then(|name| name.to_str())
                    .context("Expected a UTF-8 LUT filename")?,
                input,
                exposure,
                options: fit::Options {
                    post: !no_post,
                    base_bridge: !no_base_bridge,
                    ..fit::Options::default()
                },
            };
            let imported = fit::import(&bytes, &base_gamma, &request)?;
            let mut warnings = imported.warnings;
            warnings.extend(fit::grade_warning(&imported.fit));
            let mut definition = effects::parse_json(imported.text.as_bytes())?;
            if let Some(imports) = &mut imports {
                let effect = effects::compile_definition(&definition)?;
                let cover = Cover::from_json(&icon)?;
                grkit_core::imports::upsert(imports, effect, &cover, false)?;
            }
            let errors = definition["attribution"]["fit"].take();
            storage::write_directory(
                &output,
                &Files::from([("effect.json".to_owned(), imported.text.into_bytes())]),
            )?;
            if let (Some(path), Some(imports)) = (&library, &imports) {
                storage::replace(path, &grkit_core::imports::encode(imports)?)?;
            }
            let mut result = json!({
                "output": output,
                "effect_id": id,
                "fit": errors,
                "post_matrix": imported.fit.post_matrix.is_some(),
                "monochrome": imported.fit.monochrome,
                "toned": imported.fit.toned,
                "warnings": warnings,
            });
            if let Some(path) = library {
                result["library"] = json!(path);
            }
            if let Some(hints) = imported.hints.as_ref().filter(|hints| !hints.is_empty()) {
                result["hints"] = serde_json::to_value(hints)?;
            }
            Ok(result)
        }
        Command::Package {
            build,
            effects,
            modules,
            camera,
            language,
            guide,
            single_build,
            release,
            out,
        } => {
            let runtimes = build
                .iter()
                .map(|build| storage::load_build(build))
                .collect::<Result<Vec<_>>>()?;
            let camera = grkit_core::camera::find(&camera)?;
            let language = Language::parse(&language)?;
            let pdf = storage::read_bounded(&guide, packaging::MAX_FILE_SIZE)?;
            let modules = modules
                .iter()
                .map(|path| storage::read_bounded(path, packaging::MAX_FILE_SIZE))
                .collect::<Result<Vec<_>>>()?;
            let release = release
                .map(|folder| -> Result<_> {
                    Ok((
                        storage::read_bounded(&folder.join(release::STATEMENT_ENTRY), 1024 * 1024)?,
                        storage::read_bounded(&folder.join(release::SIGNATURE_ENTRY), 1024)?,
                    ))
                })
                .transpose()?;
            // The built-in Looks of a package start with the default covers of the site: the
            // film box colors for the color Looks, and gray for B&W.
            let statement = release
                .as_ref()
                .map(|(statement, _)| release::Statement::parse(statement))
                .transpose()?;
            let effects = match effects {
                Some(directory) => {
                    // A directory can hold the native looks of each camera
                    // (`grkit effects native`), so the package leaves out the others.
                    storage::read_effects_with(
                        &directory,
                        |id| camera.uses_effect(id),
                        |blob| match &statement {
                            Some(statement) => default_cover(&statement.official_covers, blob),
                            None => Ok(blob),
                        },
                    )?
                }
                None => packaging::EffectSet::default(),
            };
            let package = packaging::assemble_with(
                &runtimes,
                &effects,
                &modules,
                camera,
                &packaging::Guide {
                    language,
                    pdf: &pdf,
                },
                packaging::Extras {
                    single_build,
                    release: release
                        .as_ref()
                        .map(|(statement, signature)| (statement.as_slice(), signature.as_slice())),
                    ..packaging::Extras::default()
                },
            )?;
            storage::write_new(&out, &package.bytes)?;
            let contents = package.contents;
            Ok(
                json!({"path": out, "sha256": packaging::sha256(&package.bytes),
                "camera": contents.camera.id, "entries": contents.entries,
                "modules": contents.modules, "language": contents.language.code(),
                "signed": signed(&package.bytes)?}),
            )
        }
        Command::Key { out } => {
            let mut seed = [0u8; 32];
            std::fs::File::open("/dev/urandom")
                .and_then(|mut random| std::io::Read::read_exact(&mut random, &mut seed))
                .context("Read random bytes for the key")?;
            let seed = hex::encode(seed);
            let key = release::SigningKey::from_hex(&seed)?;
            storage::write_secret(&out, format!("{seed}\n").as_bytes())?;
            Ok(json!({"path": out, "public_key": hex::encode(key.public_key())}))
        }
        Command::Sign {
            build,
            modules,
            effects,
            source,
            camera,
            out,
        } => {
            let key = release::SigningKey::from_hex(
                &std::env::var("GRKIT_SIGNING_KEY")
                    .context("Set GRKIT_SIGNING_KEY to the signing key")?,
            )?;
            let runtimes = build
                .iter()
                .map(|build| storage::load_build(build))
                .collect::<Result<Vec<_>>>()?;
            let modules = modules
                .iter()
                .map(|path| storage::read_bounded(path, packaging::MAX_FILE_SIZE))
                .collect::<Result<Vec<_>>>()?;
            let camera = grkit_core::camera::find(&camera)?;
            let mut statement = release::Statement::of_release(&runtimes, &modules, camera)?;
            if let Some(directory) = effects {
                let definitions = match source {
                    Some(source) => storage::read_definitions(&source)?,
                    None => Vec::new(),
                };
                statement.add_official_looks(&storage::read_effects(&directory)?, &definitions)?;
            }
            let bytes = statement.to_bytes()?;
            let signature = key.sign(&bytes);
            let mut tree = Files::from([
                (release::STATEMENT_ENTRY.to_owned(), bytes),
                (release::SIGNATURE_ENTRY.to_owned(), signature),
            ]);
            // The phone builds an update from these files and the statement.
            for (path, file) in release::package_runtime_files(&runtimes, camera)? {
                tree.insert(format!("{}/{path}", release::PACKAGE_FOLDER), file);
            }
            storage::write_directory(&out, &tree)?;
            Ok(
                json!({"path": out, "camera": camera.id, "version": statement.version,
                "runtime": statement.runtime.len(), "modules": statement.modules.len(),
                "looks": statement.official_looks.len(), "covers": statement.official_covers.len(),
                "public_key": hex::encode(key.public_key()),
                "official": release::OFFICIAL_KEYS.contains(&key.public_key())}),
            )
        }
        Command::Guides { out } => {
            storage::validate_output(&out)?;
            let mut tree = Files::new();
            for camera in grkit_core::camera::CAMERAS {
                for language in Language::ALL {
                    for (name, bytes) in grkit_core::guide::source(camera, language)? {
                        tree.insert(format!("{}/{}/{name}", camera.id, language.code()), bytes);
                    }
                }
            }
            storage::write_directory(&out, &tree)?;
            Ok(
                json!({"output": out, "guides": grkit_core::camera::CAMERAS.len() * Language::ALL.len()}),
            )
        }
        Command::Cameras => Ok(
            json!({"cameras": grkit_core::camera::CAMERAS.map(|camera| json!({
                "id": camera.id, "name": camera.name, "hdf": camera.hdf, "modeset": camera.modeset,
                "releases": camera.releases.iter().map(|release| json!({
                    "firmware": release.firmware, "target": release.target,
                })).collect::<Vec<_>>(),
            }))}),
        ),
        Command::ReleasePlan => {
            let runtimes: Vec<Value> = grkit_build::target::TARGETS
                .iter()
                .map(|target| {
                    // The runtime has the programs of the Wireless Transfer module.
                    let wireless = grkit_core::camera::CAMERAS
                        .iter()
                        .any(|camera| camera.joins_wifi && camera.runs(target.name));
                    json!({"target": target.name, "wireless": wireless, "zip": target.download.zip,
                        "zip_sha256": target.download.zip_sha256, "file": target.download.file,
                        "official": target.download.source == grkit_build::target::Source::Ricoh})
                })
                .collect();
            // Each camera has one package with the runtime of each of its builds.
            let mut packages = Vec::new();
            for camera in grkit_core::camera::CAMERAS {
                let targets = camera.targets();
                for target in &targets {
                    grkit_build::target::find(target)?;
                }
                packages.push(json!({"camera": camera.id, "targets": targets, "name": camera.id}));
            }
            Ok(json!({"runtimes": runtimes, "packages": packages}))
        }
        Command::Recipes { input, out, decode } => {
            let bytes = storage::read_bounded(&input, 1024 * 1024)?;
            if decode {
                return Ok(serde_json::to_value(grkit_core::recipes::decode(&bytes)?)?);
            }
            let library: Vec<grkit_core::recipes::Recipe> = serde_json::from_slice(&bytes)?;
            let file = grkit_core::recipes::encode(&library)?;
            let out = out.context("Give --out for the RECIPES.BIN to write")?;
            std::fs::write(&out, &file)
                .with_context(|| format!("Could not write {}", out.display()))?;
            Ok(json!({"output": out, "recipes": library.len(), "bytes": file.len()}))
        }
        Command::Verify {
            archive,
            single_build,
        } => {
            // Include room for ZIP metadata while bounding the archive read itself.
            let bytes = storage::read_bounded(&archive, 64 * 1024 * 1024)?;
            let contents = if single_build {
                packaging::verify_single_build_package(&bytes)?
            } else {
                packaging::verify_package(&bytes)?
            };
            Ok(
                json!({"valid": true, "camera": contents.camera.id, "targets": contents.targets,
                "effects": contents.effect_ids.len(),
                "modules": contents.modules, "language": contents.language.code(),
                "signed": signed(&bytes)?}),
            )
        }
        Command::ScriptsOff { camera, out } => {
            let camera = grkit_core::camera::find(&camera)?;
            let bytes = packaging::assemble_scripts_off(camera)?;
            storage::write_new(&out, &bytes)?;
            Ok(
                json!({"path": out, "sha256": packaging::sha256(&bytes), "camera": camera.id,
                "modeset": camera.modeset}),
            )
        }
        Command::Dump { out, clang, lld } => {
            let tools = grkit_build::Toolchain::discover(&clang, &lld)?;
            let bytes = packaging::assemble_dump(grkit_build::dump::files(&tools)?)?;
            storage::write_new(&out, &bytes)?;
            Ok(json!({"path": out, "sha256": packaging::sha256(&bytes)}))
        }
        Command::Firmware {
            command: FirmwareCommand::Patch { firmware, out },
        } => {
            let official = storage::read_bounded(&firmware, 64 * 1024 * 1024)?;
            let patched = grkit_firmware::patch(&official)?;
            storage::write_new(&out, &patched.bytes)?;
            Ok(json!({
                "path": out, "release": patched.release.name(),
                "update_file": patched.release.update.name, "size": patched.bytes.len(),
                "sha256": patched.release.result.sha256,
            }))
        }
        Command::Site { build, out } => {
            let (target, files) = storage::export_runtime(&build, &out)?;
            Ok(json!({"output": out, "target": target, "files": files}))
        }
        Command::ReleaseIndex {
            site,
            out,
            notes,
            preset_text,
            module_text,
        } => {
            let contents = storage::read_release_site(&site)?;
            let mut index = release_index::Index::of_site(&contents)?;
            if let Some(folder) = module_text {
                for (id, info) in &mut index.modules {
                    let official = grkit_core::modules::official(id)
                        .with_context(|| format!("{id} is not an official module"))?;
                    grkit_build::module::release_info(&folder.join(official.folder), info)?;
                }
            }
            if let Some(notes) = notes {
                index.notes = read_release_notes(&notes)?;
            }
            let text = match preset_text {
                Some(path) => serde_json::from_slice(
                    &std::fs::read(&path).with_context(|| format!("Read {}", path.display()))?,
                )
                .with_context(|| format!("Read the preset descriptions in {}", path.display()))?,
                None => Default::default(),
            };
            index.presets = release_index::IndexPreset::all(&text);
            storage::write_new(&out, &index.to_bytes()?)?;
            Ok(json!({
                "path": out,
                "version": index.version,
                "cameras": index.cameras.len(),
                "files": index.files.len(),
                "notes": index.notes.len(),
                "presets": index.presets.len(),
            }))
        }
        Command::ReleaseNotes { index, notes, out } => {
            let bytes =
                std::fs::read(&index).with_context(|| format!("Read {}", index.display()))?;
            let mut index = release_index::Index::parse(&bytes)?;
            index.notes = read_release_notes(&notes)?;
            storage::write_new(&out, &index.to_bytes()?)?;
            Ok(json!({"path": out, "version": index.version, "notes": index.notes.len()}))
        }
    }
}

/// The most bytes of a release notes input.
const NOTES_INPUT_LIMIT: u64 = 1024 * 1024;

/// Reads the release notes input of `release-index` and `release-notes`.
fn read_release_notes(path: &std::path::Path) -> Result<Vec<release_index::VersionNotes>> {
    let size = std::fs::metadata(path)
        .with_context(|| format!("Read {}", path.display()))?
        .len();
    ensure!(
        size <= NOTES_INPUT_LIMIT,
        "{} is larger than {NOTES_INPUT_LIMIT} bytes",
        path.display()
    );
    let value: Value = serde_json::from_slice(&std::fs::read(path)?)
        .with_context(|| format!("Read {}", path.display()))?;
    let releases = value
        .as_array()
        .with_context(|| format!("{} is not a list", path.display()))?
        .iter()
        .map(|release| {
            let field = |name: &str| {
                release[name]
                    .as_str()
                    .map(str::to_owned)
                    .with_context(|| format!("A release in {} has no {name}", path.display()))
            };
            Ok((field("version")?, field("body")?))
        })
        .collect::<Result<Vec<_>>>()?;
    release_index::notes_from_markdown(&releases)
}

fn main() -> std::process::ExitCode {
    match run(Cli::parse().command) {
        Ok(result) => {
            println!(
                "{}",
                serde_json::to_string_pretty(&result).expect("JSON result is serializable")
            );
            std::process::ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("grkit: {error:#}");
            std::process::ExitCode::FAILURE
        }
    }
}

/// The signature of a package: `"official"` when an official key signed
/// it, or `false` without a signature. A signature of another key, or of
/// other files, is an error.
/// `blob` with the cover of the default scheme (`Scheme::ColorFilmBox`) when the statement
/// covers of a release (`officialCovers`) name it as an official Look. The body stays, so its
/// signature does.
fn default_cover(covers: &BTreeMap<String, Value>, blob: Vec<u8>) -> Result<Vec<u8>> {
    let (effect, icon) = effects::decode(&blob)?;
    let Some(cover) = covers.get(&effect.id) else {
        return Ok(blob);
    };
    let monochrome = effect.flags & effects::MONOCHROME != 0;
    let pixels = Scheme::ColorFilmBox
        .cover(&Cover::from_json(cover)?, monochrome)
        .pixels()?;
    if pixels == icon {
        return Ok(blob);
    }
    effect.encode(&pixels)
}

fn signed(package: &[u8]) -> Result<Value> {
    match release::verify_update(package, &release::OFFICIAL_KEYS) {
        Ok(_) => Ok(json!("official")),
        Err(error) if error.downcast_ref::<release::Unsigned>().is_some() => Ok(json!(false)),
        Err(error) => Err(error.context("Check the release signature")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_package_gives_the_built_in_looks_the_default_covers() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../effects");
        for (id, monochrome) in [("portra-400-endura-v1", false), ("trix-400-mono-v1", true)] {
            let definition =
                effects::parse_json(&std::fs::read(root.join(id).join("effect.json")).unwrap())
                    .unwrap();
            let covers = BTreeMap::from([(id.to_owned(), definition["icon"].clone())]);
            let blob =
                default_cover(&covers, effects::compile_definition(&definition).unwrap()).unwrap();
            let expected = Scheme::ColorFilmBox
                .cover(&Cover::from_json(&definition["icon"]).unwrap(), monochrome)
                .pixels()
                .unwrap();
            assert_eq!(effects::decode(&blob).unwrap().1, expected, "{id}");
        }
    }

    #[test]
    fn the_notes_input_is_a_bounded_list_of_bodies() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("notes.json");
        std::fs::write(&path, r#"[{"version": "v1.7.0", "body": "- New"}]"#).unwrap();
        assert_eq!(read_release_notes(&path).unwrap()[0].items, ["New"]);
        std::fs::write(&path, r#"[{"version": "1.7.0"}]"#).unwrap();
        assert!(read_release_notes(&path).is_err());
        std::fs::write(&path, vec![b' '; NOTES_INPUT_LIMIT as usize + 1]).unwrap();
        assert!(read_release_notes(&path).is_err());
    }
}
