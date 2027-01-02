//! Build a module file (`grkit_core::grm`) from C sources.
//!
//! A module is Thumb code that includes only `runtime/sdk/grkit.h`. It calls
//! the core through literal words (`-mlong-calls`), because the module memory
//! lies far from the core, out of BL range. It loads each address from a
//! literal word (`-mno-movt`). The installer therefore moves each reference
//! with one word: every kept relocation that is not PC-relative inside the code
//! is an `R_ARM_ABS32` word.

use crate::{
    arm::{defined_symbols, elf_module, undefined_symbols},
    components::path,
    module_check::{self, Stack},
    toolchain::{run, Toolchain, CAMERA_TARGET},
};
use anyhow::{bail, ensure, Context, Result};
use grkit_core::{
    grm::{Import, Module, Segment, ABI_MAJOR, DATA_LINK, DESCRIPTOR_ABI_AT},
    language::Language,
};
use std::{
    fmt::Write,
    fs,
    path::{Path, PathBuf},
};

/// The symbol of the module descriptor (`GRKIT_MODULE`).
const DESCRIPTOR: &str = "grkit_module";
/// Each import gets a distinct placeholder address in the link, so a word that
/// refers to an import is known by its value too.
const IMPORT_BASE: u32 = 0xf000_0000;
/// The stack frame limit of module code, which runs on the stacks of firmware
/// tasks. It is that of the core code on the same tasks (the picture code of
/// the framing component).
const FRAME_LIMIT: &str = "-Wframe-larger-than=1536";

/// Compile and link `sources` into the module `id`. `directory` receives the
/// objects; `sdk` holds `grkit.h`.
pub fn build(
    id: &str,
    version: u32,
    sources: &[&Path],
    sdk: &Path,
    directory: &Path,
    tools: &Toolchain,
) -> Result<(Module, Stack)> {
    build_with(id, version, sources, &[sdk], directory, tools)
}

/// `build` with more include folders.
fn build_with(
    id: &str,
    version: u32,
    sources: &[&Path],
    includes: &[&Path],
    directory: &Path,
    tools: &Toolchain,
) -> Result<(Module, Stack)> {
    ensure!(
        grkit_core::grm::valid_id(id),
        "Invalid module ID {id:?}: use 1 to 8 characters A-Z, 0-9, or _"
    );
    ensure!(!sources.is_empty(), "A module needs a source file");
    // The flags of both compilations: the module file, and the checks.
    let mut flags: Vec<String> = CAMERA_TARGET
        .into_iter()
        .chain([
            "-mthumb",
            "-Os",
            "-ffreestanding",
            "-fno-builtin",
            "-fno-common",
            "-fno-stack-protector",
            "-fno-unwind-tables",
            "-fno-asynchronous-unwind-tables",
            "-mno-movt",
        ])
        .map(String::from)
        .collect();
    for include in includes {
        flags.push("-I".to_owned());
        flags.push(path(include)?.to_owned());
    }
    let mut objects = Vec::new();
    for (index, source) in sources.iter().enumerate() {
        let object = directory.join(format!("module-{index}.o"));
        run(
            &tools.clang,
            flags.iter().map(String::as_str).chain([
                "-mlong-calls",
                FRAME_LIMIT,
                "-Werror=frame-larger-than",
                "-c",
                path(source)?,
                "-o",
                path(&object)?,
            ]),
        )?;
        objects.push(object);
    }
    // The imports: the symbols that no object of the module defines.
    let (mut imports, mut defined) = (
        std::collections::BTreeSet::new(),
        std::collections::BTreeSet::new(),
    );
    for object in &objects {
        let bytes = fs::read(object)?;
        imports.extend(undefined_symbols(&bytes)?);
        defined.extend(defined_symbols(&bytes)?);
    }
    imports.retain(|name| !defined.contains(name));
    // A compiler helper, such as a division, would be an import that the core
    // does not export.
    if let Some(name) = imports
        .iter()
        .find(|name| !grkit_core::grm::importable(name))
    {
        bail!("{}", missing_import(name, sources, &objects)?);
    }
    let stack = module_check::check(sources, &flags, directory, tools)?;
    let mut script = format!(
        "SECTIONS {{\n . = 0;\n .text : {{ *(.text*) *(.rodata*) *(.data.rel.ro*) . = ALIGN(4); }}\n . = {DATA_LINK:#x};\n .data : {{ *(.data*) . = ALIGN(4); }}\n .bss : {{ *(.bss*) *(COMMON) . = ALIGN(4); }}\n /DISCARD/ : {{ *(.ARM.exidx*) *(.ARM.extab*) *(.comment*) }}\n}}\n"
    );
    let placeholders: Vec<(String, u32)> = imports
        .iter()
        .enumerate()
        .map(|(index, name)| (name.clone(), IMPORT_BASE + index as u32 * 16))
        .collect();
    for (name, address) in &placeholders {
        writeln!(script, "{name} = {address:#x};")?;
    }
    let script_path = directory.join("module.ld");
    fs::write(&script_path, script)?;
    let elf = directory.join("module.elf");
    let mut arguments = vec![
        "--emit-relocs".to_owned(),
        "-T".to_owned(),
        path(&script_path)?.to_owned(),
        "-o".to_owned(),
        path(&elf)?.to_owned(),
    ];
    for object in &objects {
        arguments.push(path(object)?.to_owned());
    }
    run(&tools.lld, arguments.iter().map(String::as_str))?;
    Ok((convert(id, version, &fs::read(elf)?, &placeholders)?, stack))
}

/// Why a module cannot use `name`, which the core does not export: the
/// sources that use it, and what to write instead of a compiler helper.
fn missing_import(name: &str, sources: &[&Path], objects: &[PathBuf]) -> Result<String> {
    let mut users = Vec::new();
    for (source, object) in sources.iter().zip(objects) {
        if undefined_symbols(&fs::read(object)?)?
            .iter()
            .any(|n| n == name)
        {
            users.push(source.display().to_string());
        }
    }
    let instead = match name {
        _ if name.contains("div")
            && name.starts_with("__aeabi_")
            && !name.contains("fdiv")
            && !name.contains("ddiv") =>
        {
            ": it divides by a variable with / or %. Use divide(n, d) for unsigned numbers"
        }
        "memcpy" | "memset" | "memmove" | "__aeabi_memcpy" | "__aeabi_memset"
        | "__aeabi_memclr" | "__aeabi_memcpy4" | "__aeabi_memset4" | "__aeabi_memclr4"
        | "__aeabi_memclr8" | "__aeabi_memcpy8" | "__aeabi_memset8" | "__aeabi_memmove" => {
            ": it copies or clears an array or a struct in one statement. Use a loop"
        }
        "__aeabi_lmul" | "__aeabi_llsl" | "__aeabi_llsr" | "__aeabi_lasr" => {
            ": it uses 64-bit numbers. Use 32-bit numbers"
        }
        _ if name.starts_with("__aeabi_") => {
            ": it uses floating-point numbers. Use fixed-point numbers"
        }
        _ => "",
    };
    Ok(format!(
        "{} uses {name}, which the core does not export (runtime/sdk/grkit.h){instead}",
        users.join(", ")
    ))
}

/// The module of a linked ELF file.
fn convert(id: &str, version: u32, elf: &[u8], placeholders: &[(String, u32)]) -> Result<Module> {
    let mut linked = elf_module(elf)?;
    let descriptor = match linked.symbols.get(DESCRIPTOR) {
        Some(&(Segment::Code, offset)) => offset,
        Some(_) => bail!("{DESCRIPTOR} must be constant: define it with GRKIT_MODULE"),
        None => bail!("The module has no {DESCRIPTOR}: define it with GRKIT_MODULE"),
    };
    let mut module = Module {
        id: id.to_owned(),
        version,
        bss_size: linked.bss_size,
        descriptor,
        ..Module::default()
    };
    for relocation in &linked.relocations {
        let word = matches!(relocation.kind, 2 | 38);
        let bytes = match relocation.segment {
            Segment::Code => &mut linked.code,
            Segment::Data => &mut linked.data,
        };
        let offset = relocation.offset as usize;
        if !word {
            // A PC-relative reference moves with the code, if both ends are in
            // it. R_ARM_NONE marks nothing.
            ensure!(
                relocation.kind == 0
                    || (relocation.segment == Segment::Code
                        && relocation.target == Some(Segment::Code)
                        && !matches!(relocation.kind, 43 | 44 | 47 | 48)),
                "Unsupported relocation type {} of {} in the module: build with -mlong-calls and -mno-movt",
                relocation.kind,
                relocation.symbol
            );
            continue;
        }
        ensure!(
            offset.is_multiple_of(4),
            "Unaligned word relocation of {}",
            relocation.symbol
        );
        if relocation.target.is_some() {
            match relocation.segment {
                Segment::Code => module.code_relocations.push(relocation.offset),
                Segment::Data => module.data_relocations.push(relocation.offset),
            }
            continue;
        }
        let (name, address) = placeholders
            .iter()
            .find(|(name, _)| *name == relocation.symbol)
            .with_context(|| format!("Unexpected absolute symbol {}", relocation.symbol))?;
        let value = u32::from_le_bytes(bytes[offset..offset + 4].try_into()?);
        ensure!(
            value == *address,
            "The module refers to {name} with an offset: an import must be a function or a whole object"
        );
        bytes[offset..offset + 4].fill(0);
        module.imports.push(Import {
            name: name.clone(),
            segment: relocation.segment,
            offset: relocation.offset,
        });
    }
    module.code = linked.code;
    module.data = linked.data;
    let abi = descriptor as usize + DESCRIPTOR_ABI_AT;
    module.abi = u32::from_le_bytes(
        module
            .code
            .get(abi..abi + 4)
            .context("Truncated module descriptor")?
            .try_into()?,
    );
    module.validate()?;
    Ok(module)
}

