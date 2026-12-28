//! Deterministic SD package assembly and bounded, strict package verification.

use std::collections::{BTreeMap, BTreeSet};
use std::io::{Cursor, Read, Write};

use anyhow::{bail, ensure, Context, Result};
use serde_json::{json, Map, Value};
use sha2::{Digest, Sha256};
use zip::{write::SimpleFileOptions, CompressionMethod, DateTime, ZipArchive, ZipWriter};

use crate::{
    camera::{self, Camera},
    card, effects, imports,
    language::Language,
    modules, recipes, runtime, Files,
};

mod archive;
mod check;
mod list;

pub(crate) use archive::{checksum_list, read_entries, read_entry, write_zip};
use check::check_guide;
pub(crate) use check::DataCheck;
pub(crate) use list::package_list;
use list::{effect_file_name, is_effect_path};
pub use list::{in_effect_inbox, package_owned, PackageList};

pub const RUNTIME_PATHS: [&str; 7] = [
    "SCRIPT/STARTUP.TTL",
    card::LOADER_FILE,
    card::START_FILE,
    card::RESIDENT_FILE,
    card::CORE_FILE,
    card::SCAN_FILE,
    card::INSTALL_FILE,
];
pub const MAX_ENTRIES: usize = 200;
pub const MAX_FILE_SIZE: usize = 16 * 1024 * 1024;
pub const MAX_TOTAL_SIZE: usize = 32 * 1024 * 1024;

pub fn sha256(blob: &[u8]) -> String {
    hex::encode(Sha256::digest(blob))
}

/// Preserve the existing manifest representation, including ASCII Unicode escapes.
pub fn json_bytes(value: &Value) -> Result<Vec<u8>> {
    let pretty = serde_json::to_string_pretty(value)?;
    let mut ascii = String::with_capacity(pretty.len() + 1);
    for character in pretty.chars() {
        if character.is_ascii() && character != '\u{7f}' {
            ascii.push(character);
        } else {
            let mut encoded = [0; 2];
            for unit in character.encode_utf16(&mut encoded) {
                use std::fmt::Write;
                write!(ascii, "\\u{unit:04x}")?;
            }
        }
    }
    ascii.push('\n');
    Ok(ascii.into_bytes())
}

/// Checks an archive path: printable ASCII segments, none of them `.` or `..`.
/// The localized guide names (`Language::guide_path`) are the only exceptions.
pub fn safe_path(name: &str) -> Result<&str> {
    if Language::ALL
        .into_iter()
        .any(|language| language.guide_path() == name)
    {
        return Ok(name);
    }
    ensure!(
        !name.is_empty()
            && !name.contains(['\\', ':'])
            && name.bytes().all(|byte| (32..=126).contains(&byte))
            && name
                .split('/')
                .all(|part| !part.is_empty() && part != "." && part != ".."),
        "Invalid package path: {name:?}"
    );
    Ok(name)
}

/// The fields of a runtime manifest (`build.json`) that `load_runtime` checks: the
/// target, the production profile that starts in Off, and the size and SHA-256 of each
/// file of the build's `sd/` tree. `grkit_build` adds its build records.
pub fn manifest(target: &str, files: &Files) -> Map<String, Value> {
    let records = files
        .iter()
        .map(|(path, bytes)| json!({"path": path, "size": bytes.len(), "sha256": sha256(bytes)}))
        .collect();
    Map::from_iter([
        ("target".to_owned(), json!(target)),
        ("profile".to_owned(), json!("production")),
        ("startup_activation".to_owned(), json!("Off")),
        ("files".to_owned(), Value::Array(records)),
    ])
}

pub fn read_manifest(blob: &[u8]) -> Result<Value> {
    let result = effects::parse_json(blob)?;
    ensure!(result.is_object(), "Expected a manifest object");
    let records = result
        .get("files")
        .and_then(Value::as_array)
        .context("Expected a manifest file list")?;
    let mut paths = BTreeSet::new();
    for item in records {
        let record = item.as_object().context("Invalid manifest file record")?;
        ensure!(
            record.len() == 3
                && record.contains_key("path")
                && record.contains_key("size")
                && record.contains_key("sha256"),
            "Invalid manifest file record"
        );
        ensure!(
            record["size"].as_u64().is_some(),
            "Invalid manifest file size"
        );
        let hash = record["sha256"]
            .as_str()
            .context("Invalid manifest checksum")?;
        ensure!(
            hash.len() == 64
                && hash
                    .bytes()
                    .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)),
            "Invalid manifest checksum"
        );
        let path = safe_path(record["path"].as_str().context("Invalid manifest path")?)?;
        ensure!(
            paths.insert(path.to_ascii_lowercase()),
            "Duplicate or case-colliding manifest path"
        );
    }
    Ok(result)
}