/// `module.toml`: what a module is, which `grkit module build` turns into its
/// descriptor (`GrkitModule` in `runtime/sdk/grkit.h`).
#[derive(Debug, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Manifest {
    pub id: String,
    pub version: u32,
    /// The default place in the GRKit root of ADJ and in the GRKit tab
    /// of MENU: a smaller order first, then by ID (`grkit_core::grm`).
    #[serde(default = "default_order")]
    pub order: u32,
    /// The C sources, relative to the manifest. A module with only data,
    /// such as a page of a capability, has none.
    #[serde(default)]
    pub sources: Vec<String>,
    /// The 40 x 40 PNG tiles, relative to the manifest. A choice page shows
    /// tile n for value n.
    #[serde(default)]
    pub tiles: Vec<String>,
    /// Full names of settings of other modules or of the core, MODULE.KEY,
    /// with '?' first for an optional one.
    #[serde(default)]
    pub uses: Vec<String>,
    /// The module loads only on a camera with a color sensor: GR IV
    /// Monochrome does not load it (`GRKIT_MODULE_COLOR_ONLY`).
    #[serde(default)]
    pub color_only: bool,
    #[serde(default)]
    pub settings: Vec<SettingSpec>,
    pub page: Option<PageSpec>,
    #[serde(default)]
    pub layers: Vec<LayerSpec>,
    #[serde(default)]
    pub indicators: Vec<IndicatorSpec>,
    #[serde(default)]
    pub filters: Vec<FilterSpec>,
    pub events: Option<EventsSpec>,
}

fn default_order() -> u32 {
    grkit_core::grm::DEFAULT_ORDER
}

/// The event subscriber of a module (`GrkitSubscriber`).
#[derive(Debug, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EventsSpec {
    /// The C function `void handle(u32 event, u32 a, u32 b)`.
    pub handle: String,
    /// The events: `system_ready`, `setting_changed`.
    pub on: Vec<String>,
}

#[derive(Debug, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SettingSpec {
    pub key: String,
    pub values: u32,
    #[serde(default)]
    pub default: u32,
    #[serde(default)]
    pub saved: bool,
    #[serde(default)]
    pub public: bool,
    /// The rows of the setting show only on a camera with a color sensor:
    /// GR IV Monochrome leaves them out (`GRKIT_SETTING_COLOR_ONLY`).
    #[serde(default)]
    pub color_only: bool,
    /// The order in which ADJ, MENU, and the app list the values, each value
    /// once, as `[0, 4, 1, 2, 3]`: a value added last can show between the
    /// others and keep its number. The first row of a page shows it with
    /// `GrkitPage.order` (ABI 2.9), a later row with `GrkitPage.row_orders`
    /// (ABI 2.11). A later row of a core setting has its order in
    /// `PageSpec.orders`.
    pub order: Option<Vec<u32>>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PageKind {
    #[default]
    Choice,
    Settings,
    Group,
}

/// The module's root page: a choice, native settings, or a group of children.
/// Its text is in `text/<language>.toml`.
#[derive(Debug, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PageSpec {
    #[serde(default)]
    pub kind: PageKind,
    #[serde(default)]
    pub setting: String,
    /// Row 0 shows the Off icon instead of tile 0.
    #[serde(default)]
    pub off_row: bool,
    /// The rows of the native settings page: 1 to 9 keys of `settings`
    /// (`grkit_core::runtime::NATIVE_SETTING_ROWS`), the
    /// first the page setting. The text names each in `[settings.<KEY>]`.
    #[serde(default)]
    pub settings: Vec<String>,
    /// The settings page of the module in MENU has an Options row, which turns
    /// each value of the page on or off for ADJ; for a page of CORE.TONE, its
    /// effects (`GRKIT_CHOICE_OPTIONS`).
    #[serde(default)]
    pub options: bool,
    /// Native settings pages opened by the rows of a group.
    #[serde(default)]
    pub children: Vec<ChildPageSpec>,
    /// The icon of row 0 (Off) of a choice page without `off_row`. The root
    /// row keeps tile 0 while the setting is Off.
    pub off_icon: Option<IconSpec>,
    /// Fn on the row of one value of a choice page steps another setting
    /// (`GrkitPage.fn_value` and `fn_setting`, ABI 2.5).
    pub fn_cycle: Option<FnCycleSpec>,
    /// The order of the values of the first row when it is a core setting,
    /// which has no `[[settings]]` entry, each value once
    /// (`GrkitPage.order`): a core setting whose value 0 is its default can
    /// list its values from the lowest.
    pub order: Option<Vec<u32>>,
    /// The order of the values of later rows of `settings` that are core
    /// settings (`Orders`).
    #[serde(default)]
    pub orders: Orders,
    /// The abbreviations of the values of later rows of `settings`
    /// (`Abbreviations`).
    #[serde(default)]
    pub abbreviations: Abbreviations,
}

/// The order of the values of later settings rows that are core settings,
/// which have no `[[settings]]` entry (`GrkitPage.row_orders`, ABI 2.13 for
/// a used setting): for a row by its setting, each value once, as
/// `{ "CORE.FLASH_GN" = [0, 1, 10, 2] }`. A value added last can then show
/// between the others and keep its number.
pub type Orders = std::collections::BTreeMap<String, Vec<u32>>;

/// The abbreviations of the values of later settings rows, from which the
/// core draws an icon for each value in the GRKit list of an in-camera RAW
/// development, which shows only icons (`GrkitPage.row_abbreviations`, ABI
/// 2.12): for a row by its setting, one abbreviation for each value, as
/// `{ "CORE.GRAIN_SIZE" = ["AUTO", "S", "M", "L"] }`. An abbreviation has 1
/// to 4 characters of 0-9 and A-Z and fits a list tile. A later row without
/// abbreviations shows tile 0. The first row has the icons of the page.
pub type Abbreviations = std::collections::BTreeMap<String, Vec<String>>;

/// Fn on the row of `value` in ADJ sets `setting` to its next value, and to
/// 0 after the last one.
#[derive(Debug, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FnCycleSpec {
    pub value: u32,
    pub setting: String,
}

#[derive(Debug, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ChildPageSpec {
    /// The key of the title in `children.<KEY>` in each text file.
    pub key: String,
    /// The first row is the setting that ADJ lists when OK opens the child:
    /// value 0 is Off, and the others turn the child on.
    pub settings: Vec<String>,
    pub icon: Option<IconSpec>,
    /// The abbreviations of the values of later rows of `settings`
    /// (`Abbreviations`).
    #[serde(default)]
    pub abbreviations: Abbreviations,
}

/// An ADJ child or viewfinder icon. Only one source is permitted.
#[derive(Debug, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct IconSpec {
    pub tile: Option<u32>,
    pub setting: Option<String>,
    pub first_tile: Option<u32>,
    /// A core live-view label (`artwork::OVERLAY_LABELS`), for a status-row
    /// indicator: a label name such as `DATE`; with a setting, value n shows
    /// the nth label after it. `ratio` with `setting = "CORE.ASPECT"` shows
    /// the label of each Framing ratio.
    pub label: Option<String>,
}

#[derive(Debug, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ConditionSpec {
    pub setting: String,
    pub equals: Option<u32>,
    pub not_equals: Option<u32>,
}

#[derive(Debug, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AllConditions {
    pub all: Vec<ConditionSpec>,
}

#[derive(Debug, serde::Deserialize)]
#[serde(untagged)]
pub enum EnabledSpec {
    Condition(ConditionSpec),
    All(AllConditions),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum IndicatorPlacement {
    NativeSlot,
    StatusRow,
}

#[derive(Debug, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct IndicatorSpec {
    pub id: String,
    pub placement: IndicatorPlacement,
    pub slot: Option<String>,
    pub enabled: EnabledSpec,
    pub icon: IconSpec,
}

/// A `picture.plane` filter.
#[derive(Debug, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FilterSpec {
    /// The C function `void apply(PictureSet *, u32 value)`.
    pub apply: String,
    /// The setting whose value the filter applies: a key of `settings`, or a
    /// name of `uses`.
    pub setting: String,
    /// A second setting whose value must be nonzero for the filter to run.
    pub enabled_by: Option<String>,
    /// `frame` or `mark` (runtime/sdk/grkit.h: GRKIT_STAGE_*).
    pub stage: String,
}

#[derive(Debug, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LayerSpec {
    /// Optional setting conditions, shared with indicator declarations.
    pub enabled: Option<EnabledSpec>,
    /// The C function `void paint(const Surface *, u32 value)`.
    pub paint: String,
    /// The setting whose value the layer draws: a key of `settings`, or a
    /// name of `uses`. Without it, the value is 1.
    pub setting: Option<String>,
    pub order: u32,
    /// Off while DISP hides the native information.
    #[serde(default)]
    pub follow_disp: bool,
    /// On only while DISP shows the full information.
    #[serde(default)]
    pub full_disp: bool,
    /// Not on the ADJ canvas.
    #[serde(default)]
    pub live_only: bool,
    /// Also on the live view of movies, in its 16:9 area.
    #[serde(default)]
    pub movie: bool,
}

/// `text/<language>.toml`: the text of the page in one menu language.
#[derive(Debug, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct PageText {
    title: String,
    /// What the module does, in one short sentence without a period. The
    /// camera does not show it: the phone does, for a module that the camera
    /// does not have (`release_info`).
    description: Option<String>,
    /// One label for each value of the page setting. A page whose rows the
    /// core gives (`CORE_ROWS`) has none.
    #[serde(default)]
    rows: Vec<String>,
    /// The value in each root row summary, `<title><separator><value>`, if it
    /// is not the label. A summary has less room than a row.
    summaries: Option<Vec<String>>,
    /// The rows of the native settings page (`PageSpec::settings`) by key.
    #[serde(default)]
    settings: std::collections::BTreeMap<String, RowText>,
    #[serde(default)]
    children: std::collections::BTreeMap<String, ChildPageText>,
}

#[derive(Debug, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct ChildPageText {
    title: String,
}

/// The text of a row of the native settings page.
#[derive(Debug, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct RowText {
    label: String,
    /// The text of each value. The page setting uses the page rows instead.
    values: Option<Vec<String>>,
}

/// The capabilities whose pages get their rows from the core
/// (`runtime/sdk/grkit.h`: GRKIT_CHOICE_CORE_ROWS).
const CORE_ROWS: [&str; 3] = ["CORE.TONE", "CORE.RECIPE", "CORE.WIRELESS"];

/// The most UTF-16 units of one text (`runtime/grm_format.h`: GRM_TEXT_UNITS).
const TEXT_UNITS: usize = 64;
/// The width and height of a tile in pixels; a tile is RGBA
/// (`runtime/grm_format.h`: GRM_TILE_BYTES).
const TILE_SIDE: usize = 40;
/// The most rows of a choice page (`runtime/grm_format.h`: GRM_PAGE_ROWS).
const PAGE_ROWS: usize = 64;
/// The most values of a page with options: CORE.ROWS has a bit for each
/// (`runtime/manage.h`: MANAGE_OPTION_VALUES).
const OPTION_VALUES: usize = 16;
/// The largest layer order (`runtime/grm_format.h`: GRM_MAX_LAYER_ORDER).
const MAX_LAYER_ORDER: u32 = 0xffff;

fn c_name(name: &str) -> Result<&str> {
    ensure!(
        !name.is_empty()
            && !name.starts_with(|c: char| c.is_ascii_digit())
            && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_'),
        "{name:?} is not a C name"
    );
    Ok(name)
}

fn valid_key(key: &str) -> bool {
    (1..=15).contains(&key.len())
        && key
            .bytes()
            .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit() || b == b'_')
}

/// A UTF-16 C array with its NUL.
fn utf16(text: &str) -> Result<String> {
    let units: Vec<u16> = text.encode_utf16().collect();
    ensure!(
        units.len() <= TEXT_UNITS,
        "The text {text:?} is longer than {TEXT_UNITS} UTF-16 units"
    );
    let mut out = String::from("{");
    for unit in units.iter().chain([&0]) {
        write!(out, "{unit},")?;
    }
    out.push('}');
    Ok(out)
}

fn read_toml<T: serde::de::DeserializeOwned>(path: &Path) -> Result<T> {
    toml::from_str(&fs::read_to_string(path).with_context(|| format!("Read {}", path.display()))?)
        .with_context(|| format!("Read {}", path.display()))
}

fn text_path(directory: &Path, language: Language) -> PathBuf {
    directory.join(format!("text/{}.toml", language.code()))
}

/// The page text of `language` and its path: the English text for a language
/// without a file. Each text must be one that the camera's font of that
/// language draws.
fn read_text(directory: &Path, language: Language) -> Result<(PathBuf, PageText)> {
    let mut path = text_path(directory, language);
    if !path.exists() {
        path = text_path(directory, Language::English);
    }
    let text: PageText = read_toml(&path)?;
    let rows = text
        .settings
        .values()
        .flat_map(|row| std::iter::once(&row.label).chain(row.values.iter().flatten()));
    for item in std::iter::once(&text.title)
        .chain(&text.rows)
        .chain(text.summaries.iter().flatten())
        .chain(rows)
        .chain(text.children.values().map(|child| &child.title))
    {
        if let Some(c) = language.undrawable(item) {
            bail!(
                "{}: the camera cannot draw {c:?} of {item:?}",
                path.display()
            );
        }
    }
    Ok((path, text))
}

/// The names `<prefix>_<language index>` of a text in each language, in the
/// order of `Language::ALL`.
fn per_language(prefix: String) -> impl Iterator<Item = String> {
    (0..Language::ALL.len()).map(move |l| format!("{prefix}_{l}"))
}

/// A C array of pointers to UTF-16 texts.
fn text_table(c: &mut String, name: &str, texts: impl Iterator<Item = String>) -> Result<()> {
    writeln!(
        c,
        "static const u16 *const {name}[] = {{{}}};",
        texts.collect::<Vec<_>>().join(",")
    )?;
    Ok(())
}

/// An entry of `GrkitModule.registrations`.
fn registration(point: &str, implementation: &str) -> String {
    format!("{{.point = {point}, .impl = &{implementation}}}")
}

/// Add to `info` what the source of the module in `directory` gives a phone:
/// its title and description by language code, and its tile.
pub fn release_info(
    directory: &Path,
    info: &mut grkit_core::release_index::ModuleInfo,
) -> Result<()> {
    use grkit_core::release_index::{MODULE_DESCRIPTION_CHARS, MODULE_ICON_BYTES};
    for language in Language::ALL {
        let (path, text) = read_text(directory, language)?;
        let code = language.code().to_owned();
        if let Some(description) = text.description {
            ensure!(
                description.chars().count() <= MODULE_DESCRIPTION_CHARS,
                "{}: a description has at most {MODULE_DESCRIPTION_CHARS} characters",
                path.display()
            );
            info.descriptions.insert(code.clone(), description);
        }
        info.titles.insert(code, text.title);
    }
    let manifest: Manifest = read_toml(&directory.join("module.toml"))?;
    if let Some(tile) = manifest.tiles.first() {
        let path = directory.join(tile);
        info.icon = fs::read(&path).with_context(|| format!("Read {}", path.display()))?;
        ensure!(
            info.icon.len() <= MODULE_ICON_BYTES,
            "{} has more than {MODULE_ICON_BYTES} bytes",
            path.display()
        );
    }
    Ok(())
}

/// Read `module.toml` in `directory`, check it, and generate the C file of the
/// descriptor and the header of the setting handles. Return the manifest,
/// the generated C, and the header.
pub fn generate(directory: &Path) -> Result<(Manifest, String, String)> {
    let manifest: Manifest = read_toml(&directory.join("module.toml"))?;
    let m = &manifest;
    validate(m)?;
    // Check every tile now; build_manifest adds them to the module file.
    read_tiles(directory, m)?;
    let header = header(m)?;
    let mut c = String::from(
        "/* Generated by grkit module build from module.toml. Do not edit. */\n#include \"grkit.h\"\n",
    );
    let mut registrations = Vec::new();
    if let Some(page) = &m.page {
        // The core sets a live capability: no page row changes it.
        let rows = std::iter::once(&page.setting)
            .chain(&page.settings)
            .chain(page.children.iter().flat_map(|child| &child.settings));
        for name in rows {
            ensure!(
                !grkit_core::capabilities::CAPABILITIES
                    .iter()
                    .any(|capability| {
                        capability.name() == *name
                            && matches!(capability.state, grkit_core::capabilities::State::Live(_))
                    }),
                "{name} is set by the core, so no page shows it"
            );
        }
        if page.kind != PageKind::Group {
            ensure!(page.children.is_empty(), "Only a group page has children");
        }
        ensure!(
            page.off_icon.is_none()
                || (page.kind == PageKind::Choice
                    && !page.off_row
                    && !CORE_ROWS.contains(&page.setting.as_str())),
            "Only a choice page without off_row has an off_icon"
        );
        ensure!(
            page.fn_cycle.is_none()
                || (page.kind == PageKind::Choice && !CORE_ROWS.contains(&page.setting.as_str())),
            "Only a choice page with its own rows has an fn_cycle"
        );
        if page.kind == PageKind::Group {
            group_page(directory, m, page, &mut c)?;
        } else if page.kind == PageKind::Settings {
            settings_page(directory, m, page, &mut c)?;
        } else if CORE_ROWS.contains(&page.setting.as_str()) {
            core_page(directory, m, page, &mut c)?;
        } else {
            choice_page(directory, m, page, &mut c)?;
        }
        registrations.push(registration("GRKIT_POINT_MENU_PAGE", "page"));
        for i in 0..page.children.len() {
            registrations.push(registration(
                "GRKIT_POINT_MENU_PAGE",
                &format!("page_child_{i}"),
            ));
        }
    }
    registrations.extend(layers(m, &mut c)?);
    registrations.extend(indicators(m, &mut c)?);
    registrations.extend(filters(m, &mut c)?);
    registrations.extend(subscriber(m, &mut c)?);
    ensure!(
        !registrations.is_empty(),
        "module.toml has no page, layer, indicator, filter, or events"
    );
    ensure!(
        registrations.len() <= 16,
        "A module has at most 16 registrations"
    );
    descriptor(m, &registrations, &mut c)?;
    Ok((manifest, c, header))
}

/// Check the fields of the manifest that refer to no other file.
fn validate(m: &Manifest) -> Result<()> {
    ensure!(
        grkit_core::grm::valid_id(&m.id),
        "Invalid module ID {:?}",
        m.id
    );
    ensure!(
        m.order <= grkit_core::grm::MAX_ORDER,
        "order must be 0 to {}",
        grkit_core::grm::MAX_ORDER
    );
    for (i, setting) in m.settings.iter().enumerate() {
        ensure!(
            valid_key(&setting.key),
            "Invalid setting key {:?}",
            setting.key
        );
        ensure!(
            (1..=grkit_core::runtime::MODULE_SETTING_VALUES as u32).contains(&setting.values),
            "Setting {} needs 1 to {} values",
            setting.key,
            grkit_core::runtime::MODULE_SETTING_VALUES
        );
        ensure!(
            setting.default < setting.values,
            "Setting {} default is outside its values",
            setting.key
        );
        ensure!(
            m.settings[..i].iter().all(|s| s.key != setting.key),
            "Setting {} is twice in module.toml",
            setting.key
        );
        if let Some(order) = &setting.order {
            let mut sorted = order.clone();
            sorted.sort_unstable();
            ensure!(
                setting.values as usize <= PAGE_ROWS
                    && sorted.iter().copied().eq(0..setting.values),
                "The order of setting {} lists each of its values once",
                setting.key
            );
        }
    }
    // A page needs its first row on every camera.
    let color_only = |name: &str| m.settings.iter().any(|s| s.key == name && s.color_only);
    if let Some(page) = &m.page {
        let first = page_first(page);
        if let Some(order) = &page.order {
            let capability = first.and_then(|name| {
                grkit_core::capabilities::CAPABILITIES
                    .iter()
                    .find(|capability| capability.name() == name)
            });
            let mut sorted = order.clone();
            sorted.sort_unstable();
            ensure!(
                capability.is_some_and(|capability| capability.values as usize <= PAGE_ROWS
                    && sorted.iter().copied().eq(0..capability.values)),
                "The order of the page is for a first row of a core setting, and lists each of its values once"
            );
        }
        let children = page
            .children
            .iter()
            .filter_map(|child| child.settings.first().map(String::as_str));
        for name in first.into_iter().chain(children) {
            ensure!(
                !color_only(name),
                "Setting {name} is color_only, so it cannot be the first row of a page"
            );
        }
    }
    ensure!(
        m.uses.len() <= grkit_core::runtime::MODULE_USES,
        "A module uses at most {} settings",
        grkit_core::runtime::MODULE_USES
    );
    for name in &m.uses {
        let full = name.strip_prefix('?').unwrap_or(name);
        let (module, key) = full
            .split_once('.')
            .context("A used setting is MODULE.KEY")?;
        ensure!(
            grkit_core::grm::valid_id(module) && valid_key(key),
            "Invalid used setting {name:?}"
        );
    }
    // INSTALL takes at most this many tiles from one module, and 128 from
    // all modules together (MODULE_TILES_MAX).
    ensure!(
        m.tiles.len() <= grkit_core::grm::MAX_TILES,
        "More than {} tiles",
        grkit_core::grm::MAX_TILES
    );
    Ok(())
}