/// The prefix of the string that names the runtime build in `CORE.BIN`.
pub const TARGET_MARKER: &str = "GRKIT_TARGET=";
/// The prefix of the string that names the GRKit version in `CORE.BIN`.
pub const VERSION_MARKER: &str = "GRKIT_VERSION=";

/// The runtime build that `CORE.BIN` names, if it names one. Runtimes from
/// before a camera had several builds do not.
fn marked_target(binary: &[u8]) -> Option<&str> {
    marked(binary, TARGET_MARKER)
}

/// The GRKit version that `CORE.BIN` names, such as `1.6.1`, if it names
/// one. Runtimes from before the update over Wi-Fi do not.
pub fn marked_version(binary: &[u8]) -> Option<&str> {
    marked(binary, VERSION_MARKER)
}

/// The string after `marker` in `binary`, up to its NUL.
fn marked<'a>(binary: &'a [u8], marker: &str) -> Option<&'a str> {
    let marker = marker.as_bytes();
    let start = binary
        .windows(marker.len())
        .position(|part| part == marker)?
        + marker.len();
    let end = start + binary[start..].iter().position(|&byte| byte == 0)?;
    std::str::from_utf8(&binary[start..end]).ok()
}

/// The runtime build of a camera with one build that a package's runtime files
/// are: the build that the installer names, or else the build whose templates
/// the files match.
fn runtime_target(runtime: &Files, camera: &Camera) -> Result<&'static str> {
    let targets = camera.targets();
    if let Some(name) = runtime
        .get(card::CORE_FILE)
        .and_then(|binary| marked_target(binary))
    {
        let target = targets
            .iter()
            .copied()
            .find(|target| *target == name)
            .with_context(|| format!("{} does not run the {name} runtime", camera.name))?;
        validate_runtime(runtime, target)?;
        return Ok(target);
    }
    let matching: Vec<_> = targets
        .iter()
        .copied()
        .filter(|target| validate_runtime(runtime, target).is_ok())
        .collect();
    match matching[..] {
        // Report why the runtime is not the first build of the camera.
        [] => Err(validate_runtime(runtime, targets[0]).unwrap_err()),
        // A runtime without the marker predates the later builds.
        [target, ..] => Ok(target),
    }
}

/// The runtime builds of a package for `camera`, from its core files
/// (`runtime::package_runtime_files`): one for each build of the camera, in
/// release order, each named by its marker. A camera with one build has one
/// core file. With `single_build`, a camera with more builds can also have one
/// core file, which must name its build.
fn package_targets(
    runtime: &Files,
    camera: &Camera,
    single_build: bool,
) -> Result<Vec<&'static str>> {
    let fast = camera_fast_files(runtime, camera)?;
    let targets = camera.targets();
    if targets.len() == 1 {
        return Ok(vec![runtime_target(runtime, camera)?]);
    }
    if let Some(binary) = runtime.get(card::CORE_FILE).filter(|_| single_build) {
        ensure!(
            marked_target(binary).is_some(),
            "Expected an installer that names its runtime build"
        );
        return Ok(vec![runtime_target(runtime, camera)?]);
    }
    let binaries: Vec<&[u8]> = (0..targets.len())
        .map(|index| {
            runtime
                .get(&runtime::core_path_of(index, targets.len()))
                .map(Vec::as_slice)
                .with_context(|| {
                    format!(
                        "{} needs an installer for each of {}",
                        camera.name,
                        targets.join(", ")
                    )
                })
        })
        .collect::<Result<_>>()?;
    for (binary, target) in binaries.iter().zip(&targets) {
        let name =
            marked_target(binary).context("Expected an installer that names its runtime build")?;
        ensure!(
            name == *target,
            "The installer is the {name} runtime, not {target}"
        );
        check_installer(binary)?;
    }
    ensure!(
        without_programs(runtime)?
            == runtime::package_runtime_files_with(
                &binaries,
                &fast,
                runtime::icon_stride(targets[0])?
            ),
        "Runtime scripts differ from the production templates"
    );
    Ok(targets)
}

/// Checks that an installer is a production ARM program.
fn check_installer(binary: &[u8]) -> Result<()> {
    ensure!(
        binary.len() >= 52
            && binary[..6] == *b"\x7fELF\x01\x01"
            && binary[16..20] == *b"\x02\x00\x28\x00"
            && !binary.windows(8).any(|w| w == b"--select"),
        "Expected a production installer without diagnostic selection"
    );
    Ok(())
}