/// The RGBA pixels of the tiles, one tile after the other.
fn read_tiles(directory: &Path, m: &Manifest) -> Result<Vec<u8>> {
    let mut tiles = Vec::new();
    for tile in &m.tiles {
        let path = directory.join(tile);
        let (width, height, rgba) = grkit_core::png::decode_rgba8(
            &fs::read(&path).with_context(|| format!("Read {}", path.display()))?,
        )
        .with_context(|| format!("Read {}", path.display()))?;
        ensure!(
            width == TILE_SIDE && height == TILE_SIDE,
            "{tile} is not {TILE_SIDE} x {TILE_SIDE} pixels"
        );
        tiles.extend(rgba);
    }
    Ok(tiles)
}

/// The header of the setting handles, which the module sources include.
fn header(m: &Manifest) -> Result<String> {
    let mut header = format!(
        "/* Generated by grkit module build from module.toml. Do not edit. */\n#ifndef GRKIT_MODULE_{id}_H\n#define GRKIT_MODULE_{id}_H\n#include \"grkit.h\"\n",
        id = m.id
    );
    for (i, setting) in m.settings.iter().enumerate() {
        writeln!(header, "#define SETTING_{} GRKIT_SETTING({i})", setting.key)?;
    }
    for (i, name) in m.uses.iter().enumerate() {
        let full = name.strip_prefix('?').unwrap_or(name);
        writeln!(
            header,
            "#define USED_{} GRKIT_USED({i})",
            full.replace('.', "_")
        )?;
    }
    header.push_str("#endif\n");
    Ok(header)
}

/// The C reference of a setting of a page, a layer, or a filter (GRKIT_USE in
/// runtime/sdk/grkit.h): its own setting by key, or a used setting by its
/// full name. Also the number of values of an own setting.
fn setting_reference(m: &Manifest, name: &str) -> Result<(String, Option<usize>)> {
    if let Some(index) = m.settings.iter().position(|s| s.key == name) {
        return Ok((index.to_string(), Some(m.settings[index].values as usize)));
    }
    let index = m
        .uses
        .iter()
        .position(|used| used.strip_prefix('?').unwrap_or(used) == name)
        .with_context(|| format!("module.toml has no setting {name} and does not use it"))?;
    Ok((format!("GRKIT_USE({index})"), None))
}

/// The page of a capability in `CORE_ROWS`: the core gives the rows, so the
/// page has only its title.
fn core_page(directory: &Path, m: &Manifest, page: &PageSpec, c: &mut String) -> Result<()> {
    let (setting, _) = setting_reference(m, &page.setting)?;
    ensure!(
        !page.off_row
            && page.settings.is_empty()
            && page.abbreviations.is_empty()
            && page.orders.is_empty(),
        "A page of {} has no off_row, settings, abbreviations, or orders",
        page.setting
    );
    // The options turn the effects or the recipes on or off for ADJ.
    ensure!(
        !page.options || page.setting == "CORE.TONE" || page.setting == "CORE.RECIPE",
        "A page of {} has no options",
        page.setting
    );
    for (l, language) in Language::ALL.into_iter().enumerate() {
        let (path, text) = read_text(directory, language)?;
        ensure!(
            text.rows.is_empty()
                && text.summaries.is_none()
                && text.settings.is_empty()
                && text.children.is_empty(),
            "{}: the core gives the rows of {}, so the text has only the title",
            path.display(),
            page.setting
        );
        writeln!(c, "static const u16 title_{l}[] = {};", utf16(&text.title)?)?;
    }
    text_table(c, "page_title", per_language("title".to_owned()))?;
    let flags = if page.options {
        "GRKIT_CHOICE_CORE_ROWS | GRKIT_CHOICE_OPTIONS"
    } else if page.setting == "CORE.WIRELESS" {
        // ADJ has no place for the rows of this page.
        "GRKIT_CHOICE_CORE_ROWS | GRKIT_PAGE_MENU_ONLY"
    } else {
        "GRKIT_CHOICE_CORE_ROWS"
    };
    writeln!(
        c,
        "static const GrkitPage page = {{.size = sizeof(GrkitPage), .kind = GRKIT_PAGE_CHOICE, .setting = {setting}, .flags = {flags}, .title = page_title}};"
    )?;
    Ok(())
}

/// A row of the native settings page of a choice page.
struct SettingRow {
    key: String,
    /// The C reference of the setting (`setting_reference`).
    reference: String,
    values: usize,
    /// The order of the values of a later row (`GrkitPage.row_orders`): that
    /// of its setting, or for a core setting that of `PageSpec.orders`.
    /// The first row has the order of the page (`page_order`).
    order: Option<Vec<u32>>,
    /// The abbreviations of the values of a later row
    /// (`GrkitPage.row_abbreviations`).
    abbreviations: Option<Vec<String>>,
}

/// An ADJ entry that opens its native settings directly, without a choice page.
fn settings_page(directory: &Path, m: &Manifest, page: &PageSpec, c: &mut String) -> Result<()> {
    ensure!(
        page.setting.is_empty() && !page.off_row && !page.options,
        "A settings page has no setting, off_row, or options"
    );
    let first = page
        .settings
        .first()
        .context("A settings page needs at least one row")?;
    ensure!(!m.tiles.is_empty(), "A settings page needs a module tile");
    let (setting, own_values) = setting_reference(m, first)?;
    let values = match own_values {
        Some(values) => values,
        None => used_values(directory, first)?,
    };
    let rows = setting_rows(directory, m, page, &setting, values)?;
    for (l, language) in Language::ALL.into_iter().enumerate() {
        let (path, text) = read_text(directory, language)?;
        ensure!(
            text.rows.is_empty() && text.summaries.is_none() && text.children.is_empty(),
            "{}: a settings page has no choice rows, summaries, or child titles",
            path.display()
        );
        writeln!(c, "static const u16 title_{l}[] = {};", utf16(&text.title)?)?;
        setting_text(&path, &text, &rows, l, c)?;
    }
    text_table(c, "page_title", per_language("title".to_owned()))?;
    let settings = setting_row_tables(&rows, c)?;
    let order = page_order(m, first, "page_order", c)?;
    writeln!(c, "static const GrkitPage page = {{.size = sizeof(GrkitPage), .kind = GRKIT_PAGE_SETTINGS, .setting = {setting}, .title = page_title, .rows = {values}{settings}{order}}};")?;
    Ok(())
}

/// A group has one ADJ entry and one native settings page for each child.
fn group_page(directory: &Path, m: &Manifest, page: &PageSpec, c: &mut String) -> Result<()> {
    ensure!(
        page.setting.is_empty() && page.settings.is_empty() && !page.off_row && !page.options,
        "A group page has no setting, settings, off_row, or options"
    );
    ensure!(
        page.abbreviations.is_empty() && page.orders.is_empty(),
        "A group page has no abbreviations or orders; a child has its own abbreviations"
    );
    ensure!(
        (1..=4).contains(&page.children.len()),
        "A group page needs 1 to 4 children"
    );
    ensure!(
        m.tiles.len() > page.children.len(),
        "A group page needs a module tile and one tile for each child"
    );
    let mut children = Vec::new();
    for (i, child) in page.children.iter().enumerate() {
        ensure!(valid_key(&child.key), "Invalid child key {:?}", child.key);
        ensure!(
            page.children[..i]
                .iter()
                .all(|other| other.key != child.key),
            "Child {} is twice in module.toml",
            child.key
        );
        let first = child
            .settings
            .first()
            .with_context(|| format!("Child {} needs at least one settings row", child.key))?;
        ensure!(
            !m.uses
                .iter()
                .any(|name| name.strip_prefix('?') == Some(first.as_str())),
            "Child {} cannot start with an optional setting",
            child.key
        );
        let (setting, own_values) = setting_reference(m, first)?;
        let values = match own_values {
            Some(values) => values,
            None => used_values(directory, first)?,
        };
        ensure!(
            (2..=PAGE_ROWS).contains(&values),
            "Child {} must start with a setting of 2 to {PAGE_ROWS} values, the first Off",
            child.key
        );
        let child_page = PageSpec {
            kind: PageKind::Settings,
            setting: String::new(),
            off_row: false,
            settings: child.settings.clone(),
            options: false,
            children: Vec::new(),
            off_icon: None,
            fn_cycle: None,
            order: None,
            orders: Orders::new(),
            abbreviations: child.abbreviations.clone(),
        };
        let rows = setting_rows(directory, m, &child_page, &setting, values)?;
        children.push((setting, values, rows));
    }
    ensure!(
        children
            .iter()
            .map(|(_, _, rows)| rows.len())
            .sum::<usize>()
            <= grkit_core::runtime::MODULE_SETTING_ROWS,
        "The children of a group page have at most {} settings rows in all",
        grkit_core::runtime::MODULE_SETTING_ROWS
    );
    let keys: std::collections::BTreeSet<_> = children
        .iter()
        .flat_map(|(_, _, rows)| rows.iter().map(|row| &row.key))
        .collect();
    for (l, language) in Language::ALL.into_iter().enumerate() {
        let (path, text) = read_text(directory, language)?;
        ensure!(
            text.rows.is_empty() && text.summaries.is_none(),
            "{}: a group page has no choice rows or summaries",
            path.display()
        );
        ensure!(
            text.children.len() == page.children.len(),
            "{} must name the text of each group child",
            path.display()
        );
        ensure!(
            text.settings
                .keys()
                .collect::<std::collections::BTreeSet<_>>()
                == keys,
            "{} must name the text of each group setting",
            path.display()
        );
        writeln!(c, "static const u16 title_{l}[] = {};", utf16(&text.title)?)?;
        for (i, (child, (_, _, rows))) in page.children.iter().zip(&children).enumerate() {
            let title = &text
                .children
                .get(&child.key)
                .with_context(|| format!("{} has no [children.{}]", path.display(), child.key))?
                .title;
            writeln!(
                c,
                "static const u16 child_{i}_title_{l}[] = {};",
                utf16(title)?
            )?;
            native_setting_text(&path, &text, rows, l, &format!("child_{i}_"), c)?;
        }
    }
    text_table(c, "page_title", per_language("title".to_owned()))?;
    for (i, (setting, values, rows)) in children.iter().enumerate() {
        text_table(
            c,
            &format!("child_{i}_page_title"),
            per_language(format!("child_{i}_title")),
        )?;
        let settings = native_setting_tables(rows, &format!("child_{i}_"), c)?;
        let icon = if let Some(spec) = &page.children[i].icon {
            let name = format!("child_{i}_icon");
            icon(m, spec, &name, false, c)?;
            format!(", .icon = &{name}")
        } else {
            String::new()
        };
        let order = page_order(
            m,
            &page.children[i].settings[0],
            &format!("child_{i}_order"),
            c,
        )?;
        writeln!(c, "static const GrkitPage page_child_{i} = {{.size = sizeof(GrkitPage), .kind = GRKIT_PAGE_SETTINGS, .setting = {setting}, .flags = GRKIT_PAGE_MENU_ONLY, .title = child_{i}_page_title, .rows = {values}{settings}{icon}{order}}};")?;
    }
    writeln!(
        c,
        "static const GrkitPage *const page_children[] = {{{}}};",
        (0..children.len())
            .map(|i| format!("&page_child_{i}"))
            .collect::<Vec<_>>()
            .join(", ")
    )?;
    writeln!(c, "static const GrkitPage page = {{.size = sizeof(GrkitPage), .kind = GRKIT_PAGE_GROUP, .setting = GRKIT_NO_SETTING, .title = page_title, .rows = {}, .children = page_children}};", children.len())?;
    Ok(())
}

/// The descriptor of the icon of the Off row, and the field that names it.
fn off_icon(m: &Manifest, page: &PageSpec, c: &mut String) -> Result<&'static str> {
    let Some(spec) = &page.off_icon else {
        return Ok("");
    };
    icon(m, spec, "page_off_icon", false, c)?;
    Ok(", .icon = &page_off_icon")
}

/// A choice page: a row with a tile and a label for each value of its
/// setting, and the rows of its native settings page.
fn choice_page(directory: &Path, m: &Manifest, page: &PageSpec, c: &mut String) -> Result<()> {
    // A used setting has one value for each row of the English text. The
    // installer checks that number.
    let (setting, own_values) = setting_reference(m, &page.setting)?;
    let values = match own_values {
        Some(values) => values,
        None => read_toml::<PageText>(&text_path(directory, Language::ALL[0]))?
            .rows
            .len(),
    };
    ensure!(
        (1..=PAGE_ROWS).contains(&values),
        "A choice page has 1 to {PAGE_ROWS} rows"
    );
    ensure!(
        m.tiles.len() >= values,
        "A choice page needs a tile for each value"
    );
    ensure!(
        !page.options || page.off_row,
        "A page with options has an Off row, which stays on"
    );
    ensure!(
        !page.options || values <= OPTION_VALUES,
        "A page with options has at most {OPTION_VALUES} values"
    );
    let fn_cycle = fn_cycle(m, page, values)?;
    let rows = setting_rows(directory, m, page, &setting, values)?;
    for (l, language) in Language::ALL.into_iter().enumerate() {
        choice_text(directory, page, values, &rows, l, language, c)?;
    }
    text_table(c, "page_title", per_language("title".to_owned()))?;
    text_table(
        c,
        "page_summaries",
        (0..values).flat_map(|row| per_language(format!("summary_{row}"))),
    )?;
    text_table(
        c,
        "page_labels",
        (0..values).flat_map(|row| per_language(format!("label_{row}"))),
    )?;
    let settings = setting_row_tables(&rows, c)?;
    let flags = match (page.off_row, page.options) {
        (true, true) => "GRKIT_CHOICE_OFF_ROW | GRKIT_CHOICE_OPTIONS",
        (true, false) => "GRKIT_CHOICE_OFF_ROW",
        _ => "0",
    };
    let off_icon = off_icon(m, page, c)?;
    let order = page_order(m, &page.setting, "page_order", c)?;
    writeln!(
        c,
        "static const GrkitPage page = {{.size = sizeof(GrkitPage), .kind = GRKIT_PAGE_CHOICE, .setting = {setting}, .flags = {flags}, .title = page_title, .summaries = page_summaries, .labels = page_labels, .rows = {values}{settings}{off_icon}{fn_cycle}{order}}};"
    )?;
    Ok(())
}

/// The order of the values of page setting `name` (`GrkitPage.order`), and
/// the field that names it. Only a setting of the module has one.
fn page_order(m: &Manifest, name: &str, table: &str, c: &mut String) -> Result<String> {
    let own = m
        .settings
        .iter()
        .find(|setting| setting.key == name)
        .and_then(|setting| setting.order.as_ref());
    let first = m
        .page
        .as_ref()
        .filter(|page| page_first(page) == Some(name));
    let Some(order) = own.or(first.and_then(|page| page.order.as_ref())) else {
        return Ok(String::new());
    };
    let values = order
        .iter()
        .map(u32::to_string)
        .collect::<Vec<_>>()
        .join(", ");
    writeln!(c, "static const u8 {table}[] = {{{values}}};")?;
    Ok(format!(", .order = {table}"))
}

/// The setting of the first row of a page, or None for a group.
fn page_first(page: &PageSpec) -> Option<&str> {
    match page.kind {
        PageKind::Choice => Some(page.setting.as_str()),
        PageKind::Settings => page.settings.first().map(String::as_str),
        PageKind::Group => None,
    }
}

/// The Fn fields of a choice page with `values` rows: the value of the row
/// and the setting that Fn steps on it. The installer checks the values of a
/// used setting.
fn fn_cycle(m: &Manifest, page: &PageSpec, values: usize) -> Result<String> {
    let Some(spec) = &page.fn_cycle else {
        return Ok(String::new());
    };
    ensure!(
        spec.value > 0 && (spec.value as usize) < values,
        "fn_cycle names a value of the page other than Off (1 to {})",
        values - 1
    );
    ensure!(
        spec.setting != page.setting,
        "fn_cycle names a setting other than the page setting"
    );
    let (reference, count) = setting_reference(m, &spec.setting)?;
    ensure!(
        count.is_none_or(|count| count >= 2),
        "fn_cycle names a setting with at least 2 values"
    );
    Ok(format!(
        ", .fn_value = {}, .fn_setting = {reference}",
        spec.value
    ))
}

/// The rows of the native settings page. Row 0 is the page setting, also a
/// used one such as CORE.ASPECT: its values are the rows of the page. The
/// other rows are settings of the module or used settings. Each row has at
/// most NATIVE_SETTING_VALUES values; a row with more values than a native
/// value page holds lists them as a long list (runtime/menu_settings.h:
/// settings_long). INSTALL writes the handle of each row, and leaves out the
/// row of an optional used setting that the camera does not have.
fn setting_rows(
    directory: &Path,
    m: &Manifest,
    page: &PageSpec,
    setting: &str,
    values: usize,
) -> Result<Vec<SettingRow>> {
    ensure!(
        page.settings.len() <= grkit_core::runtime::NATIVE_SETTING_ROWS,
        "A page has at most {} rows of a native settings page",
        grkit_core::runtime::NATIVE_SETTING_ROWS
    );
    for key in page.abbreviations.keys() {
        ensure!(
            page.settings.iter().skip(1).any(|row| row == key),
            "abbreviations names {key}, which is not a later settings row of the page"
        );
    }
    for (key, order) in &page.orders {
        let capability = grkit_core::capabilities::CAPABILITIES
            .iter()
            .find(|capability| capability.name() == *key);
        let mut sorted = order.clone();
        sorted.sort_unstable();
        ensure!(
            page.settings.iter().skip(1).any(|row| row == key)
                && capability
                    .is_some_and(|capability| sorted.iter().copied().eq(0..capability.values)),
            "orders names {key}: it is for a later settings row of a core setting, and lists each of its values once"
        );
    }
    let mut rows = Vec::new();
    for (i, key) in page.settings.iter().enumerate() {
        ensure!(
            !page.settings[..i].contains(key),
            "A native settings page names {key} twice"
        );
        let mut order = None;
        let (reference, count) = if i == 0 {
            ensure!(
                page.kind == PageKind::Settings || key == &page.setting,
                "The first native settings row is the page setting"
            );
            (setting.to_owned(), values)
        } else if let Some(index) = m.settings.iter().position(|s| &s.key == key) {
            order.clone_from(&m.settings[index].order);
            (index.to_string(), m.settings[index].values as usize)
        } else {
            let (reference, _) = setting_reference(m, key).with_context(|| {
                format!("A native settings row names {key}, which the module neither has nor uses")
            })?;
            order = page.orders.get(key).cloned();
            (reference, used_values(directory, key)?)
        };
        ensure!(
            count <= grkit_core::runtime::NATIVE_SETTING_VALUES,
            "A native settings row has at most {} values",
            grkit_core::runtime::NATIVE_SETTING_VALUES
        );
        // The first row has the icons of the page (runtime/module_link.h).
        let abbreviations = page.abbreviations.get(key).filter(|_| i > 0).cloned();
        if let Some(abbreviations) = &abbreviations {
            check_abbreviations(key, abbreviations, count)?;
        }
        rows.push(SettingRow {
            key: key.clone(),
            reference,
            values: count,
            order,
            abbreviations,
        });
    }
    Ok(rows)
}