/// The runtime files of a package with each runtime of `camera`, in release
/// order (`runtime::package_runtime_files`).
pub(crate) fn package_runtime(
    runtimes: &[VerifiedRuntime],
    camera: &Camera,
    single_build: bool,
) -> Result<Files> {
    let targets: Vec<&str> = runtimes.iter().map(VerifiedRuntime::target).collect();
    ensure!(
        targets == camera.targets()
            || (single_build && targets.len() == 1 && camera.runs(targets[0])),
        "A package for {} needs the runtime of each of its builds in release order: {}",
        camera.name,
        camera.targets().join(", ")
    );
    let binaries: Vec<&[u8]> = runtimes
        .iter()
        .map(|runtime| runtime.files()[card::CORE_FILE].as_slice())
        .collect();
    // The fast-boot files of the camera's releases. A build for two cameras
    // has those of both.
    let mut fast = Files::new();
    for runtime in runtimes {
        let own = runtime
            .files()
            .iter()
            .filter(|(path, _)| {
                runtime::FastRelease::of_path(path).is_some_and(|release| release.camera == camera)
            })
            .map(|(path, bytes)| (path.clone(), bytes.clone()));
        fast.extend(own);
    }
    let mut files =
        runtime::package_runtime_files_with(&binaries, &fast, runtime::icon_stride(targets[0])?);
    // Each program is the same file for each build, so a package has it when
    // each of its runtimes has the same one.
    for name in card::LINUX_PROGRAMS {
        let mut programs = runtimes.iter().map(|runtime| runtime.files().get(name));
        let first = programs.next().flatten();
        ensure!(
            programs.all(|other| other == first),
            "Each runtime of a package needs the same {name}"
        );
        if let Some(program) = first {
            files.insert(name.to_owned(), program.clone());
        }
    }
    // The builds of a camera share every file but the core file and the
    // fast-boot files. The package has its own scripts that run them.
    let own = [
        card::CORE_FILE,
        card::INSTALL_FILE,
        card::SCAN_FILE,
        card::LOADER_FILE,
        card::START_FILE,
    ];
    for runtime in runtimes {
        for (name, blob) in runtime.files() {
            ensure!(
                own.contains(&name.as_str())
                    || runtime::FastRelease::of_path(name).is_some()
                    || runtime::FastRelease::of_install_path(name).is_some()
                    || files.get(name) == Some(blob),
                "The {} runtime has another {name} than {}",
                runtime.target(),
                targets[0]
            );
        }
    }
    Ok(files)
}

/// Whether `name` is the path of a runtime file: one of `RUNTIME_PATHS`, a
/// program (`card::LINUX_PROGRAMS`), a fast-boot file, or the install file of one (`runtime::fastboot`).
pub fn is_runtime_path(name: &str) -> bool {
    RUNTIME_PATHS.contains(&name)
        || card::LINUX_PROGRAMS.contains(&name)
        || runtime::FastRelease::of_path(name).is_some()
        || runtime::FastRelease::of_install_path(name).is_some()
}

/// Checks that `binary` can be the program `name` (`card::LINUX_PROGRAMS`): a
/// static ARM program, which runs on the Linux of each camera without its
/// libraries.
pub fn check_program(name: &str, binary: &[u8]) -> Result<()> {
    ensure!(
        binary.len() >= 52
            && binary[..6] == *b"\x7fELF\x01\x01"
            && binary[16..20] == *b"\x02\x00\x28\x00",
        "Expected an ARM program as {name}"
    );
    let start = u32::from_le_bytes(binary[28..32].try_into().unwrap()) as usize;
    let size = u16::from_le_bytes(binary[42..44].try_into().unwrap()) as usize;
    let count = u16::from_le_bytes(binary[44..46].try_into().unwrap()) as usize;
    ensure!(
        size == 32
            && start
                .checked_add(size * count)
                .is_some_and(|end| end <= binary.len()),
        "Expected the program headers of {name}"
    );
    // PT_INTERP names the dynamic linker of a program that needs libraries.
    ensure!(
        (0..count).all(|index| binary[start + index * size..][..4] != 3u32.to_le_bytes()),
        "Expected a static program as {name}"
    );
    Ok(())
}

/// The runtime files without the programs (`card::LINUX_PROGRAMS`), after a
/// check of each. The scripts are the same with or without them.
fn without_programs(files: &Files) -> Result<Files> {
    let mut files = files.clone();
    for name in card::LINUX_PROGRAMS {
        if let Some(binary) = files.remove(name) {
            check_program(name, &binary)?;
        }
    }
    Ok(files)
}

/// The fast-boot files of `files` (`runtime::fast_files`), each checked as
/// one of `camera` built by its runtime build.
fn camera_fast_files(files: &Files, camera: &Camera) -> Result<Files> {
    let mut fast = Files::new();
    for (release, bytes) in runtime::fast_files(files) {
        ensure!(
            release.camera == camera,
            "{} is a fast-boot file of {}, not {}",
            release.name(),
            release.camera.name,
            camera.name
        );
        runtime::check_fast_file(&release, bytes)?;
        fast.insert(release.path(), bytes.clone());
    }
    Ok(fast)
}

/// Checks the runtime files of a build for `target`. A build has the
/// fast-boot files of its releases that have one (`runtime::fastboot`).
pub fn validate_runtime(files: &Files, target: &str) -> Result<()> {
    let fast: Files = files
        .iter()
        .filter(|(path, _)| runtime::FastRelease::of_path(path).is_some())
        .map(|(path, bytes)| (path.clone(), bytes.clone()))
        .collect();
    for (release, bytes) in runtime::fast_files(&fast) {
        ensure!(
            release.target() == target,
            "{} is a fast-boot file of the {} runtime, not {target}",
            release.name(),
            release.target()
        );
        runtime::check_fast_file(&release, bytes)?;
    }
    ensure!(
        RUNTIME_PATHS.iter().all(|p| files.contains_key(*p))
            && files.keys().all(|path| is_runtime_path(path)),
        "Expected the complete production runtime file set"
    );
    let binary = &files[card::CORE_FILE];
    check_installer(binary)?;
    ensure!(
        without_programs(files)?
            == runtime::runtime_files_with(binary, &fast, runtime::icon_stride(target)?),
        "Runtime scripts differ from the production templates"
    );
    if let Some(name) = marked_target(binary) {
        ensure!(
            name == target,
            "The installer is the {name} runtime, not {target}"
        );
    }
    Ok(())
}

/// The paths of the runtime files that a `build.json` lists, under the build's `sd/` tree.
pub fn manifest_paths(manifest: &[u8]) -> Result<Vec<String>> {
    read_manifest(manifest)?["files"]
        .as_array()
        .context("Expected a manifest file list")?
        .iter()
        .map(|item| {
            item["path"]
                .as_str()
                .map(str::to_owned)
                .context("Expected a runtime path")
        })
        .collect()
}

/// The runtime files of a production build that `load_runtime` checked against its
/// manifest and the templates of its target.
#[derive(Clone, Debug)]
pub struct VerifiedRuntime {
    files: Files,
    target: String,
}

impl VerifiedRuntime {
    /// The files of the build's `sd/` tree.
    pub fn files(&self) -> &Files {
        &self.files
    }

    /// The runtime build, such as `gr3-2.10`.
    pub fn target(&self) -> &str {
        &self.target
    }
}

/// Checks a runtime build against its `build.json`.
///
/// `files` holds every file of the build's `sd/` tree, keyed by its path in that tree.
/// The file set must equal the manifest list, and each file must match its size and SHA-256.
pub fn load_runtime(manifest: &[u8], files: &Files) -> Result<VerifiedRuntime> {
    let manifest = read_manifest(manifest)?;
    let target = manifest["target"]
        .as_str()
        .context("Expected a runtime target")?
        .to_owned();
    ensure!(
        manifest["profile"] == "production"
            && runtime::icon_stride(&target).is_ok()
            && manifest["startup_activation"] == "Off",
        "Expected a production build for a supported target that starts in Off"
    );
    let mut runtime = Files::new();
    for item in manifest["files"]
        .as_array()
        .context("Expected a manifest file list")?
    {
        let name = item["path"].as_str().context("Expected a runtime path")?;
        ensure!(
            is_runtime_path(name) && !runtime.contains_key(name),
            "Invalid runtime manifest entries"
        );
        let bytes = files
            .get(name)
            .context("Runtime directory differs from its manifest")?;
        ensure!(
            item["size"].as_u64() == Some(bytes.len() as u64) && item["sha256"] == sha256(bytes),
            "Runtime hash or size mismatch: {name}"
        );
        runtime.insert(name.to_owned(), bytes.clone());
    }
    ensure!(
        runtime.len() == files.len(),
        "Runtime directory differs from its manifest"
    );
    validate_runtime(&runtime, &target)?;
    Ok(VerifiedRuntime {
        files: runtime,
        target,
    })
}

pub use crate::card::EFFECTS_FOLDER;

/// Refuses two effects with the same code (`recipes::effect_code`). Recipes and dial modes name
/// an effect by its code, and the camera takes the first effect with the code, so a recipe of one
/// would apply the other.
pub(crate) fn unique_effect_code(a: &str, b: &str) -> Result<()> {
    ensure!(
        recipes::effect_code(a) != recipes::effect_code(b),
        "The effects {a} and {b} have the same code, so a recipe of one would apply the other. \
         Import one of them again to give it a new ID."
    );
    Ok(())
}

pub use crate::card::PACKAGE_LIST;

/// The contents of `card::FRESH_FILE`, for a person who opens it.
pub const FRESH_NOTE: &str =
    "The camera deletes this file when it starts GRKit from this package.\n";