/// The number of values of a used setting in a settings row: that of a
/// capability of the core, else the number of its value texts in English.
/// INSTALL checks it against the setting.
fn used_values(directory: &Path, key: &str) -> Result<usize> {
    if let Some(capability) = grkit_core::capabilities::CAPABILITIES
        .iter()
        .find(|capability| capability.name() == *key)
    {
        ensure!(
            capability.values > 0,
            "{key} cannot be a native settings row"
        );
        return Ok(capability.values as usize);
    }
    let path = text_path(directory, Language::ALL[0]);
    let text: PageText = read_toml(&path)?;
    text.settings
        .get(key)
        .and_then(|row| row.values.as_ref())
        .map(Vec::len)
        .with_context(|| format!("{} gives no values of {key}", path.display()))
}

/// The texts of a choice page in the language with index `l`: the title, a
/// label and a root row summary for each value, and the label and the values
/// of each native settings row.
fn choice_text(
    directory: &Path,
    page: &PageSpec,
    values: usize,
    rows: &[SettingRow],
    l: usize,
    language: Language,
    c: &mut String,
) -> Result<()> {
    let (path, text) = read_text(directory, language)?;
    ensure!(
        text.children.is_empty(),
        "{}: only a group page has child titles",
        path.display()
    );
    ensure!(
        text.rows.len() == values,
        "{} has {} rows, and {} has {values} values",
        path.display(),
        text.rows.len(),
        page.setting
    );
    let summary_values = text.summaries.as_ref().unwrap_or(&text.rows);
    ensure!(
        summary_values.len() == values,
        "{} has {} summaries, and {} has {values} values",
        path.display(),
        summary_values.len(),
        page.setting
    );
    writeln!(c, "static const u16 title_{l}[] = {};", utf16(&text.title)?)?;
    let separator = grkit_core::menu_text::separator(language);
    for (row, (label, value)) in text.rows.iter().zip(summary_values).enumerate() {
        writeln!(c, "static const u16 label_{row}_{l}[] = {};", utf16(label)?)?;
        writeln!(
            c,
            "static const u16 summary_{row}_{l}[] = {};",
            utf16(&format!("{}{separator}{value}", text.title))?
        )?;
    }
    setting_text(&path, &text, rows, l, c)
}

fn setting_text(
    path: &Path,
    text: &PageText,
    rows: &[SettingRow],
    l: usize,
    c: &mut String,
) -> Result<()> {
    ensure!(
        text.settings.len() == rows.len(),
        "{} names the text of {} native settings rows, and the page has {}",
        path.display(),
        text.settings.len(),
        rows.len()
    );
    native_setting_text(path, text, rows, l, "", c)
}

fn native_setting_text(
    path: &Path,
    text: &PageText,
    rows: &[SettingRow],
    l: usize,
    prefix: &str,
    c: &mut String,
) -> Result<()> {
    for (r, row) in rows.iter().enumerate() {
        let key = &row.key;
        let row_text = text
            .settings
            .get(key)
            .with_context(|| format!("{} has no [settings.{key}]", path.display()))?;
        writeln!(
            c,
            "static const u16 {prefix}row_{r}_{l}[] = {};",
            utf16(&row_text.label)?
        )?;
        let texts = match (&row_text.values, r) {
            (Some(texts), _) => texts,
            (None, 0) => &text.rows,
            (None, _) => bail!("{} gives no values of {key}", path.display()),
        };
        ensure!(
            texts.len() == row.values,
            "{} has {} values of {key}, and {key} has {}",
            path.display(),
            texts.len(),
            row.values
        );
        for (v, value) in texts.iter().enumerate() {
            writeln!(
                c,
                "static const u16 {prefix}row_{r}_{v}_{l}[] = {};",
                utf16(value)?
            )?;
        }
    }
    Ok(())
}

/// The tables of the native settings rows (`GrkitSettingRow`). Return the
/// fields of `GrkitPage` that refer to them, empty without rows.
fn setting_row_tables(rows: &[SettingRow], c: &mut String) -> Result<String> {
    native_setting_tables(rows, "", c)
}

/// The abbreviations of a settings row with `count` values: one for each
/// value, each different, of 1 to 4 characters of 0-9 and A-Z, the caption
/// glyphs of the core, of which four fit a list tile
/// (`runtime/recipe_card.h: card_caption`).
fn check_abbreviations(key: &str, abbreviations: &[String], count: usize) -> Result<()> {
    ensure!(
        abbreviations.len() == count,
        "The abbreviations of {key} need one for each of its {count} values"
    );
    for (i, text) in abbreviations.iter().enumerate() {
        ensure!(
            (1..=4).contains(&text.len())
                && text
                    .bytes()
                    .all(|c| c.is_ascii_digit() || c.is_ascii_uppercase()),
            "The abbreviation {text:?} of {key} needs 1 to 4 characters of 0-9 and A-Z"
        );
        ensure!(
            !abbreviations[..i].contains(text),
            "The abbreviations of {key} name {text:?} twice"
        );
    }
    Ok(())
}

fn native_setting_tables(rows: &[SettingRow], prefix: &str, c: &mut String) -> Result<String> {
    for (r, row) in rows.iter().enumerate() {
        text_table(
            c,
            &format!("{prefix}row_{r}_label"),
            per_language(format!("{prefix}row_{r}")),
        )?;
        text_table(
            c,
            &format!("{prefix}row_{r}_values"),
            (0..row.values).flat_map(move |v| per_language(format!("{prefix}row_{r}_{v}"))),
        )?;
    }
    if rows.is_empty() {
        return Ok(String::new());
    }
    let entries: Vec<_> = rows
        .iter()
        .enumerate()
        .map(|(r, row)| {
            format!(
                "{{.size = sizeof(GrkitSettingRow), .setting = {}, .label = {prefix}row_{r}_label, .values = {prefix}row_{r}_values}}",
                row.reference
            )
        })
        .collect();
    writeln!(
        c,
        "static const GrkitSettingRow {prefix}page_settings[] = {{{}}};",
        entries.join(", ")
    )?;
    let mut fields = format!(
        ", .setting_rows = {}, .settings = {prefix}page_settings",
        rows.len()
    );
    if rows.iter().any(|row| row.order.is_some()) {
        let mut orders = Vec::new();
        for (r, row) in rows.iter().enumerate() {
            let Some(order) = &row.order else {
                orders.push("0".to_owned());
                continue;
            };
            let values = order
                .iter()
                .map(u32::to_string)
                .collect::<Vec<_>>()
                .join(", ");
            writeln!(c, "static const u8 {prefix}row_{r}_order[] = {{{values}}};")?;
            orders.push(format!("{prefix}row_{r}_order"));
        }
        writeln!(
            c,
            "static const u8 *const {prefix}row_orders[] = {{{}}};",
            orders.join(", ")
        )?;
        write!(fields, ", .row_orders = {prefix}row_orders")?;
    }
    if rows.iter().any(|row| row.abbreviations.is_some()) {
        let mut tables = Vec::new();
        for (r, row) in rows.iter().enumerate() {
            let Some(abbreviations) = &row.abbreviations else {
                tables.push("0".to_owned());
                continue;
            };
            let words = abbreviations
                .iter()
                .map(|text| {
                    let mut units: Vec<String> = text.chars().map(|c| format!("'{c}'")).collect();
                    units.resize(4, "0".to_owned());
                    format!("GRKIT_ABBREVIATION({})", units.join(", "))
                })
                .collect::<Vec<_>>();
            writeln!(
                c,
                "static const u32 {prefix}row_{r}_abbreviations[] = {{{}}};",
                words.join(", ")
            )?;
            tables.push(format!("{prefix}row_{r}_abbreviations"));
        }
        writeln!(
            c,
            "static const u32 *const {prefix}row_abbreviations[] = {{{}}};",
            tables.join(", ")
        )?;
        write!(fields, ", .row_abbreviations = {prefix}row_abbreviations")?;
    }
    Ok(fields)
}

/// A used setting may have a runtime-defined value count. The installer
/// validates that count after resolving module dependencies.
fn known_setting_values(m: &Manifest, name: &str) -> Option<u32> {
    m.settings
        .iter()
        .find(|setting| setting.key == name)
        .map(|setting| setting.values)
        .or_else(|| {
            grkit_core::capabilities::CAPABILITIES
                .iter()
                .find(|capability| capability.name() == name && capability.values > 0)
                .map(|capability| capability.values)
        })
}