/// The compiled effects of a package, each under its package filename (`effects::filename`),
/// and the effects that the package leaves out.
#[derive(Clone, Debug, Default)]
pub struct EffectSet {
    files: Files,
    /// The filenames of the effects that the site offered and the person did not choose.
    /// `PACKAGE_LIST` names each after `-`, and the camera does not list it, so an effect that
    /// an earlier package copied into the library goes away (`runtime/install_library.h`).
    left_out: BTreeSet<String>,
}

impl EffectSet {
    /// The compiled effects, in filename order.
    pub fn blobs(&self) -> impl Iterator<Item = &[u8]> {
        self.files.values().map(Vec::as_slice)
    }

    /// Adds one compiled effect and returns its ID. It refuses an effect that does not
    /// decode, a second effect with the same filename or the same code
    /// (`unique_effect_code`), and more than `runtime::MAX_COUNT` effects.
    pub fn insert(&mut self, blob: Vec<u8>) -> Result<String> {
        let id = effects::decode(&blob)?.0.id;
        let name = effects::filename(&id)?;
        ensure!(
            !self.files.contains_key(&name),
            "Duplicate effect ID or filename hash collision: {id}"
        );
        for other in self.files.values() {
            unique_effect_code(&effects::decode(other)?.0.id, &id)?;
        }
        ensure!(
            !self.left_out.contains(&name),
            "The package leaves out the effect {id}"
        );
        ensure!(
            self.files.len() < runtime::MAX_COUNT,
            "This target supports at most {} effects",
            runtime::MAX_COUNT
        );
        self.files.insert(name, blob);
        Ok(id)
    }

    /// Leaves out the effect with the package filename `name`, which the package does not hold.
    pub fn leave_out(&mut self, name: &str) -> Result<()> {
        ensure!(effect_file_name(name), "Not an effect filename: {name}");
        ensure!(
            !self.files.contains_key(name),
            "The package holds the effect {name}"
        );
        self.left_out.insert(name.to_owned());
        Ok(())
    }
}

/// What a valid package holds besides the runtime.
#[derive(Debug)]
pub struct Contents {
    /// The camera whose ModeSet file the package has.
    pub camera: &'static Camera,
    /// The runtime builds of the camera that the package has, in release order:
    /// one for each build.
    pub targets: Vec<&'static str>,
    pub effect_ids: Vec<String>,
    /// The IDs of the module files (`grkit_core::grm`) in the package.
    pub modules: Vec<String>,
    /// The language of the guide.
    pub language: Language,
    /// The number of imports of the import library (`card::IMPORTS_FILE`), which the camera
    /// does not install, or 0 without one.
    pub imports: usize,
    /// The number of recipes of the recipe library, which a package can hold
    /// at `RECIPES_PACKAGE_PATH`.
    pub recipes: usize,
    /// The number of package entries, the runtime included.
    pub entries: usize,
}

/// The path of a recipe library (`grkit_core::recipes`) in the data folder,
/// which no package holds: the camera keeps its recipes in
/// `GRKIT/RECIPES.TXT`, and a copy of a package must not replace them.
pub const RECIPES_PATH: &str = "GRKIT/RECIPES.BIN";
/// A package holds no file of the data folder, so a package with a recipe
/// library holds it in the package folder. INSTALL reads it there and adds
/// its new recipes to the recipe file (runtime/install_recipes.h).
pub const RECIPES_PACKAGE_PATH: &str = crate::card::RECIPES_PACKAGE_FILE;

/// Checks the package entries of a package with each build of its camera.
pub fn validate_contents(contents: &Files) -> Result<Contents> {
    validate_package(contents, false)
}

/// `validate_contents`. With `single_build`, the package can hold one build of
/// a camera with more (`Extras::single_build`).
fn validate_package(contents: &Files, single_build: bool) -> Result<Contents> {
    ensure!(contents.len() <= MAX_ENTRIES, "Too many package entries");
    let mut paths = BTreeSet::new();
    let mut total = 0usize;
    for (name, blob) in contents {
        safe_path(name)?;
        ensure!(
            paths.insert(name.to_ascii_lowercase()),
            "Case-colliding package paths"
        );
        ensure!(
            blob.len() <= MAX_FILE_SIZE,
            "Package entry exceeds size limit"
        );
        total = total
            .checked_add(blob.len())
            .context("Package size overflow")?;
    }
    ensure!(total <= MAX_TOTAL_SIZE, "Package exceeds total size limit");
    let cameras: Vec<_> = camera::CAMERAS
        .into_iter()
        .filter(|camera| contents.contains_key(&format!("SD_ROOT/{}", camera.modeset)))
        .collect();
    let [camera] = cameras[..] else {
        bail!("Package must have the ModeSet file of exactly one camera");
    };
    let activation = runtime::activation_files(camera);
    let cores = if single_build && contents.contains_key(&format!("SD_ROOT/{}", card::CORE_FILE)) {
        1
    } else {
        camera.targets().len()
    };
    // The fast-boot files and their install files, which package_targets
    // checks.
    let fast_paths: Vec<String> = contents
        .keys()
        .filter_map(|name| name.strip_prefix("SD_ROOT/"))
        .filter(|path| {
            runtime::FastRelease::of_path(path).is_some()
                || runtime::FastRelease::of_install_path(path).is_some()
        })
        .map(str::to_owned)
        .collect();
    let runtime_paths: Vec<String> = RUNTIME_PATHS
        .iter()
        .filter(|name| **name != card::CORE_FILE)
        .map(|name| (*name).to_owned())
        .chain((0..cores).map(|index| runtime::core_path_of(index, cores)))
        .chain(fast_paths)
        // The programs of a runtime that has them, which package_targets checks.
        .chain(
            card::LINUX_PROGRAMS
                .iter()
                .filter(|name| contents.contains_key(&format!("SD_ROOT/{name}")))
                .map(|name| (*name).to_owned()),
        )
        .collect();
    let mut mandatory: BTreeSet<String> = runtime_paths
        .iter()
        .map(|name| format!("SD_ROOT/{name}"))
        .collect();
    mandatory.extend(activation.keys().map(|name| format!("SD_ROOT/{name}")));
    mandatory.extend(["LICENSES.md", "SHA256SUMS"].map(String::from));
    mandatory.insert(format!("SD_ROOT/{PACKAGE_LIST}"));
    mandatory.insert(format!("SD_ROOT/{}", card::FRESH_FILE));
    ensure!(
        mandatory.iter().all(|name| contents.contains_key(name)),
        "Package is missing required files"
    );
    for (name, expected) in activation {
        ensure!(
            contents[&format!("SD_ROOT/{name}")] == expected,
            "Activation resources differ from the camera"
        );
    }
    let runtime = runtime_paths
        .iter()
        .map(|name| (name.clone(), contents[&format!("SD_ROOT/{name}")].clone()))
        .collect();
    let targets = package_targets(&runtime, camera, single_build)?;
    let mut data = DataCheck::new(camera);
    let mut language = None;
    let mut signed = 0;
    for (name, blob) in contents
        .iter()
        .filter(|(name, _)| !mandatory.contains(*name))
    {
        if crate::release::check_card_evidence(name, blob, contents)? {
            continue;
        }
        if data.check(name, blob)? {
            continue;
        }
        if let Some(guide) = Language::ALL
            .into_iter()
            .find(|language| language.guide_path() == *name)
        {
            ensure!(language.is_none(), "Package has more than one guide");
            check_guide(blob)?;
            language = Some(guide);
        } else if [
            crate::release::STATEMENT_ENTRY,
            crate::release::SIGNATURE_ENTRY,
        ]
        .contains(&name.as_str())
        {
            signed += 1;
        } else {
            bail!("Package contains unexpected files: {name}");
        }
    }
    // `release::check_files` checks a signed package against its statement.
    ensure!(
        signed != 1,
        "A signed package needs both {} and {}",
        crate::release::STATEMENT_ENTRY,
        crate::release::SIGNATURE_ENTRY
    );
    let data = data.finish(&contents[&format!("SD_ROOT/{PACKAGE_LIST}")])?;
    Ok(Contents {
        camera,
        targets,
        effect_ids: data.effect_ids,
        modules: data.modules,
        language: language.context("Package has no installation guide")?,
        imports: data.imports,
        recipes: data.recipes,
        entries: contents.len(),
    })
}

/// The license notice of every package. CC BY-SA 4.0 and the MIT License
/// require the attribution and the notices in each copy of an effect, so the
/// package carries them with the effects.
pub const LICENSES: &str = concat!(
    include_str!("../../../../resources/LICENSES.md"),
    "\n## Changes to the LUTs\n\n```text\n",
    include_str!("../../../../effects/sources/CHANGELOG.txt"),
    "```\n\n## GRKit license\n\n```text\n",
    include_str!("../../../../LICENSE"),
    "```\n\n## Spectral Film LUT license\n\n```text\n",
    include_str!("../../../../effects/sources/SPECTRAL_FILM_LUT_LICENSE.txt"),
    "```\n\n## t3mujinpack license\n\n```text\n",
    include_str!("../../../../effects/sources/T3MUJINPACK_LICENSE.txt"),
    "```\n\n## wpa_supplicant license\n\n```text\n",
    include_str!("../../../../resources/licenses/WPA_SUPPLICANT.txt"),
    "```\n\n## libnl license\n\n```text\n",
    include_str!("../../../../resources/licenses/LIBNL.txt"),
    "```\n",
);