/// Generate a shared, context-independent icon descriptor.
/// The GrkitIcon `name`. `labels` allows a core label: only a status-row
/// indicator draws one.
fn icon(m: &Manifest, spec: &IconSpec, name: &str, labels: bool, c: &mut String) -> Result<()> {
    let (kind, setting, first_tile) = match (&spec.setting, spec.tile, spec.first_tile, &spec.label)
    {
        (_, _, _, Some(label)) => {
            ensure!(labels, "Only a status_row indicator shows a core label");
            ensure!(
                spec.tile.is_none() && spec.first_tile.is_none(),
                "A label icon has no tile or first_tile"
            );
            let first = |name: &str| -> Result<u32> {
                grkit_core::artwork::OVERLAY_LABELS[..grkit_core::artwork::MODULE_LABELS]
                    .iter()
                    .skip(1)
                    .position(|candidate| *candidate == name)
                    .map(|index| index as u32 + 1)
                    .with_context(|| format!("No core label {name:?}"))
            };
            match spec.setting.as_deref() {
                // Label n names Framing ratio n, the capture area of CORE.ASPECT n.
                Some("CORE.ASPECT") if label == "ratio" => {
                    let (setting, _) = setting_reference(m, "CORE.ASPECT")?;
                    ("GRKIT_ICON_LABEL", setting, 0)
                }
                // Value n shows the nth label after `label`.
                Some(key) => {
                    let (setting, _) = setting_reference(m, key)?;
                    let first = first(label)?;
                    let values = known_setting_values(m, key).with_context(|| {
                        format!("The values of {key} are unknown, so its labels cannot be checked")
                    })?;
                    ensure!(
                        first as usize + values as usize <= grkit_core::artwork::MODULE_LABELS,
                        "{key} has {values} values, more than the labels from {label:?}"
                    );
                    ("GRKIT_ICON_LABEL", setting, first)
                }
                None => (
                    "GRKIT_ICON_LABEL",
                    "GRKIT_NO_SETTING".to_owned(),
                    first(label)?,
                ),
            }
        }
        (None, Some(tile), None, None) => ("GRKIT_ICON_TILE", "GRKIT_NO_SETTING".to_owned(), tile),
        (Some(key), None, first_tile, None) => {
            let (setting, _) = setting_reference(m, key)?;
            if key == "CORE.TONE" {
                ensure!(first_tile.is_none(), "A CORE.TONE icon has no first_tile");
                ("GRKIT_ICON_TONE", setting, 0)
            } else {
                let first = first_tile.unwrap_or(0);
                if let Some(values) = known_setting_values(m, key) {
                    ensure!(
                        u64::from(first) + u64::from(values) <= m.tiles.len() as u64,
                        "Icon of {key} needs {values} tiles starting at {first}"
                    );
                }
                ("GRKIT_ICON_TILE", setting, first)
            }
        }
        _ => {
            anyhow::bail!("An icon has either tile or setting, with first_tile only for a setting")
        }
    };
    ensure!(
        kind != "GRKIT_ICON_TILE" || (first_tile as usize) < m.tiles.len(),
        "Icon tile {first_tile} is outside the module tiles"
    );
    writeln!(c, "static const GrkitIcon {name} = {{.size = sizeof(GrkitIcon), .kind = {kind}, .setting = {setting}, .first_tile = {first_tile}}};")?;
    Ok(())
}

/// Generate setting conditions shared by indicators and overlay layers.
fn conditions(m: &Manifest, enabled: &EnabledSpec, name: &str, c: &mut String) -> Result<usize> {
    let conditions = match enabled {
        EnabledSpec::Condition(condition) => std::slice::from_ref(condition),
        EnabledSpec::All(conditions) => conditions.all.as_slice(),
    };
    ensure!(
        (1..=4).contains(&conditions.len()),
        "Enabled needs 1 to 4 conditions"
    );
    writeln!(c, "static const GrkitCondition {name}[] = {{")?;
    for condition in conditions {
        let (setting, _) = setting_reference(m, &condition.setting)?;
        let (comparison, value) = match (condition.equals, condition.not_equals) {
            (Some(value), None) => ("GRKIT_CONDITION_EQUALS", value),
            (None, Some(value)) => ("GRKIT_CONDITION_NOT_EQUALS", value),
            _ => anyhow::bail!("An enabled condition has exactly one of equals or not_equals"),
        };
        if let Some(values) = known_setting_values(m, &condition.setting) {
            ensure!(
                value < values,
                "Enabled value {value} is outside setting {}",
                condition.setting
            );
        }
        writeln!(
            c,
            "{{.setting = {setting}, .comparison = {comparison}, .value = {value}}},"
        )?;
    }
    writeln!(c, "}};")?;
    Ok(conditions.len())
}

/// Viewfinder indicators are declarative registrations. The core owns
/// placement, display policy, and redraw; modules provide no paint callback.
fn indicators(m: &Manifest, c: &mut String) -> Result<Vec<String>> {
    let mut registrations = Vec::new();
    let mut slots = std::collections::BTreeSet::new();
    let mut ids = std::collections::BTreeSet::new();
    let mut status_rows = 0;
    let all_status_rows = m
        .indicators
        .iter()
        .filter(|indicator| matches!(indicator.placement, IndicatorPlacement::StatusRow))
        .count();
    for (i, indicator) in m.indicators.iter().enumerate() {
        ensure!(
            !indicator.id.is_empty()
                && indicator.id.len() <= 32
                && indicator
                    .id
                    .bytes()
                    .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_'),
            "Invalid indicator ID {:?}: use 1 to 32 lowercase letters, digits, or underscores",
            indicator.id
        );
        ensure!(
            ids.insert(&indicator.id),
            "Duplicate indicator ID {}",
            indicator.id
        );
        let (placement, slot) = match indicator.placement {
            IndicatorPlacement::NativeSlot => {
                ensure!(
                    indicator.slot.as_deref() == Some("image_control"),
                    "A native_slot indicator needs slot = image_control"
                );
                ensure!(
                    slots.insert("image_control"),
                    "More than one indicator uses image_control"
                );
                ("GRKIT_INDICATOR_NATIVE_SLOT", "GRKIT_SLOT_IMAGE_CONTROL")
            }
            IndicatorPlacement::StatusRow => {
                ensure!(
                    indicator.slot.is_none(),
                    "A status_row indicator has no slot"
                );
                status_rows += 1;
                ensure!(
                    status_rows <= 6,
                    "At most 6 status_row indicators fit the viewfinder"
                );
                ("GRKIT_INDICATOR_STATUS_ROW", "0")
            }
        };
        let count = conditions(
            m,
            &indicator.enabled,
            &format!("indicator_{i}_conditions"),
            c,
        )?;
        icon(
            m,
            &indicator.icon,
            &format!("indicator_{i}_icon"),
            matches!(indicator.placement, IndicatorPlacement::StatusRow),
            c,
        )?;
        writeln!(c, "static const GrkitIndicator indicator_{i} = {{.size = sizeof(GrkitIndicator), .placement = {placement}, .slot = {slot}, .condition_count = {}, .conditions = indicator_{i}_conditions, .icon = &indicator_{i}_icon}};", count)?;
        // GRKit 1.8 refuses an update with more than 8 icons that it counts. A
        // module with more than two needs ABI 2.17 in any case, so it counts as
        // one icon only.
        let more = matches!(indicator.placement, IndicatorPlacement::StatusRow)
            && status_rows > 1
            && all_status_rows > 2;
        let point = if more {
            "GRKIT_POINT_MORE_INDICATOR"
        } else {
            "GRKIT_POINT_VIEWFINDER_INDICATOR"
        };
        registrations.push(registration(point, &format!("indicator_{i}")));
    }
    Ok(registrations)
}

/// The overlay layers (`GrkitLayer`). Return their registrations.
fn layers(m: &Manifest, c: &mut String) -> Result<Vec<String>> {
    let mut registrations = Vec::new();
    for (i, layer) in m.layers.iter().enumerate() {
        let paint = c_name(&layer.paint)?;
        ensure!(
            layer.order <= MAX_LAYER_ORDER,
            "A layer order is at most {MAX_LAYER_ORDER}"
        );
        let setting = match &layer.setting {
            Some(name) => setting_reference(m, name)?.0,
            None => "GRKIT_NO_SETTING".to_owned(),
        };
        ensure!(
            !(layer.follow_disp && layer.full_disp),
            "A layer has follow_disp or full_disp, not both"
        );
        let flags: Vec<_> = [
            (layer.follow_disp, "GRKIT_LAYER_FOLLOW_DISP"),
            (layer.full_disp, "GRKIT_LAYER_FULL_DISP"),
            (layer.live_only, "GRKIT_LAYER_LIVE_ONLY"),
            (layer.movie, "GRKIT_LAYER_MOVIE"),
        ]
        .into_iter()
        .filter_map(|(set, flag)| set.then_some(flag))
        .collect();
        let flags = if flags.is_empty() {
            "0".to_owned()
        } else {
            flags.join(" | ")
        };
        let (condition_count, condition_pointer) = match &layer.enabled {
            Some(enabled) => {
                let name = format!("layer_{i}_conditions");
                (conditions(m, enabled, &name, c)?, name)
            }
            None => (0, "0".to_owned()),
        };
        writeln!(c, "void {paint}(const Surface *s, u32 value);")?;
        writeln!(
            c,
            "static const GrkitLayer layer_{i} = {{.size = sizeof(GrkitLayer), .flags = {flags}, .paint = {paint}, .setting = {setting}, .order = {}, .condition_count = {condition_count}, .conditions = {condition_pointer}}};",
            layer.order
        )?;
        registrations.push(registration(
            "GRKIT_POINT_OVERLAY_LAYER",
            &format!("layer_{i}"),
        ));
    }
    Ok(registrations)
}

/// The picture plane filters (`GrkitPlaneFilter`). Return their
/// registrations.
fn filters(m: &Manifest, c: &mut String) -> Result<Vec<String>> {
    let mut registrations = Vec::new();
    for (i, filter) in m.filters.iter().enumerate() {
        let apply = c_name(&filter.apply)?;
        let stage = match filter.stage.as_str() {
            "frame" => "GRKIT_STAGE_FRAME",
            "mark" => "GRKIT_STAGE_MARK",
            other => bail!("Unknown filter stage {other:?}: use frame or mark"),
        };
        let setting = setting_reference(m, &filter.setting)?.0;
        let enabled_by = match &filter.enabled_by {
            Some(name) => format!("{} + 1U", setting_reference(m, name)?.0),
            None => "0".into(),
        };
        writeln!(c, "void {apply}(PictureSet *set, u32 value);")?;
        writeln!(
            c,
            "static const GrkitPlaneFilter filter_{i} = {{.size = sizeof(GrkitPlaneFilter), .stage = {stage}, .setting = {setting}, .apply = {apply}, .enabled_by = {enabled_by}}};"
        )?;
        registrations.push(registration(
            "GRKIT_POINT_PICTURE_PLANE",
            &format!("filter_{i}"),
        ));
    }
    Ok(registrations)
}

/// The event subscriber (`GrkitSubscriber`). Return its registration.
fn subscriber(m: &Manifest, c: &mut String) -> Result<Option<String>> {
    let Some(events) = &m.events else {
        return Ok(None);
    };
    let handle = c_name(&events.handle)?;
    ensure!(!events.on.is_empty(), "[events] names no event");
    let mut bits = Vec::new();
    for event in &events.on {
        let bit = match event.as_str() {
            "system_ready" => "GRKIT_EVENT_SYSTEM_READY",
            "setting_changed" => "GRKIT_EVENT_SETTING_CHANGED",
            other => bail!("Unknown event {other:?}: use system_ready or setting_changed"),
        };
        ensure!(!bits.contains(&bit), "[events] names {event} twice");
        bits.push(bit);
    }
    writeln!(c, "void {handle}(u32 event, u32 a, u32 b);")?;
    writeln!(
        c,
        "static const GrkitSubscriber subscriber = {{.size = sizeof(GrkitSubscriber), .events = {}, .handle = {handle}}};",
        bits.join(" | ")
    )?;
    Ok(Some(registration("GRKIT_POINT_EVENT", "subscriber")))
}