/// The installation guide of a package: its language and the PDF that the
/// release built from `guide::source` for the package's camera.
pub struct Guide<'a> {
    pub language: Language,
    pub pdf: &'a [u8],
}

/// A package ZIP and what it holds.
#[derive(Debug)]
pub struct Package {
    pub bytes: Vec<u8>,
    pub contents: Contents,
}

/// The optional library files of a package.
#[derive(Debug, Default, Clone, Copy)]
pub struct Extras<'a> {
    /// A package with the runtime of one build of a camera that runs more, as
    /// a local build for one firmware. Its core file is CORE.BIN, which
    /// INSTALL.SH runs with `--install`, so the camera must run that build.
    /// Release packages have every build.
    pub single_build: bool,
    /// The import library of the site (`card::IMPORTS_FILE`, `crate::imports`), which the
    /// camera does not read.
    pub imports: Option<&'a [u8]>,
    /// The recipe library (`RECIPES_PACKAGE_PATH`, `crate::recipes`), which INSTALL merges
    /// into the recipes of the camera.
    pub recipes: Option<&'a [u8]>,
    /// The statement of the release and its signature (`crate::release`),
    /// which the service on the camera needs for an update over Wi-Fi.
    pub release: Option<(&'a [u8], &'a [u8])>,
}

/// Builds the package ZIP for one camera from the runtime of each of its
/// builds, in release order. `modules` holds the module files
/// (`grkit_core::grm`).
pub fn assemble(
    runtimes: &[VerifiedRuntime],
    effects: &EffectSet,
    modules: &[Vec<u8>],
    camera: &Camera,
    guide: &Guide,
) -> Result<Package> {
    assemble_with(runtimes, effects, modules, camera, guide, Extras::default())
}

/// `assemble`, with the files of `extras`.
pub fn assemble_with(
    runtimes: &[VerifiedRuntime],
    effects: &EffectSet,
    modules: &[Vec<u8>],
    camera: &Camera,
    guide: &Guide,
    extras: Extras,
) -> Result<Package> {
    let mut contents: Files = package_runtime(runtimes, camera, extras.single_build)?
        .iter()
        .map(|(name, blob)| (format!("SD_ROOT/{name}"), blob.clone()))
        .collect();
    contents.extend(
        runtime::activation_files(camera)
            .into_iter()
            .map(|(name, blob)| (format!("SD_ROOT/{name}"), blob)),
    );
    for (name, blob) in &effects.files {
        contents.insert(format!("SD_ROOT/{EFFECTS_FOLDER}/{name}"), blob.clone());
    }
    let mut listed: Vec<String> = effects.files.keys().cloned().collect();
    // The package leaves out a module that the camera cannot install, as the
    // release statement of the camera does.
    let mut held = 0;
    for bytes in modules {
        let id = crate::grm::Module::decode(bytes)?.id;
        if !crate::modules::installs_on(&id, camera) {
            continue;
        }
        held += 1;
        ensure!(
            held <= runtime::MODULES_MAX,
            "A package holds at most {} modules",
            runtime::MODULES_MAX
        );
        let path = format!("SD_ROOT/{}/{id}.GRM", crate::grm::FOLDER);
        ensure!(
            contents.insert(path, bytes.clone()).is_none(),
            "The module {id} is twice in the package"
        );
        listed.push(format!("{id}.GRM"));
    }
    listed.sort();
    contents.insert(
        format!("SD_ROOT/{PACKAGE_LIST}"),
        package_list(listed.iter(), &effects.left_out),
    );
    // A computer writes this package, so the next start runs it and not an
    // update over Wi-Fi that the card also has.
    contents.insert(
        format!("SD_ROOT/{}", card::FRESH_FILE),
        FRESH_NOTE.as_bytes().to_vec(),
    );
    if let Some(bytes) = extras.recipes {
        contents.insert(format!("SD_ROOT/{RECIPES_PACKAGE_PATH}"), bytes.to_vec());
    }
    check_guide(guide.pdf)?;
    contents.insert(guide.language.guide_path(), guide.pdf.to_vec());
    if let Some(bytes) = extras.imports {
        contents.insert(format!("SD_ROOT/{}", card::IMPORTS_FILE), bytes.to_vec());
    }
    contents.insert("LICENSES.md".into(), LICENSES.as_bytes().to_vec());
    if let Some((statement, signature)) = extras.release {
        contents.insert(crate::release::STATEMENT_ENTRY.into(), statement.to_vec());
        contents.insert(crate::release::SIGNATURE_ENTRY.into(), signature.to_vec());
        contents.insert(
            format!("SD_ROOT/{}", crate::release::CARD_STATEMENT),
            statement.to_vec(),
        );
        contents.insert(
            format!("SD_ROOT/{}", crate::release::CARD_SIGNATURE),
            signature.to_vec(),
        );
    }
    contents.insert("SHA256SUMS".into(), checksum_list(&contents));
    validate_package(&contents, extras.single_build)?;
    // The release signed the files of this package. The service checks the
    // signature itself.
    if let Some((statement, _)) = extras.release {
        let statement = crate::release::Statement::parse(statement)?;
        ensure!(
            statement.camera == camera,
            "The release statement is for the {}, not the {}",
            statement.camera.name,
            camera.name
        );
        crate::release::check_files(&contents, &statement)?;
    }
    let bytes = write_zip(contents)?;
    // Read the ZIP back as `grkit verify` does, so the writer cannot drift from the checks.
    let contents = read_package(&bytes, extras.single_build)?.0;
    Ok(Package { bytes, contents })
}

/// The ZIP of the files that turn SD scripts off on `camera`: its ModeSet
/// file with the disable command, `DEVELOP.MOD`, and their checksums. It holds
/// no GRKit code.
pub fn assemble_scripts_off(camera: &Camera) -> Result<Vec<u8>> {
    let mut contents: Files = runtime::deactivation_files(camera)
        .into_iter()
        .map(|(name, blob)| (format!("SD_ROOT/{name}"), blob))
        .collect();
    contents.insert("SHA256SUMS".into(), checksum_list(&contents));
    write_zip(contents)
}

/// The paths of the firmware dump ZIP, without its checksums.
pub const DUMP_FILES: [&str; 4] = [
    "README.txt",
    "SD_ROOT/SCRIPT/STARTUP.TTL",
    "SD_ROOT/SCRIPT/GRDUMP/DUMP.SH",
    "SD_ROOT/SCRIPT/GRDUMP/DUMP.BIN",
];

/// The ZIP of the firmware dump tool: exactly `DUMP_FILES` and their
/// checksums. The native build crate compiles the program.
pub fn assemble_dump(mut contents: Files) -> Result<Vec<u8>> {
    ensure!(
        contents.len() == DUMP_FILES.len()
            && DUMP_FILES
                .iter()
                .all(|name| contents.get(*name).is_some_and(|bytes| !bytes.is_empty())),
        "The dump tool needs exactly {DUMP_FILES:?}"
    );
    contents.insert("SHA256SUMS".into(), checksum_list(&contents));
    write_zip(contents)
}

/// Checks a package ZIP: its entries, its contents (`validate_contents`), and `SHA256SUMS`.
pub fn verify_package(bytes: &[u8]) -> Result<Contents> {
    Ok(read_package(bytes, false)?.0)
}

/// `verify_package`, for a package that can hold one build of a camera with
/// more (`Extras::single_build`).
pub fn verify_single_build_package(bytes: &[u8]) -> Result<Contents> {
    Ok(read_package(bytes, true)?.0)
}

/// The files that a package puts on the card: its `SD_ROOT` entries, at their
/// paths from the card root. The page writes them to a card as a merge copy of
/// `SD_ROOT` does. The ZIP is checked as `verify_package` checks it.
pub fn card_files(bytes: &[u8]) -> Result<Files> {
    Ok(read_package(bytes, false)?
        .1
        .into_iter()
        .filter_map(|(name, blob)| {
            name.strip_prefix("SD_ROOT/")
                .map(|path| (path.to_owned(), blob))
        })
        .collect())
}

/// `card_files`, with what the package holds, as `verify_package` gives it.
pub fn verified_card_files(bytes: &[u8]) -> Result<(Contents, Files)> {
    let (contents, entries) = read_package(bytes, false)?;
    let files = entries
        .into_iter()
        .filter_map(|(name, blob)| {
            name.strip_prefix("SD_ROOT/")
                .map(|path| (path.to_owned(), blob))
        })
        .collect();
    Ok((contents, files))
}

/// The files that a GRKit ZIP of any release puts on the card, at their paths from the card
/// root, so the site can read a ZIP as the card that holds it. The archive limits apply, but the
/// package checks do not: a ZIP of an older release, whose runtime this version does not know,
/// still gives its files. The caller checks each file that it reads.
pub fn package_files(bytes: &[u8]) -> Result<Files> {
    Ok(read_entries(bytes)?
        .into_iter()
        .filter_map(|(name, blob)| {
            name.strip_prefix("SD_ROOT/")
                .map(|path| (path.to_owned(), blob))
        })
        .collect())
}

/// Reads and checks a package ZIP, and returns what it holds and its entries.
fn read_package(bytes: &[u8], single_build: bool) -> Result<(Contents, Files)> {
    let contents = read_entries(bytes)?;
    let result = validate_package(&contents, single_build)?;
    ensure!(
        contents["SHA256SUMS"] == checksum_list(&contents),
        "SHA256SUMS differs from package"
    );
    Ok((result, contents))
}