/// The module descriptor (`GrkitModule`) with its registrations, settings,
/// used settings, and tile count.
fn descriptor(m: &Manifest, registrations: &[String], c: &mut String) -> Result<()> {
    writeln!(
        c,
        "static const GrkitRegistration registrations[] = {{{}}};",
        registrations.join(", ")
    )?;
    let mut fields = format!(
        ".size = sizeof(GrkitModule), .abi = GRKIT_ABI, .languages = GRKIT_LANGUAGES, .registrations = registrations, .registration_count = {}",
        registrations.len()
    );
    if !m.settings.is_empty() {
        let entries: Vec<_> = m
            .settings
            .iter()
            .map(|s| {
                let flags: Vec<_> = [
                    (s.saved, "GRKIT_SETTING_SAVED"),
                    (s.public, "GRKIT_SETTING_PUBLIC"),
                    (s.color_only, "GRKIT_SETTING_COLOR_ONLY"),
                ]
                .into_iter()
                .filter_map(|(set, flag)| set.then_some(flag))
                .collect();
                let flags = if flags.is_empty() {
                    "0".to_owned()
                } else {
                    flags.join(" | ")
                };
                format!(
                    "{{.size = sizeof(GrkitSetting), .key = \"{}\", .values = {}, .flags = {flags}, .default_value = {}}}",
                    s.key, s.values, s.default
                )
            })
            .collect();
        writeln!(
            c,
            "static const GrkitSetting settings[] = {{{}}};",
            entries.join(", ")
        )?;
        write!(
            fields,
            ", .settings = settings, .setting_count = {}",
            m.settings.len()
        )?;
    }
    if !m.uses.is_empty() {
        let names: Vec<_> = m.uses.iter().map(|name| format!("\"{name}\"")).collect();
        writeln!(
            c,
            "static const char *const uses[] = {{{}}};",
            names.join(", ")
        )?;
        write!(fields, ", .uses = uses, .use_count = {}", m.uses.len())?;
    }
    // The tiles follow the module file (`grm::Module::tiles`), so the
    // descriptor gives their count and no address.
    if !m.tiles.is_empty() {
        write!(fields, ", .tile_count = {}", m.tiles.len())?;
    }
    if m.color_only {
        fields.push_str(", .flags = GRKIT_MODULE_COLOR_ONLY");
    }
    writeln!(
        c,
        "__attribute__((used)) const GrkitModule grkit_module = {{{fields}}};"
    )?;
    Ok(())
}

/// The minor ABI versions from which the core has a service of a module, for
/// the services after `ABI_FLOOR`.
const SERVICE_ABI: &[(&str, u32)] = &[("debug_log", 17), ("camera_model", 17)];
/// The same for the capabilities, by the last version that added values.
const CAPABILITY_ABI: &[(&str, u32)] = &[
    ("CORE.FLASH_GN", 13),
    ("CORE.FLASH_OUTPUT", 13),
    ("CORE.BORDER_FIT", 14),
    ("CORE.FLASH_SLOWEST", 15),
    ("CORE.WIRELESS", 16),
];
/// The oldest minor version that the build writes: the descriptor structs of
/// `grkit.h` have their size from it. A later version that makes a struct
/// larger raises it, or writes the smaller struct.
const ABI_FLOOR: u32 = 12;
/// The used settings and the rows of a settings page before ABI 2.13 and 2.14.
const USES_BEFORE_13: usize = 8;
const ROWS_BEFORE_14: usize = 8;

/// The minor ABI version that a module needs, by its manifest and the
/// services that it calls. A core that has it loads the module, so a module
/// that needs nothing new also runs on an older GRKit.
fn needed_minor(m: &Manifest, module: &Module) -> u32 {
    let mut minor = ABI_FLOOR;
    let mut need = |version: u32| minor = minor.max(version);
    for import in &module.imports {
        for (_, version) in SERVICE_ABI.iter().filter(|(name, _)| *name == import.name) {
            need(*version);
        }
    }
    for name in &m.uses {
        let name = name.trim_start_matches('?');
        for (_, version) in CAPABILITY_ABI.iter().filter(|(key, _)| *key == name) {
            need(*version);
        }
    }
    if m.uses.len() > USES_BEFORE_13 {
        need(13);
    }
    if let Some(page) = &m.page {
        if !page.orders.is_empty() {
            need(13);
        }
        if page.settings.len() > ROWS_BEFORE_14
            || page
                .children
                .iter()
                .any(|child| child.settings.len() > ROWS_BEFORE_14)
        {
            need(14);
        }
    }
    minor
}

/// Build the module of the manifest in `directory` (`module.toml`).
/// `objects` receives the generated files and the objects.
pub fn build_manifest(
    directory: &Path,
    sdk: &Path,
    objects: &Path,
    tools: &Toolchain,
) -> Result<(Module, Stack)> {
    let (manifest, c, header) = generate(directory)?;
    let generated = objects.join("grkit_module.c");
    fs::write(&generated, c)?;
    fs::write(objects.join("grkit_module.h"), header)?;
    let mut sources = vec![generated];
    for source in &manifest.sources {
        sources.push(
            directory
                .join(source)
                .canonicalize()
                .map(crate::plain_path)
                .with_context(|| format!("Read {source}"))?,
        );
    }
    let sources: Vec<&Path> = sources.iter().map(|p| p.as_path()).collect();
    let (mut module, stack) = build_with(
        &manifest.id,
        manifest.version,
        &sources,
        &[sdk, objects],
        objects,
        tools,
    )?;
    module.order = manifest.order;
    module.tiles = read_tiles(directory, &manifest)?;
    module.abi = ABI_MAJOR << 16 | needed_minor(&manifest, &module);
    let abi = module.descriptor as usize + DESCRIPTOR_ABI_AT;
    module.code[abi..abi + 4].copy_from_slice(&module.abi.to_le_bytes());
    module.validate()?;
    Ok((module, stack))
}

/// Run the host test of the module in `directory`: its `test.c`, with the
/// module sources, the generated descriptor, and the harness of the SDK
/// (`runtime/sdk/grkit_test.h`), built with the host compiler `cc`. A module
/// without sources needs no `test.c`: then only its manifest is checked.
/// Return whether a test ran.
pub fn test_manifest(directory: &Path, sdk: &Path, objects: &Path, cc: &Path) -> Result<bool> {
    let (manifest, c, header) = generate(directory)?;
    let test = directory.join("test.c");
    if manifest.sources.is_empty() && !test.is_file() {
        return Ok(false);
    }
    ensure!(test.is_file(), "{} has no test.c", directory.display());
    let generated = objects.join("grkit_module.c");
    fs::write(&generated, c)?;
    fs::write(objects.join("grkit_module.h"), header)?;
    let executable = objects.join("module-test");
    let mut arguments: Vec<String> = [
        "-std=c11",
        "-Wall",
        "-Werror",
        "-Wno-unused-function",
        "-include",
    ]
    .map(String::from)
    .to_vec();
    arguments.push(path(&sdk.join("grkit_test.h"))?.to_owned());
    for include in [sdk, objects] {
        arguments.push("-I".into());
        arguments.push(path(include)?.to_owned());
    }
    arguments.push(path(&generated)?.to_owned());
    for source in &manifest.sources {
        arguments.push(path(&directory.join(source))?.to_owned());
    }
    arguments.push(path(&test)?.to_owned());
    arguments.push(path(&sdk.join("grkit_test.c"))?.to_owned());
    arguments.push("-o".into());
    arguments.push(path(&executable)?.to_owned());
    // A test may use the C math library, which Linux links only on request.
    arguments.push("-lm".into());
    run(cc, arguments.iter().map(String::as_str))?;
    let output = std::process::Command::new(&executable)
        .output()
        .with_context(|| format!("Run {}", executable.display()))?;
    ensure!(
        output.status.success(),
        "The test of {} failed\n{}{}",
        manifest.id,
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The value of `#define <name>` in `runtime/<file>`.
    fn define(file: &str, name: &str) -> u64 {
        let path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../runtime")
            .join(file);
        let text = fs::read_to_string(&path).unwrap();
        let value = text
            .lines()
            .find_map(|line| line.strip_prefix(&format!("#define {name} ")))
            .unwrap_or_else(|| panic!("{file} has no {name}"))
            .trim()
            .trim_end_matches('U');
        match value.strip_prefix("0x") {
            Some(hex) => u64::from_str_radix(hex, 16),
            None => value.parse(),
        }
        .unwrap_or_else(|_| panic!("{file}: {name} is not a number"))
    }

    /// The builder checks the limits that the installer and the core check.
    #[test]
    fn limits_match_the_runtime() {
        let tile_bytes = (TILE_SIDE * TILE_SIDE * 4) as u64;
        assert_eq!(define("grm_format.h", "GRM_TILE_BYTES"), tile_bytes);
        assert_eq!(define("sdk/grkit.h", "GRKIT_TILE_BYTES"), tile_bytes);
        assert_eq!(tile_bytes, grkit_core::grm::TILE_BYTES as u64);
        assert_eq!(
            define("grm_format.h", "GRM_TILES"),
            grkit_core::grm::MAX_TILES as u64
        );
        assert_eq!(define("grm_format.h", "GRM_PAGE_ROWS"), PAGE_ROWS as u64);
        assert_eq!(define("grm_format.h", "GRM_TEXT_UNITS"), TEXT_UNITS as u64);
        assert_eq!(
            define("grm_format.h", "GRM_MAX_LAYER_ORDER"),
            u64::from(MAX_LAYER_ORDER)
        );
        assert_eq!(
            define("manage.h", "MANAGE_OPTION_VALUES"),
            OPTION_VALUES as u64
        );
    }
}
