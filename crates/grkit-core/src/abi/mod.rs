//! The private memory layout that the loader, the installer, and the ARM code
//! share. These tables are its only source: `header()` generates
//! `runtime/abi.h`, and the `generated` test keeps the checked-in file current.

use std::fmt::Write;

use crate::{capabilities, effects, film, hue, menu_text, native_look, recipes, selective};

/// A byte range of the private header, of a record, or of a GRF file.
pub struct Field {
    /// The C name without the `GRKIT_` prefix.
    pub name: &'static str,
    pub offset: usize,
    pub size: usize,
    pub doc: &'static str,
}

/// Declares a `usize` constant for each field and a table of the fields.
macro_rules! fields {
    ($table:ident { $($(#[doc = $doc:literal])* $name:ident = $offset:expr, $size:expr;)* }) => {
        $($(#[doc = $doc])* pub const $name: usize = $offset;)*
        pub const $table: &[Field] = &[$(Field {
            name: stringify!($name),
            offset: $offset,
            size: $size,
            doc: concat!($($doc, "\n"),*),
        }),*];
    };
}

/// Declares each constant as a `pub const` and lists them in `$list`, from
/// which `header` writes a `GRKIT_` define of each: a constant that the
/// runtime shares is written once.
macro_rules! header_consts {
    ($list:ident { $($(#[doc = $doc:literal])* pub const $name:ident: $ty:ty = $value:expr;)* }) => {
        $($(#[doc = $doc])* pub const $name: $ty = $value;)*
        pub(crate) const $list: &[(&str, u64)] = &[$((stringify!($name), $name as u64)),*];
    };
}

/// Declares fields that follow each other from offset 0 in the order given:
/// a `usize` constant for each, a table of the fields, and their total size.
/// A field is one line, so a new field moves the ones after it, and none has
/// a fixed offset.
macro_rules! packed_fields {
    ($table:ident, $total:ident { $($(#[doc = $doc:literal])* $name:ident: $size:expr;)* }) => {
        packed_fields!(@offsets 0; $($(#[doc = $doc])* $name: $size;)*);
        /// The size of the fields together.
        pub const $total: usize = 0 $(+ $size)*;
        pub const $table: &[Field] = &[$(Field {
            name: stringify!($name),
            offset: $name,
            size: $size,
            doc: concat!($($doc, "\n"),*),
        }),*];
    };
    (@offsets $at:expr;) => {};
    (@offsets $at:expr; $(#[doc = $doc:literal])* $name:ident: $size:expr; $($rest:tt)*) => {
        $(#[doc = $doc])* pub const $name: usize = $at;
        packed_fields!(@offsets $name + $size; $($rest)*);
    };
}

// The capacity of the runtime. `runtime` exports these too.
/// The icon slots of one icon chunk, which one script array holds.
pub const ICONS_PER_CHUNK: usize = 40;
/// The largest script array in words, which holds the modules.
pub const MODULE_ARRAY_WORDS: usize = 65536;
/// The most modules that GRKit lists at a start, from the package and from
/// `GRKIT/MODULES` together. The package modules come first, then the first
/// other ones in their default order. The GRKit tab of MENU has a row for
/// each listed module (runtime/menu_section.h).
pub const MODULES_MAX: usize = 16;
/// The most settings of all modules (`runtime/settings.h`).
pub const MODULE_SETTINGS_MAX: usize = 216;
/// The settings of the modules themselves that always fit in the table, beside
/// the choices that `MODULES_MAX` modules and the listed effects take
/// (runtime/install_plan.h checks the sum).
pub const MODULE_OWN_SETTINGS: usize = 54;
/// The most artwork tiles of all modules. The installer puts them in the
/// icon chunks after the effect icons.
pub const MODULE_TILES_MAX: usize = 128;
/// A host icon: artwork in chunk 0 before the effect icons (`HOST_ICONS`).
pub struct HostIcon {
    /// The C name after `GRKIT_ICON_`.
    pub name: &'static str,
    /// Its icon slots. An icon that is wider than a slot takes more, and a
    /// set of icons takes one slot each.
    pub slots: usize,
}

const fn host_icon(name: &'static str, slots: usize) -> HostIcon {
    HostIcon { name, slots }
}

/// The slots of the tiles of recipes that the core writes
/// (`runtime/recipe_card.h`).
pub const RECIPE_CARD_SLOTS: usize = 12;
/// The slots of the icon of the GRKit tab of MENU (`runtime/menu_tab.h`): the
/// current tab, the tab with the focus, and else.
pub const TAB_ICON_SLOTS: usize = 3;
/// The slots of the two pictures of Battery Percentage, of two slots each
/// (`runtime/battery_percent.h`).
pub const BATTERY_ICON_SLOTS: usize = 4;

/// The host icons in the order of their slots, each with its slots: Off,
/// GRKit, Version, Modules, Modules with a line through it (Enable GRKit Off),
/// the Fn hint of a row where Fn turns a setting, "ft" and "16" of the manual
/// focus scale in feet (`runtime/distance.h`), the tile of a recipe without
/// its caption, the tiles of recipes, the Update tile, Modules with a dot (an
/// update waits), the icon of the GRKit tab of MENU, and the pictures of
/// Battery Percentage. Slot `s` has the icon ID `HOST_ICON_TOP - s`, so the
/// menu finds a slot from an ID by one subtraction, and a new icon is one more
/// entry. The installer writes the artwork of each slot
/// (`runtime/installer.c`).
pub const HOST_ICONS: [HostIcon; 14] = [
    host_icon("OFF", 1),
    host_icon("GRKIT", 1),
    host_icon("VERSION", 1),
    host_icon("MODULES", 1),
    host_icon("MODULES_OFF", 1),
    host_icon("ROTATE", 1),
    host_icon("SCALE_FEET", 1),
    host_icon("SCALE_SIXTEEN", 1),
    host_icon("RECIPE_TILE", 1),
    host_icon("RECIPE_CARDS", RECIPE_CARD_SLOTS),
    host_icon("UPDATE", 1),
    host_icon("MODULES_UPDATE", 1),
    host_icon("TAB", TAB_ICON_SLOTS),
    host_icon("BATTERY", BATTERY_ICON_SLOTS),
];

/// The slots of all host icons. They fit chunk 0, so the menu addresses each
/// one from the GRKit icon.
pub const HOST_ICON_COUNT: usize = {
    let mut total = 0;
    let mut i = 0;
    while i < HOST_ICONS.len() {
        total += HOST_ICONS[i].slots;
        i += 1;
    }
    total
};

/// The icon IDs of GRKit start here; the camera's own icons are below.
pub const ICON_FIRST: u32 = 0x7000;
/// The icon ID of host slot 0, Off. The IDs of the slots go down from it.
pub const HOST_ICON_TOP: u32 = 0x7fff;
/// A run of icon IDs from `ICON_FIRST` up (`ICON_RANGES`), each as
/// `GRKIT_ICON_<name>(n)`.
pub struct IconRange {
    pub name: &'static str,
    pub size: usize,
}

/// The icon ID runs, in order from `ICON_FIRST`: the module tiles, the tiles
/// of recipes by recipe slot (`runtime/recipe_card.h`), the core live-view
/// labels, and the slider tracks of the parameter page (`runtime/menu.c`): 0
/// the Toning of a native look (`toning_track`), 1 Partial Color of a monochrome
/// effect (`keep_track`). The effect icons follow the
/// host icons, from `HOST_ICON_TOP + 1`, as `GRKIT_ICON_EFFECT(n)` of record
/// n.
pub const ICON_RANGES: [IconRange; 4] = [
    IconRange {
        name: "MODULE_TILE",
        size: MODULE_TILES_MAX,
    },
    IconRange {
        name: "RECIPE",
        size: RECIPE_SLOTS,
    },
    IconRange {
        name: "CORE_LABEL",
        size: crate::artwork::OVERLAY_LABELS.len(),
    },
    IconRange {
        name: "SLIDER_TRACK",
        size: 2,
    },
];

const _: () = {
    let mut end = ICON_FIRST as usize;
    let mut i = 0;
    while i < ICON_RANGES.len() {
        end += ICON_RANGES[i].size;
        i += 1;
    }
    assert!(end + HOST_ICON_COUNT <= HOST_ICON_TOP as usize + 1);
};
const _: () = assert!(HOST_ICON_COUNT <= ICONS_PER_CHUNK);
/// Product limit for private Image Control effects. Each effect takes a
/// record of the registry array and an icon slot, about 10.5 KB of script
/// memory. The registry holds only the header and the records, and they fit
/// one array of 65536 words. The tail is an array of its own.
pub const MAX_COUNT: usize = 50;
/// The most effect files that GRKit lists, those with the smallest IDs
/// (runtime/effects.h).
pub const EFFECTS_LISTED: usize = 64;
/// The chunk addresses that the header holds (`GRKIT_HOST_ICON_CHUNKS`).
pub const ICON_CHUNK_SLOTS: usize = 6;

/// The AF tables whose address a Low-Light AF hook offsets
/// (`HOST_FOCUS_DELTAS`, runtime/focus.h): the margin base table, the rise
/// counts, and the rise floors.
pub const FOCUS_TABLES: usize = 3;
/// The bytes of the tuned AF tables (`HOST_FOCUS_TABLE`).
pub const FOCUS_TABLE_BYTES: usize = 512;
/// The entries of the AF log (`HOST_FOCUS_LOG`) and the bytes of each.
pub const FOCUS_LOG_ENTRIES: usize = 32;
pub const FOCUS_LOG_ENTRY: usize = 16;
/// The placeholder for the header address in ARM code. The installer replaces
/// each literal word with this value by the address of the `registry` array.
pub const HEADER_REFERENCE: u32 = 0x58012340;
/// `GRM1`.
pub const HOST_MAGIC_VALUE: u32 = 0x314d5247;
pub const HOST_VERSION_VALUE: u32 = 1;
/// The most module pages that the header holds: one for each listed module,
/// and one for each child of a group page (Glow has a group of two).
pub const MODULE_PAGES_MAX: usize = 22;
/// The words of each module page in `HOST_MODULE_PAGES`.
pub const MODULE_PAGE_WORDS: usize = 4;
// The menu keeps the pages, the GRKit switch, Modules, and About as bits of
// one word (runtime/modules.h).
const _: () = assert!(MODULE_PAGES_MAX >= MODULES_MAX && MODULE_PAGES_MAX + 3 <= 32);
/// The most module layers, and the most module plane filters, of all modules
/// that the header holds.
pub const MODULE_LAYERS_MAX: usize = 16;
pub const MODULE_FILTERS_MAX: usize = 8;
/// The most registered viewfinder indicators and visible status-row cells.
pub const INDICATORS_MAX: usize = 16;
pub const STATUS_ICONS_MAX: usize = 12;
/// The camera recipes of `CORE.RECIPE` (runtime/recipes.h): the most recipes
/// that the camera holds, the most of them that are on, the most undo steps,
/// and the words of one recipe. The recipes that are on come first; the
/// camera lists only them, and keeps the others for the site.
pub const RECIPE_SLOTS: usize = 64;
pub const RECIPE_ON_MAX: usize = 40;
pub const RECIPE_UNDO: usize = 5;
pub const RECIPE_WORDS: usize = 6;
/// The name of a camera recipe that the person typed on the camera: at most
/// `RECIPE_NAME_CHARS` printable ASCII characters, `RECIPE_NAME_CHARS / 4`
/// words of four 7-bit characters, the first in the low bits. A character 0
/// ends the name, and a recipe whose name word 0 is 0 has the automatic name.
pub const RECIPE_NAME_CHARS: usize = 16;
pub const RECIPE_NAME_WORDS: usize = RECIPE_NAME_CHARS / 4;
/// The user modes of the mode dial, U1 to U3 (runtime/mode_dial.h).
pub const DIAL_USER_MODES: usize = 3;
/// The GRKit settings that Save Current Settings keeps in a user mode of the
/// mode dial, its snapshot (`HOST_DIAL_SETS`, runtime/mode_dial.h): a set of
/// `DIAL_SET_WORDS` words. Word `DIAL_SET_COUNT` holds the number of its
/// pairs + 1, or 0 without a set. Each capability has a word
/// (`dial_set_core_word`): the effect as `DIAL_SET_EFFECT` with the recipe
/// code of its ID (`recipes::effect_code`), or 0 for Off, and the value of
/// each other capability. The first `DIAL_SET_FIRST` keys of
/// `DIAL_SET_KEYS` have the words from `DIAL_SET_CORE`. Then the Fn
/// adjustments of the effect (`DIAL_SET_FN`, base-9 digits as a recipe holds
/// them), its Toning byte (`DIAL_SET_TONING`), and from `DIAL_SET_PAIR` the
/// pairs of a state file ID of a setting and its value: the saved module
/// settings and the Enable of each listed module. The other keys have the
/// words from `DIAL_SET_MORE`, after the pairs.
///
/// The file of the user modes keeps each word at its index, so the place of
/// a word never changes: GRKit 1.7 wrote the first `DIAL_SET_FIRST` keys,
/// and a new capability adds its key at the end of `DIAL_SET_KEYS`.
///
/// A start loads no more module settings than a set can hold: a module whose
/// settings do not fit the `DIAL_SET_PAIRS` pairs, beside the Enable of each
/// listed module and the switch, does not load (runtime/install_plan.h:
/// plan_modules).
pub const DIAL_SET_PAIRS: usize = 93;
pub const DIAL_SET_COUNT: usize = 0;
pub const DIAL_SET_CORE: usize = 1;
/// The keys of the capabilities in the order of their words in a set. Add a
/// new key at the end only.
pub const DIAL_SET_KEYS: [&str; capabilities::CAPABILITIES.len()] = [
    "TONE",
    "ASPECT",
    "GRAIN",
    "GRAIN_SIZE",
    "ASPECT_MODE",
    "ADJ",
    "ADJ_MODULE",
    "CROP",
    "CROP_MODE",
    "BORDER",
    "BORDER_COLOR",
    "RECIPE",
    "FLASH_COMP",
    "FLASH_MODE",
    "FLASH_AMBIENT",
    "FLASH_SLOWEST",
    "FLASH_POWER",
    "FLASH_GN",
    "FLASH_SYNC",
    "FLASH_RANGE",
    "FLASH_OUTPUT",
    "BORDER_FIT",
    "WIRELESS",
];
/// The keys whose words come before the Fn adjustments, as in GRKit 1.7.
pub const DIAL_SET_FIRST: usize = 12;
pub const DIAL_SET_FN: usize = DIAL_SET_CORE + DIAL_SET_FIRST;
pub const DIAL_SET_TONING: usize = DIAL_SET_FN + 1;
pub const DIAL_SET_PAIR: usize = DIAL_SET_TONING + 1;
pub const DIAL_SET_MORE: usize = DIAL_SET_PAIR + 2 * DIAL_SET_PAIRS;
pub const DIAL_SET_WORDS: usize = DIAL_SET_MORE + DIAL_SET_KEYS.len() - DIAL_SET_FIRST;
pub const DIAL_SET_EFFECT: u32 = 0x8000;

/// The word of capability `index` of `capabilities::CAPABILITIES` in a set.
pub fn dial_set_core_word(index: usize) -> usize {
    let key = capabilities::CAPABILITIES[index].key;
    let place = DIAL_SET_KEYS
        .iter()
        .position(|k| *k == key)
        .expect("DIAL_SET_KEYS holds each capability");
    if place < DIAL_SET_FIRST {
        DIAL_SET_CORE + place
    } else {
        DIAL_SET_MORE + place - DIAL_SET_FIRST
    }
}
/// What each user mode of the mode dial does (`HOST_DIAL_SLOTS`,
/// runtime/mode_dial.h), `DIAL_SLOT_WORDS` words each: its value
/// (`DIAL_SLOT_VALUE`): GRKit On with the shared settings (`DIAL_VALUE_ON`),
/// GRKit Off (`DIAL_VALUE_OFF`), or its snapshot (`DIAL_VALUE_SNAPSHOT`); and
/// a fingerprint of the name that the core gave its native slot with the
/// snapshot (`DIAL_SLOT_NAME`, 0 without a snapshot). Another value is On.
pub const DIAL_SLOT_VALUE: usize = 0;
pub const DIAL_SLOT_NAME: usize = 1;
pub const DIAL_SLOT_WORDS: usize = 2;
pub const DIAL_VALUE_ON: u32 = 0;
pub const DIAL_VALUE_OFF: u32 = 1;
pub const DIAL_VALUE_SNAPSHOT: u32 = 2;
const _: () = assert!(DIAL_SET_EFFECT > crate::recipes::layout::CODE_MASK);
/// A copy of the settings of the core that no snapshot holds, in the file
/// of the user modes (`HOST_MANAGE_COPY`, runtime/manage.h): the switch
/// Enable GRKit (`MANAGE_COPY_SWITCH`), Enable at Start
/// (`MANAGE_COPY_START`), Distance Unit (`MANAGE_COPY_UNIT`), Uncropped RAW
/// (`MANAGE_COPY_RAW`), Simplified Info. Battery (`MANAGE_COPY_BATTERY`),
/// Custom Picture (`MANAGE_COPY_GOODBYE`), Show Text
/// (`MANAGE_COPY_GOODBYE_TEXT`), Effect Icons in Playback
/// (`MANAGE_COPY_PLAYBACK_INFO`), Battery Percentage
/// (`MANAGE_COPY_BATTERY_PERCENT`), Partial Color Base
/// (`MANAGE_COPY_KEEP_LOOK`), Follow Film (`MANAGE_COPY_FOLLOW_FILM`), and
/// Exposure Preview (`MANAGE_COPY_EXPOSURE_PREVIEW`), and the focus settings:
/// Low-Light AF (`MANAGE_COPY_LOW_AF`), AF-C Fast (`MANAGE_COPY_AFC_FAST`),
/// AF to Snap (`MANAGE_COPY_AF_SNAP`), and Snap Distances
/// (`MANAGE_COPY_SNAP_SET`), UTC Offset (`MANAGE_COPY_UTC_OFFSET`), and Snap
/// Dial (`MANAGE_COPY_SNAP_DIAL`), each
/// as its value + 1, or 0 without a copy. The picture code reads the word of
/// UTC Offset (runtime/picture.c: picture_utc_offset). The
/// hooks of Exposure Preview read its word (runtime/framing.S:
/// exposure_program).
pub const MANAGE_COPY_SWITCH: usize = 0;
pub const MANAGE_COPY_START: usize = 1;
pub const MANAGE_COPY_UNIT: usize = 2;
pub const MANAGE_COPY_RAW: usize = 3;
pub const MANAGE_COPY_BATTERY: usize = 4;
pub const MANAGE_COPY_GOODBYE: usize = 5;
pub const MANAGE_COPY_GOODBYE_TEXT: usize = 6;
pub const MANAGE_COPY_PLAYBACK_INFO: usize = 7;
pub const MANAGE_COPY_BATTERY_PERCENT: usize = 8;
pub const MANAGE_COPY_KEEP_LOOK: usize = 9;
pub const MANAGE_COPY_FOLLOW_FILM: usize = 10;
pub const MANAGE_COPY_EXPOSURE_PREVIEW: usize = 11;
pub const MANAGE_COPY_LOW_AF: usize = 12;
pub const MANAGE_COPY_AFC_FAST: usize = 13;
pub const MANAGE_COPY_AF_SNAP: usize = 14;
pub const MANAGE_COPY_SNAP_SET: usize = 15;
pub const MANAGE_COPY_UTC_OFFSET: usize = 16;
pub const MANAGE_COPY_SNAP_DIAL: usize = 17;
pub const MANAGE_COPY_WORDS: usize = 18;

/// The immutable main-state export in the module array. Offsets are bytes.
/// CORE follows state_keys(): the capabilities before the live ones and
/// CORE.RECIPE.
pub const PERSIST_CORE_COUNT: usize = capabilities::KEYED;
pub const PERSIST_EFFECT_WORDS: usize = 3;
pub const PERSIST_MODULE_WORDS: usize = 2;
packed_fields!(PERSIST_FIELDS, PERSIST_SIZE {
    /// Consumer request ticket, 1..2147483647. Zero means no request.
    PERSIST_REQUEST: 4;
    /// Producer publishes this ticket after all payload stores are visible.
    PERSIST_READY: 4;
    /// Consumer releases the matching ticket after its final payload read.
    PERSIST_RELEASE: 4;
    /// Content revision, initially 1. Temporary user-mode changes do not advance it.
    PERSIST_REVISION: 4;
    /// Core state values. TONE is its stable 16-bit ImageTone code.
    PERSIST_CORE: 4 * PERSIST_CORE_COUNT;
    PERSIST_EFFECT_COUNT: 4;
    /// Each effect: low 15 bits of code, base-9 Fn adjustments, Toning.
    PERSIST_EFFECTS: 4 * PERSIST_EFFECT_WORDS * MAX_COUNT;
    PERSIST_MODULE_COUNT: 4;
    /// Each module setting: state ID, value. Zero values must persist too.
    PERSIST_MODULES: 4 * PERSIST_MODULE_WORDS * MODULE_SETTINGS_MAX;
});
pub const PERSIST_WORDS: usize = PERSIST_SIZE / 4;

mod control;
pub use control::*;

// The fields of the header. The loader, the installer, and the ARM code of one
// build take the offsets from this table, so a field can go anywhere in it.
packed_fields!(HEADER_FIELDS, HOST_HEADER_SIZE {
    /// Number of Image Control records.
    HOST_COUNT: 4;
    /// Address of record 0. The records follow the header without gaps.
    HOST_RECORDS: 4;
    /// Selected record, or 0 for native processing.
    HOST_ACTIVE: 4;
    /// The ScreenDevice of the last highlight warning setting
    /// (ScreenDevice::OnSetLevelAlarm), or 0 (runtime/framing.c).
    HOST_LEVEL_SCREEN: 4;
    /// GRKIT_HOST_MAGIC_VALUE after the installer writes the header.
    HOST_MAGIC: 4;
    /// GRKIT_HOST_VERSION_VALUE.
    HOST_VERSION: 4;
    /// The mode of that setting: 0 while the warning is off. A change of the
    /// effect sets the warning again with this mode.
    HOST_LEVEL_MODE: 4;
    /// Number of parameter builds. A diagnostic.
    HOST_PROCESSING_CALLS: 4;
    /// ADJ controller that shows the private menu, or 0.
    HOST_MENU_CONTROLLER: 4;
    /// Private menu level: 0 native, MENU_ROOT, or MENU_MODULE (runtime/modules.h).
    HOST_MENU_LEVEL: 4;
    /// Highlighted row of the private menu.
    HOST_MENU_CURSOR: 4;
    /// Address of the tail, an array of its own: the picture scratch, the
    /// profile table, and the curves (`TAIL_SIZE`). INSTALL writes it.
    HOST_TAIL: 4;
    /// Grain level, the capability CORE.GRAIN: 0 Off, 1 weak, 2 medium, 3
    /// strong. The native grain stage of recorded pictures uses it instead of
    /// the native grain settings.
    HOST_GRAIN: 4;
    /// Address of the module list of the Modules page (runtime/manage.h), or
    /// 0 without a listed module. INSTALL writes it.
    HOST_MANAGE: 4;
    /// Address of the state of the core services (runtime/services.h): the
    /// event subscribers, the timers, and the UI. INSTALL writes it, with
    /// the module array.
    HOST_SERVICES: 4;
    /// Nonzero while the menu rebuilds the native list. The list callback and the
    /// native Image Control preview ignore the changes.
    HOST_MENU_REBUILDING: 4;
    /// Native list position, saved when the private menu opens.
    HOST_MENU_LIST: 8;
    /// The module + 1 whose native settings page the menu opened (Module.settings,
    /// runtime/core.h), or 0. While it is set, the
    /// hooks of the borrowed native page show the settings of that module. A
    /// change to a controller outside the page clears it.
    HOST_SETTINGS: 4;
    /// Number of ADJ events. GRKIT_HOST_MENU_EVENT_RING holds the last ones.
    HOST_MENU_EVENTS: 4;
    /// GRKIT_HOST_STATE_CHANGES when the live view last took a redraw for
    /// it. A changed setting redraws the live view once (runtime/framing.c).
    HOST_FRAME_CHANGES: 4;
    /// Icon of Off, or 0 for the native icon.
    HOST_OFF_ICON: 4;
    /// How the private menu opened: 1 or 2 across an edge of the native slots,
    /// 3 by touch or on the return from the native parameters.
    HOST_MENU_EDGE: 4;
    /// MENU was pressed, and its confirm event has not arrived yet.
    HOST_BACK_PENDING: 4;
    /// Text descriptor of the ADJ title: (length + 1) | 0x100, then the address.
    HOST_MENU_TITLE: 8;
    /// Text descriptor of the ADJ detail line.
    HOST_MENU_DETAIL: 8;
    /// The last ADJ events: kind | argument << 16.
    HOST_MENU_EVENT_RING: 32;
    /// The record whose adjustments the native parameter page edits, or 0. Fn
    /// in GRKit Image Control stores the record with bit 0 set, and the page
    /// start clears bit 0. A page that native ADJ opens clears the word.
    HOST_PARAMETERS: 4;
    /// Number of adjustment changes. The live view rebuilds its stages when it
    /// changes.
    HOST_PARAMETER_CHANGES: 4;
    /// GRKIT_HOST_PARAMETER_CHANGES at the last live-view build.
    HOST_LIVE_PARAMETER_CHANGES: 4;
    /// Icon chunk addresses: chunk n holds icon slots 40 n to 40 n + 39. The
    /// host icons come first in chunk 0, then the effect icons.
    HOST_ICON_CHUNKS: 4 * ICON_CHUNK_SLOTS;
    /// Icon of the GRKit tile.
    HOST_GRKIT_ICON: 4;
    /// Private toolbar cell, or 0.
    HOST_TOOLBAR_WIDGET: 4;
    /// ADJ controller of the private toolbar cell.
    HOST_TOOLBAR_OWNER: 4;
    /// Module that the private menu shows at MENU_MODULE. At the end of a
    /// private session it holds the module of the root row where the next
    /// session opens (menu_reopen).
    HOST_MODULE: 4;
    /// Load cue: 0 none, 1 after INSTALL, then 2 + the local second of the
    /// day when the still live view first shows the cue.
    HOST_LOAD_CUE: 4;
    /// Aspect id 2 variant for the photo shown in playback: 0 none (shooting uses
    /// the Framing ratio), 1 not 65:24, 2 65:24.
    HOST_FRAME_FILE: 4;
    /// Record of the last live-view build: an owned record, or 0 for native processing.
    HOST_LIVE_RECORD: 4;
    /// The capabilities in use: bit n is set when a loaded module uses
    /// capability n (GRKIT_CORE_SETTING_BASE + n). INSTALL writes it, and the
    /// resident loader restores only the values of these capabilities.
    HOST_CAPABILITIES: 4;
    /// Framing ratio: 0 native, then the Framing rows.
    HOST_FRAME_RATIO: 4;
    /// ADJ page preview: the highlighted ratio + 1 in the low byte, 0 none,
    /// and 1 + the slot of the recipe whose settings ADJ shows in the next
    /// byte (runtime/services.h: FRAME_PREVIEW_PANEL).
    HOST_FRAME_PREVIEW: 4;
    /// Number of Framing paints. A diagnostic.
    HOST_FRAME_DRAWS: 4;
    /// ADJ controller of the preview. Its canvas shows the preview. ADJ can
    /// make its canvas after its first refresh, so a draw reads the canvas
    /// from the controller. The word stays set until a full draw erases the
    /// mask.
    HOST_FRAME_PREVIEW_ADJ: 4;
    /// Address of the effect list of the Effects page (runtime/effects.h), or
    /// 0 without a listed effect. INSTALL writes it.
    HOST_EFFECTS: 4;
    /// Live view controller that Framing draws on, or 0.
    HOST_FRAME_OWNER: 4;
    /// Canvas of that controller.
    HOST_FRAME_CANVAS: 4;
    /// Bitmap of the last Framing paint, or 0 when nothing is drawn.
    HOST_FRAME_BITMAP: 4;
    /// Grain size, the capability CORE.GRAIN_SIZE: 0 Auto (the ISO of the
    /// shot), 1 small, 2 medium, 3 large.
    HOST_GRAIN_SIZE: 4;
    /// Live-view-only override: 0 none, 1 native processing, else an owned record.
    HOST_PREVIEW: 4;
    /// The grain of the shot whose grain stage was set up last: 0 the native
    /// noise, else the size 1 small, 2 medium, 3 large. The GR III noise fill
    /// reads it (runtime/picture.c).
    HOST_GRAIN_SHOT: 4;
    /// Return to GRKit Image Control after the native parameter page: 1 opening,
    /// 2 away. 3: ADJ exited from GRKit, so the next ADJ opens GRKit. 4: MENU
    /// or OK on GRKit passed the event that closes ADJ to the native list.
    /// 5: INSTALL restored CORE.ADJ = 1, so the next ADJ that opens after
    /// INSTALL opens GRKit (runtime/menu.c).
    HOST_RETURN: 4;
    /// CORE.ADJ: 1 when the next ADJ should open on GRKit, 0 for a native
    /// entry. Survives enter clearing HOST_RETURN, and STATE.TXT keeps it
    /// across power-off (runtime/menu.c).
    HOST_ADJ_OPEN: 4;
    /// Number of changes of the saved selections: the effect, CORE.ASPECT,
    /// CORE.GRAIN, CORE.GRAIN_SIZE, CORE.ADJ, CORE.ADJ_MODULE, the Fn
    /// adjustments, and the module settings (GRKIT_STATE_CHANGED). This also
    /// counts temporary user-mode changes. The normal resident path uses the
    /// persistence export revision instead; only module-free installs poll it.
    HOST_STATE_CHANGES: 4;
    /// Number of module plane filters in GRKIT_HOST_MODULE_FILTERS. INSTALL
    /// writes it.
    HOST_MODULE_FILTER_COUNT: 4;
    /// Address of the profile table (GRKIT_PROFILE in the tail) while the
    /// development profile runs, else 0. INSTALL writes it when the card has
    /// GRKIT/PROFILE or PROFILE.TXT.
    HOST_PROFILE: 4;
    /// Two words for each module plane filter, in stage order: its apply
    /// function, and its setting handle in the low half. The high half is zero
    /// or one plus the handle of a second setting that must be nonzero.
    HOST_MODULE_FILTERS: 8 * MODULE_FILTERS_MAX;
    /// The crop of the capture size hooks (runtime/framing.S): the Framing
    /// ratio where it applies in the native aspect (aspect_value), else 0.
    /// Each live-view update sets it, so a native aspect that the camera menu
    /// sets takes the stock sizes.
    HOST_FRAME_CROP: 4;
    /// The listed modules that ADJ can show, a bit each, which ADJ Order
    /// lists (runtime/manage.h). The menu sets it. The text hooks read this
    /// word, so they do not walk the module pages.
    HOST_ADJ_MODULES: 4;
    /// Address of the module settings table, or 0 (runtime/settings.h).
    /// INSTALL writes it.
    HOST_MODULE_SETTINGS: 4;
    /// The ADJ preview of a module page: its setting handle plus 1 (0 for
    /// none), then the highlighted value. Module layers of that setting paint
    /// the highlighted value on the ADJ canvas.
    HOST_MODULE_PREVIEW: 8;
    /// Number of module pages in GRKIT_HOST_MODULE_PAGES. INSTALL writes it.
    HOST_MODULE_PAGE_COUNT: 4;
    /// `MODULE_PAGE_WORDS` words for each module page (runtime/sdk/grkit.h),
    /// in load order: the address of its GrkitPage, its setting handle, the
    /// global index of its tile 0 (GRKIT_ICON_MODULE_TILE), and the number of
    /// languages of each text of its module.
    HOST_MODULE_PAGES: 4 * MODULE_PAGE_WORDS * MODULE_PAGES_MAX;
    /// The module page that the generic page callbacks of the menu serve.
    HOST_MODULE_CHOICE: 4;
    /// Number of module layers in GRKIT_HOST_MODULE_LAYERS. INSTALL writes it.
    HOST_MODULE_LAYER_COUNT: 4;
    /// Four words for each module layer, in painting order: its paint
    /// function, setting handle (GRKIT_NO_SETTING paints with value 1),
    /// flags in the low half with order in the high half, and an optional
    /// GrkitLayer descriptor with enabled conditions (0 for no conditions).
    HOST_MODULE_LAYERS: 16 * MODULE_LAYERS_MAX;
    /// Key of the inputs of the last private curve composition in the gamma
    /// stage, or 0 (runtime/processing.h).
    HOST_GAMMA_KEY: 4;
    /// The effect of the RAW development in playback: 1 for native processing,
    /// else an owned record. The start of a development sets the effect that
    /// its DNG records (runtime/picture.c), and its lists change it
    /// (runtime/menu.c). The still builds of a development apply it instead of
    /// the selected effect (runtime/processing.h).
    HOST_DEVELOP: 4;
    /// GRKIT_HOST_DEVELOP when a list of the development opened.
    /// Cancel restores it, as the list restores its native value.
    HOST_DEVELOP_SAVED: 4;
    /// The Image Control of the development before its effect: the category in
    /// bits 8-15 and the value in bits 0-7, or 0 for an effect that the DNG
    /// records (runtime/develop_film.h).
    HOST_DEVELOP_TYPE: 4;
    /// The text ID of the native Standard label of the development, which
    /// shows the name of a GRKit effect (GRKIT_HOST_DEVELOP_NAME) instead.
    HOST_DEVELOP_TEXT: 4;
    /// The text descriptor of that name.
    HOST_DEVELOP_NAME: 8;
    /// Number of registered viewfinder indicators. INSTALL writes it.
    HOST_INDICATOR_COUNT: 4;
    /// Descriptor address and module tile base for each indicator, in module
    /// load order and declaration order (runtime/sdk/grkit.h).
    HOST_INDICATORS: 8 * INDICATORS_MAX;
    /// Code address of an ABI 2.0/2.1 module that supplies CORE.TONE, or 0.
    /// Its legacy native icon applies only without an explicit slot owner.
    HOST_LEGACY_TONE_OWNER: 4;
    /// CORE.ASPECT_MODE: 0 crops photos, 1 draws a composition frame only.
    HOST_ASPECT_MODE: 4;
    /// The last live-view bind: the native aspect + 1 in the low byte, or 0
    /// before the first bind, and above it the binds since the live view last
    /// looked for something to draw (runtime/viewfinder.h).
    HOST_FRAME_NATIVE: 4;
    /// The Framing ratio of the RAW development in playback (a CORE.ASPECT
    /// value), or 0 for its native aspect. The start of a development clears
    /// it (runtime/picture.c), and the aspect list of the development sets it
    /// (runtime/menu.c). The development sends the capture aspect and the
    /// geometry of that ratio to the pipeline (runtime/framing.c).
    HOST_DEVELOP_RATIO: 4;
    /// GRKIT_HOST_DEVELOP_RATIO when the aspect list of the development
    /// opened. Cancel restores it, as the list restores its native value.
    HOST_DEVELOP_RATIO_SAVED: 4;
    /// The native rows of that list. The Framing ratios follow them.
    HOST_DEVELOP_ASPECT_ROWS: 4;
    /// The text ID of the native aspect label that shows the name of the
    /// Framing ratio (GRKIT_HOST_DEVELOP_RATIO_NAME) instead.
    HOST_DEVELOP_RATIO_TEXT: 4;
    /// The text descriptor of that name.
    HOST_DEVELOP_RATIO_NAME: 8;
    /// The effect record whose Fn adjustments the Standard parameter set of
    /// the development model holds, or 0 while the set holds its own values
    /// (runtime/develop.h).
    HOST_DEVELOP_FILLED: 4;
    /// The own values of that set while GRKIT_HOST_DEVELOP_FILLED is not 0:
    /// one byte for each Fn adjustment, in GRKIT_RECORD_PARAMETERS order.
    HOST_DEVELOP_NATIVE: 12;
    /// The effect record whose changed adjustments the development keeps
    /// while the set holds another one, or 0. The start of a development
    /// clears it.
    HOST_DEVELOP_CHANGED: 4;
    /// Those adjustments, as GRKIT_HOST_DEVELOP_NATIVE.
    HOST_DEVELOP_CHANGES: 12;
    /// The native Image Control type plus 1 when ADJ last opened, or 0 when
    /// it was not readable. A half-press on the native Image Control slot
    /// with another type selects that type, as OK does (runtime/menu.c).
    HOST_ADJ_IC_TYPE: 4;
    /// CORE.CROP: 0 Off, then a focal-length crop step (runtime/crop.h).
    HOST_CROP: 4;
    /// CORE.CROP_MODE: 0 crops photos, 1 draws the frame only, 2 crops photos
    /// and draws the frame in the uncropped live view.
    HOST_CROP_MODE: 4;
    /// The native crop factor that the core set for CORE.CROP, as float
    /// bits, or 0 while the camera keeps its own (runtime/crop.h).
    HOST_CROP_NATIVE: 4;
    /// The crop factor of the next shot, as float bits, where it is longer
    /// than the native factor of the camera (40 and 70 mm), or 0.
    HOST_CROP_SHOT: 4;
    /// The crop factor that the live view shows in place of the camera's,
    /// as float bits, or 0 for the camera's own (runtime/framing.S:
    /// crop_live).
    HOST_CROP_LIVE: 4;
    /// The zoom of GRKIT_HOST_CROP_LIVE (the factor times 8192), or 0, and
    /// the zoom of the camera's crop factor that the core set: the live-view
    /// window takes the first in place of the second (runtime/framing.S:
    /// crop_window).
    HOST_CROP_LIVE_ZOOM: 4;
    HOST_CROP_CAMERA_ZOOM: 4;
    /// The zoom of the last live-view window of a crop (the factor times
    /// 8192), or 0 before one (runtime/framing.S: crop_window).
    HOST_CROP_LIVE_SEEN: 4;
    /// The tries to make the live view read its factor again: the count in
    /// the high byte, and the second of the last try plus 1 below it
    /// (runtime/crop.h: crop_live_retry).
    HOST_CROP_LIVE_RETRY: 4;
    /// GR IV: the back end of the last shot, whose queue completion the core
    /// can post when a crop shot finishes before the shutter release stops
    /// (runtime/crop_queue.S).
    HOST_CROP_QUEUE_OWNER: 4;
    /// GR IV: the flags of that shot (runtime/crop_queue.h): its start and
    /// start time, its queue completion, and the write of its files.
    HOST_CROP_QUEUE_FLAGS: 4;
    /// CORE.BORDER: 0 Off, 1 Thin, 2 Wide, 3 Instant (runtime/canvas.h).
    HOST_BORDER: 4;
    /// CORE.BORDER_COLOR: 0 white, 1 black.
    HOST_BORDER_COLOR: 4;
    /// CORE.BORDER_FIT: the narrowest shape of the upright picture with its
    /// border, 0 Off, 1 3:4, 2 4:5 (runtime/canvas.h).
    HOST_BORDER_FIT: 4;
    /// CORE.FLASH_COMP: the flash compensation in steps of 1/3 EV, 0 for
    /// 0 EV (runtime/flash.h and runtime/flash_gf2.h).
    HOST_FLASH_COMP: 4;
    /// CORE.FLASH_MODE: 0 the camera sets the flash exposure, 1 the core
    /// sets it from the distance of the subject (runtime/flash.h).
    HOST_FLASH_MODE: 4;
    /// CORE.FLASH_AMBIENT: 0 to 2 a background 1 to 3 EV darker than a
    /// correct exposure, 3 the flash first.
    HOST_FLASH_AMBIENT: 4;
    /// CORE.FLASH_SLOWEST: 0 the camera's slowest shutter speed with the
    /// flash, 1 to 3 1/60, 1/125, and 1/250 s, 4 to 7 1/4, 1/8, 1/15, and
    /// 1/30 s.
    HOST_FLASH_SLOWEST: 4;
    /// CORE.FLASH_POWER: 1 keeps the flash on when the camera turns off.
    HOST_FLASH_POWER: 4;
    /// CORE.FLASH_GN: the guide number of the GF-2 Flash Mode of GR III and
    /// GR IIIx, 0 for the GF-2, 1 to 9 for GN 4 to 24, and 10 to 13 for GN 5,
    /// 7, 15, and 18 (runtime/flash_gf2.h).
    HOST_FLASH_GN: 4;
    /// CORE.FLASH_OUTPUT: the output of the flash of CORE.FLASH_GN, 0 full
    /// and 1 to 6 for 1/2 to 1/64 (runtime/flash_gf2.h).
    HOST_FLASH_OUTPUT: 4;
    /// CORE.FLASH_SYNC: 0 the flash fires at the start of the exposure, 1
    /// at its end (runtime/flash.h).
    HOST_FLASH_SYNC: 4;
    /// The µs by which the core delayed the trigger of the flash of the
    /// last shot for CORE.FLASH_SYNC 1, or 0: the hold of the trigger after
    /// it ends that much earlier (runtime/flash.h: flash_sync_hold).
    HOST_FLASH_SYNC_DELAY: 4;
    /// 1 while ADJ shows in movie mode: GRKit then shows only the pages of
    /// settings that movies have (runtime/tone.h: tone_movie).
    HOST_MENU_MOVIE: 4;
    /// CORE.FLASH_RANGE: 0 without a plan of CORE.FLASH_MODE 1, 1 with the
    /// subject within the range of the flash, 2 out of it (runtime/flash.h).
    /// The core sets it, and keeps no copy.
    HOST_FLASH_RANGE: 4;
    /// The recipes (runtime/recipes.h): RECIPE_WORDS words for each of the
    /// RECIPE_SLOTS recipes. A recipe whose word 0 is 0 is empty. The resident
    /// loader saves each word that is not 0 in the recipe file
    /// (`capabilities::StateFile::Recipes`).
    HOST_RECIPES: 4 * RECIPE_WORDS * RECIPE_SLOTS;
    /// The names of the recipes, RECIPE_NAME_WORDS words each
    /// (RECIPE_NAME_CHARS), right after HOST_RECIPES, which the loader saves
    /// after the recipe words.
    HOST_RECIPE_NAMES: 4 * RECIPE_NAME_WORDS * RECIPE_SLOTS;
    /// The hash of the recipe library of the package that INSTALL imported
    /// last (runtime/install_recipes.h), after the names: the loader saves it
    /// with the recipes, so a package imports once.
    HOST_RECIPE_IMPORTED: 4;
    /// The ID of each recipe, by slot, 1 to `runtime::RECIPE_ID_MAX`: a
    /// generated number, so that a recipe that the site moves to another card
    /// keeps an ID that no recipe of that card had. A reference to a recipe
    /// holds its ID, so that it stays valid when the recipes move. Each part
    /// that creates a recipe (the camera, INSTALL, the site) generates its ID.
    /// The loader saves the IDs after the import hash.
    HOST_RECIPE_IDS: 4 * RECIPE_SLOTS;
    /// The count of changes of the recipes: the loader saves the recipe file
    /// after it changes (GRKIT_RECIPES_CHANGED). INSTALL sets 1 after an
    /// import.
    HOST_RECIPE_CHANGES: 4;
    /// The undo steps, the oldest first, RECIPE_WORDS words each. They are
    /// not saved: a start begins without them.
    HOST_RECIPE_UNDO: 4 * RECIPE_WORDS * RECIPE_UNDO;
    /// Nonzero while a user-mode snapshot holds temporary settings. The
    /// persistence export reads dial-owned values from the shared copy.
    HOST_STATE_HOLD: 4;
    /// The count of changes of the settings of the user modes
    /// (`HOST_DIAL_SETS` to `HOST_MANAGE_COPY`): the loader saves their file
    /// after it changes.
    HOST_DIAL_SET_CHANGES: 4;
    /// The snapshot of each user mode of the mode dial, U1 to U3,
    /// `DIAL_SET_WORDS` words each (runtime/mode_dial.h). The resident loader
    /// saves each word that is not 0 in their file
    /// (`capabilities::StateFile::DialSets`), and INSTALL restores them.
    HOST_DIAL_SETS: 4 * DIAL_SET_WORDS * DIAL_USER_MODES;
    /// What each user mode, U1 to U3, does, `DIAL_SLOT_WORDS` words each
    /// (runtime/mode_dial.h), right after HOST_DIAL_SETS: the loader saves
    /// them in the file of the sets after the sets, and INSTALL restores
    /// them. Only the camera writes them.
    HOST_DIAL_SLOTS: 4 * DIAL_SLOT_WORDS * DIAL_USER_MODES;
    /// The positions that share their settings, P, Av, Tv, and M (and Sn on
    /// GR IV), where GRKit is off: bit c for the position with code c, right
    /// after HOST_DIAL_SLOTS, in the same file (runtime/mode_dial.h). Bit 0,
    /// which no position has, is the older value for each of them off.
    HOST_DIAL_SHARED_OFF: 4;
    /// The copy of the switch, Enable at Start, Distance Unit, Uncropped RAW,
    /// Simplified Info. Battery, Custom Picture, Show Text, Effect Icons in
    /// Playback, Battery Percentage, Partial Color Base, Follow Film, Exposure
    /// Preview, the focus settings, UTC Offset, and Snap Dial, `MANAGE_COPY_WORDS`
    /// words (runtime/manage.h), right after
    /// HOST_DIAL_SHARED_OFF, in the same file. INSTALL takes them from the copy
    /// before the main state file, and writes the values of the start here.
    HOST_MANAGE_COPY: 4 * MANAGE_COPY_WORDS;
    /// Word index of the PERSIST buffer within modulecode, not a native address.
    HOST_PERSIST_WORD: 4;
    /// The word index of the mailbox of the Wi-Fi service in the module
    /// array, or 0 without modules (runtime/control_mailbox.h).
    HOST_CONTROL_WORD: 4;
    /// The record of the ADJ preview of a recipe whose Fn adjustments the
    /// live view takes from GRKIT_HOST_PREVIEW_FN_BYTES, not from the
    /// record, while GRKIT_HOST_PREVIEW is that record; else 0
    /// (runtime/recipe_preview.h, runtime/processing.h).
    HOST_PREVIEW_FN: 4;
    /// Those adjustments: one stored byte each, in the order of
    /// RECORD_PARAMETERS. It follows GRKIT_HOST_PREVIEW_FN.
    HOST_PREVIEW_FN_BYTES: 12;
    /// The copy of the native settings record from the start of the ADJ
    /// preview of a recipe, in the services block, or 0 while no preview
    /// writes native settings. A capture of the current settings reads the
    /// native settings from it (runtime/recipes.h).
    HOST_RECIPE_PREVIEW: 4;
    /// Battery Percentage: the value that the icon shows, 0 for the native
    /// icon, the picture that has it, and the time of its last change
    /// (runtime/battery_percent.h).
    HOST_BATTERY_ICON: 4;
    /// Battery Percentage: the average of the charge and the time of its
    /// last sample (runtime/battery_percent.h).
    HOST_BATTERY_AVERAGE: 4;
    /// The Toning track that the parameter page shows for a native look with
    /// Toning (runtime/menu.c: toning_track): an 8-byte icon descriptor, then
    /// the pixels, in a firmware block that the core makes at its first use;
    /// else 0.
    HOST_TONING_TRACK: 4;
    /// The Partial Color track that the parameter page shows for a monochrome
    /// effect (runtime/menu.c: keep_track): the native track of its row with a
    /// label for each color, as HOST_TONING_TRACK keeps it; else 0.
    HOST_KEEP_TRACK: 4;
    /// The look matrix of each look of Partial Color (`keep_color::LOOKS`),
    /// i16[9] each, which INSTALL copies from the camera: a kept color renders
    /// with the matrix of the look that Partial Color Base chooses
    /// (runtime/keep_color.h).
    HOST_KEEP_LOOKS: 56;
    /// The camera's Standard base gamma (u16[256], 0..16384 for scene-linear
    /// light at the index K * linear), which INSTALL copies from the firmware:
    /// Partial Color finds the light that the hue-sector stage sees for a color of
    /// a picture through it and the curves of a record (runtime/keep_color.h).
    HOST_BASE_GAMMA: 512;
    /// The work area of Partial Color when it places the hue sectors of a kept
    /// color (runtime/keep_color.h: keep_color_sectors).
    HOST_KEEP_SCRATCH: 1360;
    /// The record whose Toning in the RAW development differs from its own
    /// (runtime/develop.h): while a development runs, its builds take the
    /// curves at GRKIT_DEVELOP_CURVES of the tail for it; else 0.
    HOST_DEVELOP_TONED: 4;
    /// The record whose kept color the RAW development changed (runtime/menu.c:
    /// develop_keep), else 0, then the kept color of that record for shooting,
    /// which the record gets back when the development ends.
    HOST_DEVELOP_KEPT: 8;
    /// Fn Highlight below 0 for an effect (runtime/processing.h: .Lsoft_curves):
    /// the packet of the last live-view build of a record and its softening
    /// level (`soft_highlights::level`), then the packet and level of the last
    /// other build of a record.
    HOST_SOFT_BUILDS: 16;
    /// A count of the changes to the curves of a record or of a development
    /// after INSTALL. A softened curve set (`SOFT_CURVES`) keeps it, so that a
    /// change makes the set again.
    HOST_CURVE_CHANGES: 4;
    /// An update over Wi-Fi (grkit_core::runtime::update): UPDATE_WAITING
    /// while it waits for the confirmation on the camera, which the resident
    /// loader sets; UPDATE_CONFIRMED after the confirmation in GRKit Settings
    /// (runtime/menu_settings.h); UPDATE_READY after the resident loader made
    /// the next start run it; else 0.
    HOST_UPDATE: 4;
    /// The version of that update, from `card::SLOT_VERSION`: major << 16,
    /// minor << 8, and patch, or 0 when the package does not name it.
    HOST_UPDATE_VERSION: 4;
    /// The text of the load cue (GRKIT_HOST_LOAD_CUE): 0 for GRKit Loaded,
    /// CUE_UPDATE_READY while an update over Wi-Fi waits, or
    /// CUE_UPDATE_RESTART after its confirmation in ADJ. The cue sets it back
    /// to 0 when it ends (runtime/viewfinder.h).
    HOST_CUE_LABEL: 4;
    /// 1 while the Wi-Fi access point of the camera is on, else 0. The App
    /// task copies it at each timer dispatch (runtime/menu.c); the resident
    /// loader starts the Wi-Fi service while it is 1 and stops it at 0.
    HOST_WLAN: 4;
    /// Address of the text area, an array of its own: the menu text, then
    /// the live-view labels (`TEXT_AREA_SIZE`). INSTALL writes it.
    HOST_TEXT_AREA: 4;
    /// Low-Light AF (runtime/focus.h): 1 while the AF hooks use the tuned
    /// AF data, else 0. The AF hooks of the camera read it (runtime/menu.S).
    HOST_FOCUS_LOW: 4;
    /// AF-C Fast (runtime/focus.h): 1 while each AF-C search takes the
    /// drive of the continuous AF, else 0.
    HOST_FOCUS_AFC: 4;
    /// The offsets that the AF table hooks add to the address of a stock AF
    /// table, `FOCUS_TABLES` words: 0 for the stock table, else the tuned
    /// table of the core minus the stock table (runtime/focus.h).
    HOST_FOCUS_DELTAS: 4 * FOCUS_TABLES;
    /// The tuned copies of the AF tables (runtime/focus.h), in the order of
    /// `HOST_FOCUS_DELTAS`, at the offsets of the build header.
    HOST_FOCUS_TABLE: FOCUS_TABLE_BYTES;
    /// The AF of the camera (runtime/focus.h): the millisecond of the start
    /// of the AF that runs, or 0 while none runs.
    HOST_FOCUS_START: 4;
    /// The last AF lock: its number (0 before one), the millisecond of its
    /// end, the focus distance of the lens in mm, and a reserved word.
    HOST_FOCUS_LOCK: 16;
    /// AF to Snap (runtime/focus.h): the Snap distance in cm whose focus
    /// takes the lens distance of an AF lock, or 0; the number of that
    /// lock; and the distance in mm.
    HOST_FOCUS_SNAP: 12;
    /// The texts of the Snap distances of the focus settings
    /// (runtime/distance.h): for each Snap distance text, up to 7 UTF-16
    /// units and a NUL.
    HOST_FOCUS_TEXT: 128;
    /// The focus distance in the live view (runtime/focus.h): bit 0 while
    /// GRKit is on and the focus mode is an AF mode, bit 1 while the live view shows the distance of the
    /// last AF lock (runtime/viewfinder.h), and bit 2 while GRKit was Off at
    /// the last apply of the focus settings. The App task writes them.
    HOST_FOCUS_SHOWN: 4;
    /// The AF log (runtime/focus.h): the number of entries written, then
    /// `FOCUS_LOG_ENTRIES` entries of `FOCUS_LOG_ENTRY` bytes, entry n at
    /// n % `FOCUS_LOG_ENTRIES`: the millisecond of the AF start, its
    /// duration in ms (u16), its result (u8: 0 failed, 1 locked), the
    /// tuning (u8: bit 0 Low-Light AF, bit 1 AF-C Fast), the lens distance
    /// in mm, and the entry number.
    HOST_FOCUS_LOG: 4 + FOCUS_LOG_ENTRY * FOCUS_LOG_ENTRIES;
    /// Snap Dial (runtime/snap_dial.h): 1 while its adjustment is open, the
    /// distance of the dial in mm (all ones for Infinity, 0 without one), the
    /// Snap setting in cm that it stands for, 1 while Snap has it, 1 while the
    /// lens waits for it, 1 from a press of Up that it takes to the release,
    /// then the text descriptor and the text for the Snap setting Infinity.
    HOST_SNAP_DIAL: 48;
    /// The camera that runs the core (`camera_model` of runtime/sdk/grkit.h):
    /// 0 unknown, 1 GR III, 2 GR IIIx, 3 GR IV, 4 GR IV Monochrome. INSTALL
    /// writes it.
    HOST_CAMERA: 4;
});

/// The values of GRKIT_HOST_UPDATE.
pub const UPDATE_WAITING: u32 = 1;
pub const UPDATE_CONFIRMED: u32 = 2;
pub const UPDATE_READY: u32 = 3;
/// GRKIT_HOST_LOAD_CUE for a cue that starts at the next still live view.
pub const CUE_PENDING: u32 = 1;
/// The values of GRKIT_HOST_CUE_LABEL.
pub const CUE_UPDATE_READY: u32 = 1;
pub const CUE_UPDATE_RESTART: u32 = 2;

pub const RECORD_SIZE: usize = 0x1100;

fields!(RECORD_FIELDS {
    /// The native processing record: a prefix, then the tone curves.
    RECORD_COEFFICIENTS = 0x54, 0x668 - 0x54;
    /// UTF-16 effect name with its NUL.
    RECORD_NAME = 0x668, 34;
    /// Bit 0 while the record renders monochrome, which the processing and the
    /// picture hooks read; bit 1 for a monochrome effect, which keeps it while
    /// Partial Color renders it in color (`keep_color`); bit 2 for a Solarized look
    /// (GRKIT_SOLARIZED_PREFIX), which takes only the Fn adjustments of
    /// GRKIT_SOLARIZED_FN.
    RECORD_MONOCHROME = 0x690, 4;
    /// Address of the effect icon.
    RECORD_ICON = 0x694, 4;
    /// Effect ID with its NUL.
    RECORD_ID = 0x698, 32;
    /// u16 ImageTone code recorded in photos: 0x8000 | hash of the effect ID.
    RECORD_CODE = 0x6f8, 2;
    /// GRF extension, zero for an effect without features.
    RECORD_FEATURES = 0x700, 4;
    /// i16[9] signed Q13 RGB matrix after the tone curves, applied through the
    /// YCbCr matrix.
    RECORD_POST = 0x704, 18;
    /// Selective color for recorded pictures: i16 cos and sin of the target hue
    /// (Q12), u16 inner and outer tangents toward smaller hue angles, then toward
    /// larger ones (Q8), and u8 chroma gate c0 and c1.
    RECORD_SELECTIVE = 0x716, selective::SIZE;
    /// The film of the effect (feature 128), as the GRF holds it: u8 flags
    /// (GRKIT_FILM_*), a zero byte, and the u16 exposure index. Zero for an
    /// effect without a film. Bytes 0x728..0x72a are reserved and zero.
    RECORD_FILM = 0x724, film::SIZE;
    /// The grain that this effect has by itself: 0 none, 1 the Rough grain of GR IV
    /// firmware (other cameras give 2), or 2 strong grain of medium size while the
    /// Grain module is Off. INSTALL sets it from the effect ID. It is the last reserved
    /// byte of a GRF.
    RECORD_LOOK_GRAIN = 0x72b, 1;
    /// Fn adjustments of the effect: saturation, hue, high/low key, contrast,
    /// highlight contrast, shadow contrast, sharpness, shading, clarity. Each
    /// byte is (native value - 4) mod 9, so zero is neutral. A native value is
    /// 0..8, and 4 is neutral.
    RECORD_PARAMETERS = 0x72c, 9;
    /// The default of each Fn adjustment, in the order of RECORD_PARAMETERS:
    /// (default - 4) mod 9 of a native value 0..8, from the Fn defaults of the
    /// effect (feature 64), else zero. An adjustment's native value is (stored +
    /// default + 4) mod 9, so a stored zero is the default.
    RECORD_FN_DEFAULTS = 0x735, 9;
    /// The Toning of a native look whose red or blue curve differs from green,
    /// as a stored Fn byte: (shown value) mod 9, -4..4, 0 the look's own
    /// toning. The curves of the record hold the toned curves. A monochrome
    /// effect has no Toning, and the byte holds its kept color
    /// (`keep_color::COLORS`, 0 Off).
    RECORD_TONING = 0x73e, 1;
    /// 1 + the slot of the look's own red and blue curves in the tail
    /// (`TONE_CURVES`), or 0 for an effect without Toning.
    RECORD_TONE_SLOT = 0x73f, 1;
    /// The MultiAxial parameter set that INSTALL expands from the hue sectors of the GRF
    /// (feature 8): the address of the set at +0, the address of the highlight-correction
    /// set at +4, the set (six pointers) at +8, the bounds at +0x20, the bank selectors at
    /// +0x40, the matrix header at +0x58, the control fields at +0x6c, 60 3x3 i32 Q10
    /// matrices at +0x98, the highlight-correction set at +0x908, and its control fields
    /// at +0x920. Zero without hue sectors.
    RECORD_MULTIAXIAL = 0x740, 0x980;
    /// Partial Color of a monochrome effect: the Q13 gray row of the GRF (i16[3]),
    /// which INSTALL writes (`runtime/keep_color.h`). Zero for a color effect.
    RECORD_KEEP_COLOR = 0x10c0, 6;
});

/// The R, G, and B tone curves inside `RECORD_COEFFICIENTS`: 256 14-bit samples
/// each, `RECORD_CURVE_SIZE` bytes apart. They end where the coefficients end.
pub const RECORD_CURVES: usize = 0x68;
pub const RECORD_CURVE_SIZE: usize = 0x200;
const _: () = assert!(
    RECORD_CURVES > RECORD_COEFFICIENTS && RECORD_CURVES + 3 * RECORD_CURVE_SIZE == RECORD_NAME
);

// The GRFX0001 effect file (`effects`), which SCAN and INSTALL read. A file
// has `effects::SIZE` bytes, or `effects::SIZE_WITH_LEVELS` with the hue
// levels of feature 16 after the first `effects::SIZE` bytes. Each byte that
// no field holds is zero.
fields!(GRF_FIELDS {
    /// The magic `GRFX0001`.
    GRF_MAGIC = 0, 8;
    /// u32 size of the file.
    GRF_BYTES = 8, 4;
    /// u32 CRC-32 of the file, which reads these bytes as zero.
    GRF_CRC = 12, 4;
    /// The effect ID: NUL-terminated and zero-padded.
    GRF_ID = 16, 32;
    /// The effect name: NUL-terminated and zero-padded ASCII.
    GRF_NAME = 48, 32;
    /// u32 flags: 1 for a monochrome effect.
    GRF_FLAGS = 80, 4;
    /// u32 extension features (GRKIT_FEATURE_*), zero without the extension.
    GRF_FEATURES = 84, 4;
    /// i16[9] signed Q13 RGB matrix after the tone curves (feature 1).
    GRF_POST = 88, 18;
    /// Selective color (feature 2): i16 cos and sin of the target hue, four u16
    /// tangents, and two u8 chroma limits.
    GRF_SELECTIVE = 106, selective::SIZE;
    /// The film (feature 128): u8 flags (GRKIT_FILM_*), a zero byte, and the u16
    /// exposure index.
    GRF_FILM = 120, film::SIZE;
    /// Reserved and zero.
    GRF_RESERVED = 124, 4;
    /// i16[9] signed Q13 color matrix.
    GRF_MATRIX = 128, 18;
    /// Zero.
    GRF_PADDING = 146, 2;
    /// The R, G, and B tone curves: 256 14-bit u16 samples each.
    GRF_CURVES = 148, 3 * 512;
    /// The 40 x 40 RGBA8 icon, with binary alpha.
    GRF_ICON = 1684, effects::ICON_SIZE;
    /// Hue sectors of feature 8: 11 x 6 i8 coefficients (GRKIT_HUE_MATRICES
    /// bytes), then the u16 control fields 10..20 of the weight curve.
    GRF_HUE = 8084, hue::SIZE;
});

// INSTALL copies a GRF into a record (runtime/installer.c): the matrix and the
// curves to the coefficients, then the post matrix, the selective color, the
// film, and the reserved bytes.
const _: () = assert!(
    RECORD_NAME - RECORD_COEFFICIENTS == GRF_ICON - GRF_MATRIX
        && RECORD_CURVES - RECORD_COEFFICIENTS == GRF_CURVES - GRF_MATRIX
        && RECORD_SELECTIVE - RECORD_POST == GRF_SELECTIVE - GRF_POST
        && RECORD_FILM - RECORD_POST == GRF_FILM - GRF_POST
        && RECORD_PARAMETERS - RECORD_POST == GRF_MATRIX - GRF_POST
);

// The recipe library (`recipes`), GRKIT/RECIPES.BIN, which INSTALL reads:
// the header, then `recipes::RECORD_SIZE` bytes for each recipe. Each byte
// that no field holds is zero.
fields!(RCP_FIELDS {
    /// The magic `GRKR0001`.
    RCP_MAGIC = 0, 8;
    /// u32 size of the file.
    RCP_BYTES = 8, 4;
    /// u32 CRC-32 of the file, which reads these bytes as zero.
    RCP_CRC = 12, 4;
    /// u32 number of recipes.
    RCP_COUNT = 16, 4;
});

fields!(RCP_RECORD_FIELDS {
    /// The name: UTF-16LE units, zero-padded, without a NUL at 16 units.
    RCP_RECORD_NAME = 0, 32;
    /// The RECIPE_WORDS words of the recipe (runtime/recipes.h).
    RCP_RECORD_WORDS = 32, 24;
    /// u8 family: 1 GR III, 2 GR IV, 3 GR IV Monochrome.
    RCP_RECORD_FAMILY = 56, 1;
});

/// The plan file that SCAN writes and INSTALL and the loader read
/// (`PLAN.BIN`): this header, the GRF file of each installed effect
/// (`GRKIT_GRF_MAX_SIZE` bytes each), then an entry for each listed effect.
/// The loader reads the words up to `PLAN_MODULE_TILES` in order.
pub const PLAN_HEADER_SIZE: usize = 40;
/// The largest plan: `MAX_COUNT` installed effects and `EFFECTS_LISTED`
/// entries (the `plan` buffer of runtime/installer.c). The fast-boot file of
/// the plan holds this many bytes (runtime/fastboot/backend.c).
pub const PLAN_MAX_SIZE: usize = PLAN_HEADER_SIZE
    + MAX_COUNT * crate::effects::SIZE_WITH_LEVELS
    + EFFECTS_LISTED * PLANNED_EFFECT_SIZE;
/// The first word of the plan.
pub const PLAN_MAGIC_VALUE: u32 = HOST_MAGIC_VALUE;
/// The modes of `PLAN_MODES`.
pub const PLAN_SAFE: u32 = 1;
pub const PLAN_PROFILE: u32 = 2;

fields!(PLAN_FIELDS {
    /// GRKIT_PLAN_MAGIC_VALUE.
    PLAN_MAGIC = 0, 4;
    /// Number of installed effects.
    PLAN_COUNT = 4, 4;
    /// Words of the registry array: the private header and the records.
    PLAN_HEADER_WORDS = 8, 4;
    /// Number of icon chunk arrays.
    PLAN_ICON_CHUNKS = 12, 4;
    /// Bytes of the plan.
    PLAN_SIZE = 16, 4;
    /// Words of the module array, or 0 without modules.
    PLAN_MODULE_WORDS = 20, 4;
    /// Artwork tiles of the usable modules.
    PLAN_MODULE_TILES = 24, 4;
    /// GRKIT_PLAN_SAFE and GRKIT_PLAN_PROFILE.
    PLAN_MODES = 28, 4;
    /// Effect files past the listed ones.
    PLAN_OVERFLOW = 32, 4;
    /// Number of listed effects.
    PLAN_LISTED = 36, 4;
});

/// A listed effect in the plan.
pub const PLANNED_EFFECT_SIZE: usize = 92;

fields!(PLANNED_FIELDS {
    /// The head of its GRF file, which holds its ID and name.
    PLANNED_HEAD = 0, 64;
    /// Its file name with its NUL.
    PLANNED_FILE = 64, 16;
    /// Its status at this start (runtime/effects.h).
    PLANNED_STATUS = 80, 4;
    /// Its choice in the GRKit tab of MENU.
    PLANNED_CHOICE = 84, 4;
    /// Its record, or EFFECTS_NO_RECORD.
    PLANNED_RECORD = 88, 4;
});

/// Bytes of the date stamp core and halo masks at the start of the picture scratch.
pub const PICTURE_MASKS: usize = 141376;
/// Entries of the shot ring.
pub const SHOT_ENTRIES: usize = 8;
/// The shot ring: a write count, the turns of the last shot with a known
/// posture (`SHOT_LAST_TURNS`), then entry n at `SHOT_ENTRY + SHOT_STRIDE * n`,
/// which holds the key at `SHOT_KEY`, the record at `SHOT_RECORD`, the
/// posture of the electronic level at `SHOT_POSTURE`, the effective
/// capture crop at `SHOT_FRAME_CROP`, the border at `SHOT_BORDER`
/// (CORE.BORDER, and CORE.BORDER_COLOR in bits 8 to 15), and the angles of the
/// electronic level at `SHOT_ROLL` and `SHOT_PITCH`, as the firmware holds them,
/// or `SHOT_NO_ANGLE`. The other words of an entry are reserved.
pub const SHOT_LAST_TURNS: usize = 4;
pub const SHOT_ENTRY: usize = 8;
pub const SHOT_STRIDE: usize = 32;
pub const SHOT_KEY: usize = 0;
pub const SHOT_RECORD: usize = 4;
pub const SHOT_POSTURE: usize = 8;
pub const SHOT_FRAME_CROP: usize = 12;
pub const SHOT_BORDER: usize = 16;
pub const SHOT_ROLL: usize = 20;
pub const SHOT_PITCH: usize = 24;
/// No angle: neither a whole number of a GR III nor a finite float of a GR IV.
pub const SHOT_NO_ANGLE: u32 = 0x7fff_ffff;
/// The layout of `GrkitShot` (runtime/sdk/grkit.h) that picture_shot fills:
/// its size in bytes, then the byte offset of each field, then the bits of
/// `known`. runtime/picture.c writes these offsets, and
/// tests/runtime/layout_contract.c checks them against the SDK struct.
pub const SHOT_INFO: [(&str, usize); 28] = [
    ("BYTES", 56),
    ("SIZE", 0),
    ("KNOWN", 4),
    ("AV", 8),
    ("TV", 12),
    ("SV", 16),
    ("SCENE_EV", 20),
    ("COMPENSATION", 24),
    ("EXPOSURE_US", 28),
    ("F_NUMBER", 32),
    ("ISO", 34),
    ("FOCAL", 36),
    ("FOCAL_35MM", 38),
    ("PROGRAM", 40),
    ("METERING", 41),
    ("FLASH", 42),
    ("TAKEN", 44),
    ("ROLL", 52),
    ("PITCH", 54),
    ("KNOWN_EXPOSURE", 0x01),
    ("KNOWN_COMPENSATION", 0x02),
    ("KNOWN_FOCAL", 0x04),
    ("KNOWN_TAKEN", 0x08),
    ("KNOWN_FLASH", 0x10),
    ("KNOWN_PROGRAM", 0x20),
    ("KNOWN_METERING", 0x40),
    ("KNOWN_LEVEL", 0x80),
    ("KNOWN_ALL", 0xff),
];
/// The canvas table after the shot ring (runtime/canvas_shot.h): an entry of
/// `CANVAS_ENTRY_SIZE` bytes for each developed picture with a border that
/// is not encoded yet. Continuous shooting develops into banks in turn.
pub const CANVAS_TABLE: usize = PICTURE_MASKS + SHOT_ENTRY + SHOT_STRIDE * SHOT_ENTRIES;
pub const CANVAS_ENTRIES: usize = 4;
pub const CANVAS_ENTRY_SIZE: usize = 80;
/// The picture scratch after the records: the masks, the shot ring, then the
/// canvas table.
pub const PICTURE_SCRATCH: usize = CANVAS_TABLE + CANVAS_ENTRIES * CANVAS_ENTRY_SIZE;
/// Bytes of the live-view labels and glyphs after the menu text
/// (`artwork::overlay_labels`).
pub const LABELS_SIZE: usize = 88576;
/// The text area, a script array of its own (`HOST_TEXT_AREA`): the menu
/// text, then the live-view labels.
pub const TEXT_AREA_SIZE: usize = menu_text::TEXT_SIZE + LABELS_SIZE;
/// The profile table after the picture scratch (runtime/profile.h): for each
/// listed module its code start, its code end, and 8
/// ASCII bytes of its name, then a
/// counter slot of calls, cycles, and the largest call for each core point
/// and for each module and kind.
pub const PROFILE: usize = PICTURE_SCRATCH;
pub const PROFILE_MODULE_SIZE: usize = 16;
pub const PROFILE_NAME_BYTES: usize = 8;
/// The modules that the profile counts: each listed one.
pub const PROFILE_MODULES: usize = MODULES_MAX;
pub const PROFILE_SLOTS: usize = PROFILE_MODULES * PROFILE_MODULE_SIZE;
pub const PROFILE_SLOT_SIZE: usize = 12;
/// The core points, in slot order: the name in the profile file, and the C
/// name of the slot without the `GRKIT_PROFILE_` prefix.
pub const PROFILE_POINTS: [(&str, &str); 7] = [
    ("frame.bind", "FRAME_BIND"),
    ("frame.prepare", "FRAME_PREPARE"),
    ("frame.paint", "FRAME_PAINT"),
    ("picture.post", "PICTURE_POST"),
    ("picture.encode", "PICTURE_ENCODE"),
    ("menu.icon", "MENU_ICON"),
    ("picture.grain", "PICTURE_GRAIN"),
];
/// The module kinds, in slot order: a layer paint, a plane filter, and an
/// event handler, timer, or UI callback in the App task.
pub const PROFILE_KINDS: [(&str, &str); 3] =
    [("paint", "PAINT"), ("filter", "FILTER"), ("call", "CALL")];
pub const PROFILE_SLOT_COUNT: usize = PROFILE_POINTS.len() + PROFILE_MODULES * PROFILE_KINDS.len();
/// The log of the modules after the counter slots (`debug_log` of
/// runtime/sdk/grkit.h): the number of lines since the start, then the last
/// `PROFILE_LOG_LINES` lines. Line n is at index n modulo that number: n + 1
/// once the line is complete, its value, then `PROFILE_LOG_TEXT` ASCII bytes
/// with the module name and the text.
pub const PROFILE_LOG: usize = PROFILE + PROFILE_SLOTS + PROFILE_SLOT_COUNT * PROFILE_SLOT_SIZE;
pub const PROFILE_LOG_HEADER: usize = 4;
pub const PROFILE_LOG_LINES: usize = 32;
pub const PROFILE_LOG_TEXT: usize = 56;
pub const PROFILE_LOG_LINE_SIZE: usize = 8 + PROFILE_LOG_TEXT;
const _: () = assert!(PROFILE_LOG_LINES.is_power_of_two());
pub const PROFILE_SIZE: usize =
    PROFILE_LOG - PROFILE + PROFILE_LOG_HEADER + PROFILE_LOG_LINES * PROFILE_LOG_LINE_SIZE;
/// The own red and blue curves of the native looks with Toning, which INSTALL
/// keeps so that a Toning change can make the record curves again: for each
/// slot the 256 u16 red samples, then the blue ones.
pub const TONE_CURVES: usize = PROFILE + PROFILE_SIZE;
pub const TONE_SLOTS: usize = 4;
pub const TONE_SLOT_SIZE: usize = 2 * 512;
/// The curves of a RAW development with its own Toning of a native look
/// (`HOST_DEVELOP_TONED`): the red, green, and blue curves of 256 u16 samples
/// each, as the record holds them.
pub const DEVELOP_CURVES: usize = TONE_CURVES + TONE_SLOTS * TONE_SLOT_SIZE;
pub const DEVELOP_CURVES_SIZE: usize = 3 * 512;
/// The softened curves of Fn Highlight below 0 (`soft_highlights`), one entry
/// for the live view and one for the other builds (`HOST_SOFT_BUILDS`). An
/// entry holds the curves that it softened, the level, and
/// `HOST_CURVE_CHANGES` (`SOFT_TAG` bytes), then the red, green, and blue
/// curves, 256 u16 samples each.
pub const SOFT_CURVES: usize = DEVELOP_CURVES + DEVELOP_CURVES_SIZE;
pub const SOFT_TAG: usize = 16;
pub const SOFT_ENTRY_SIZE: usize = SOFT_TAG + 3 * 512;
pub const SOFT_ENTRIES: usize = 2;
/// The tail, a script array of its own (`HOST_TAIL`): the picture scratch,
/// the profile table, the Toning curves, the curves of a development, then
/// the softened curves.
pub const TAIL_SIZE: usize = SOFT_CURVES + SOFT_ENTRIES * SOFT_ENTRY_SIZE;
// The summaries of every record in every menu language end before the
// value of a group page.
const _: () = assert!(
    menu_text::TEXT_SUMMARY
        + MAX_COUNT * crate::language::Language::ALL.len() * menu_text::SUMMARY_UNITS * 2
        <= menu_text::TEXT_GROUP_VALUE
);

/// Wraps `text` into a C comment.
pub(crate) fn comment(out: &mut String, text: &str) {
    let words: Vec<&str> = text.split_whitespace().collect();
    if words.is_empty() {
        return;
    }
    let mut lines = vec![String::new()];
    for word in words {
        let line = lines.last_mut().unwrap();
        if !line.is_empty() && line.len() + 1 + word.len() > 76 {
            lines.push(word.to_owned());
        } else {
            if !line.is_empty() {
                line.push(' ');
            }
            line.push_str(word);
        }
    }
    for (index, line) in lines.iter().enumerate() {
        out.push_str(if index == 0 { "/* " } else { "   " });
        out.push_str(line);
        out.push_str(if index + 1 == lines.len() {
            " */\n"
        } else {
            "\n"
        });
    }
}

fn define(out: &mut String, doc: &str, name: &str, value: impl std::fmt::Display) {
    comment(out, doc);
    writeln!(out, "#define GRKIT_{name} {value}").unwrap();
}

fn table(out: &mut String, fields: &[Field], hex: bool) {
    for field in fields {
        if hex {
            define(out, field.doc, field.name, format!("{:#x}", field.offset));
        } else {
            define(out, field.doc, field.name, field.offset);
        }
        if field.size > 4 && field.size % 4 == 0 && !hex {
            writeln!(out, "#define GRKIT_{}_WORDS {}", field.name, field.size / 4).unwrap();
        }
    }
}

fn array(out: &mut String, doc: &str, name: &str, values: &[impl std::fmt::Display]) {
    let values: Vec<String> = values.iter().map(ToString::to_string).collect();
    define(out, doc, name, format!("{{ {} }}", values.join(", ")));
}

/// The GRF file: the offset and the size of each field, the file sizes, and
/// the longest ID and name.
/// The settings of modules that a recipe holds (`recipes::SETTINGS`), each
/// as one entry of each list, and their modules.
fn recipe_settings(out: &mut String) {
    use crate::recipes::{layout, setting_modules, Owner, SETTINGS};
    let modules = setting_modules();
    comment(
        out,
        &format!(
            "The settings of modules that a recipe holds (grkit_core::recipes::SETTINGS): {}. \
             GRKIT_RECIPE_SETTING_IDS gives the handle of a capability (bit i of \
             GRKIT_RECIPE_SETTING_CORE), else the state file ID, which finds the setting \
             in the settings table. Its bits are at _SHIFTS in word _WORDS: one bit holds \
             it, then its value, at most _MASKS. Bit i of _COLOR_ONLY: GR IV Monochrome \
             does not hold it. Of _LOOK: it is part of the whole look. Of _WITH_PREVIOUS: \
             a save holds it only while setting i - 1 is not 0. Of _MORE_OF: it holds \
             the values of an earlier setting past the bits of that one and is no setting \
             of its own. _MORE gives the setting that holds the values of each past its \
             bits, else 0: there value v is value _MASKS + 1 + v, and the bits of the \
             setting hold _FALLBACKS, which an earlier build applies. Of _REFINES: it \
             tells apart the last values of an earlier setting and is no setting of its \
             own. _REFINE gives the setting that tells apart the values of each from \
             _REFINE_FIRSTS on, else 0: there value v is value _REFINE_FIRSTS + v, and \
             the bits of the setting hold _REFINE_FIRSTS. _OWNERS gives 1 + the \
             earlier setting that each belongs to, else 0: while that one is not 0, a \
             recipe without the setting has value _DEFAULTS. _COME_WITH gives the \
             effect that each came later than: 0 none, 1 Grain, else 2 + the earlier \
             setting. A recipe that holds that effect without the setting has 0. _MODULES gives the \
             module of each, by its position in GRKIT_RECIPE_MODULES: {}.",
            SETTINGS
                .iter()
                .map(|s| s.name())
                .collect::<Vec<_>>()
                .join(", "),
            modules.join(", ")
        ),
    );
    let list = |values: Vec<u32>| {
        values
            .iter()
            .map(|value| format!("{value}U"))
            .collect::<Vec<_>>()
            .join(", ")
    };
    let mask = |flag: fn(&crate::recipes::Setting) -> bool| {
        SETTINGS
            .iter()
            .enumerate()
            .fold(0u32, |mask, (i, s)| mask | u32::from(flag(s)) << i)
    };
    let ids = SETTINGS
        .iter()
        .map(|setting| {
            match capabilities::CAPABILITIES
                .iter()
                .position(|capability| capability.name() == setting.key)
            {
                Some(index) => capabilities::HANDLE_BASE + index as u32,
                None => crate::grm::state_id(setting.module, setting.key),
            }
        })
        .collect();
    writeln!(out, "#define GRKIT_RECIPE_SETTINGS {}U", SETTINGS.len()).unwrap();
    writeln!(out, "#define GRKIT_RECIPE_SETTING_IDS {}", list(ids)).unwrap();
    writeln!(
        out,
        "#define GRKIT_RECIPE_SETTING_CORE {}U",
        mask(|s| s.key.starts_with("CORE."))
    )
    .unwrap();
    let places = layout::SETTING_PLACES;
    writeln!(
        out,
        "#define GRKIT_RECIPE_SETTING_WORDS {}",
        list(places.iter().map(|&(word, _)| word as u32).collect())
    )
    .unwrap();
    writeln!(
        out,
        "#define GRKIT_RECIPE_SETTING_SHIFTS {}",
        list(places.iter().map(|&(_, shift)| shift).collect())
    )
    .unwrap();
    writeln!(
        out,
        "#define GRKIT_RECIPE_SETTING_MASKS {}",
        list(layout::SETTING_MASKS.to_vec())
    )
    .unwrap();
    writeln!(
        out,
        "#define GRKIT_RECIPE_SETTING_COLOR_ONLY {}U",
        mask(|s| s.color_only)
    )
    .unwrap();
    writeln!(
        out,
        "#define GRKIT_RECIPE_SETTING_LOOK {}U",
        mask(|s| s.look)
    )
    .unwrap();
    writeln!(
        out,
        "#define GRKIT_RECIPE_SETTING_WITH_PREVIOUS {}U",
        mask(|s| s.with_previous)
    )
    .unwrap();
    writeln!(
        out,
        "#define GRKIT_RECIPE_SETTING_MORE_OF {}U",
        mask(|s| s.more_of.is_some())
    )
    .unwrap();
    writeln!(
        out,
        "#define GRKIT_RECIPE_SETTING_MORE {}",
        list(
            (0..SETTINGS.len())
                .map(|i| crate::recipes::more_values(i).map_or(0, |more| more as u32))
                .collect()
        )
    )
    .unwrap();
    writeln!(
        out,
        "#define GRKIT_RECIPE_SETTING_FALLBACKS {}",
        list(
            (0..SETTINGS.len())
                .map(|i| {
                    crate::recipes::more_values(i)
                        .and_then(|more| SETTINGS[more].more_of)
                        .map_or(0, |more| u32::from(more.fallback))
                })
                .collect()
        )
    )
    .unwrap();
    writeln!(
        out,
        "#define GRKIT_RECIPE_SETTING_REFINES {}U",
        mask(|s| s.refines.is_some())
    )
    .unwrap();
    writeln!(
        out,
        "#define GRKIT_RECIPE_SETTING_REFINE {}",
        list(
            (0..SETTINGS.len())
                .map(|i| crate::recipes::refined_by(i).map_or(0, |refine| refine as u32))
                .collect()
        )
    )
    .unwrap();
    writeln!(
        out,
        "#define GRKIT_RECIPE_SETTING_REFINE_FIRSTS {}",
        list(
            (0..SETTINGS.len())
                .map(|i| {
                    crate::recipes::refined_by(i)
                        .and_then(|refine| SETTINGS[refine].refines)
                        .map_or(0, |refine| u32::from(refine.first))
                })
                .collect()
        )
    )
    .unwrap();
    writeln!(
        out,
        "#define GRKIT_RECIPE_SETTING_OWNERS {}",
        list(
            SETTINGS
                .iter()
                .map(|s| s.belongs.map_or(0, |belongs| belongs.to as u32 + 1))
                .collect()
        )
    )
    .unwrap();
    writeln!(
        out,
        "#define GRKIT_RECIPE_SETTING_DEFAULTS {}",
        list(
            SETTINGS
                .iter()
                .map(|s| s.belongs.map_or(0, |belongs| u32::from(belongs.default)))
                .collect()
        )
    )
    .unwrap();
    writeln!(
        out,
        "#define GRKIT_RECIPE_SETTING_COME_WITH {}",
        list(
            SETTINGS
                .iter()
                .map(|s| match s.comes_with {
                    None => 0,
                    Some(Owner::Grain) => 1,
                    Some(Owner::Setting(owner)) => owner as u32 + 2,
                })
                .collect()
        )
    )
    .unwrap();
    writeln!(
        out,
        "#define GRKIT_RECIPE_SETTING_MODULES {}",
        list(
            SETTINGS
                .iter()
                .map(|s| modules.iter().position(|&m| m == s.module).unwrap() as u32)
                .collect()
        )
    )
    .unwrap();
    writeln!(out, "#define GRKIT_RECIPE_MODULES {}U", modules.len()).unwrap();
    // The settings that Follow Film sets (runtime/follow_film.h), by their
    // index in the lists above.
    for (define, name) in [
        ("GRAIN_STYLE", "GRAIN.STYLE"),
        ("HALATION_COLOR", "GLOW.HALATION_COLOR"),
    ] {
        let index = SETTINGS
            .iter()
            .position(|s| s.more_of.is_none() && s.refines.is_none() && s.name() == name)
            .unwrap();
        writeln!(out, "#define GRKIT_RECIPE_SETTING_{define} {index}U").unwrap();
    }
    added_settings(out);
    recipe_off(out);
}

/// Each module setting that came later than one that it is used with
/// (`recipes::Belongs`, `recipes::Owner` with the style for Grain), for
/// the readers of a photo and of a set of the mode dial
/// (`runtime/setting_table.h`).
fn added_settings(out: &mut String) {
    use crate::recipes::{Owner, SETTINGS};
    let name = |index: usize| (SETTINGS[index].module, SETTINGS[index].key);
    let added: Vec<String> = SETTINGS
        .iter()
        .filter_map(|setting| {
            let (owner, default) = match (setting.belongs, setting.comes_with) {
                (Some(belongs), _) => (name(belongs.to), belongs.default),
                (None, Some(Owner::Grain)) => (("GRAIN", "STYLE"), 0),
                (None, Some(Owner::Setting(owner))) => (name(owner), 0),
                (None, None) => return None,
            };
            Some(format!(
                "{{{}U, {}U, {default}U}}",
                crate::grm::state_id(owner.0, owner.1),
                crate::grm::state_id(setting.module, setting.key),
            ))
        })
        .collect();
    comment(
        out,
        "The module settings that came later than a setting that they are used with: \
         the state file ID of that one, their own ID, and their default. A photo or a \
         set of the mode dial that holds the first without the second is from before \
         it, and has the default.",
    );
    writeln!(out, "#define GRKIT_ADDED_SETTINGS {}", added.join(", ")).unwrap();
}

/// The words of the Off row of the Recipes page (`recipes::off_recipe`):
/// one for the color lines, whose words are the same, and one for GR IV
/// Monochrome.
fn recipe_off(out: &mut String) {
    use crate::recipes::{off_recipe, Family};
    let words = |family| {
        off_recipe(family)
            .words()
            .unwrap()
            .iter()
            .map(|word| format!("{word}U"))
            .collect::<Vec<_>>()
            .join(", ")
    };
    let color = words(Family::Gr3);
    assert_eq!(
        color,
        words(Family::Gr4),
        "the color lines share the Off words"
    );
    comment(
        out,
        "The words of the Off row of the Recipes page (grkit_core::recipes::off_recipe): \
         Film Look Off, Standard with neutral levels and no native grain, Grain, Bloom, \
         Halation, and the border Off, and Auto white balance without a shift. \
         _MONOCHROME_WORDS: Monochrome Standard, without a white balance.",
    );
    writeln!(out, "#define GRKIT_OFF_RECIPE_WORDS {color}").unwrap();
    writeln!(
        out,
        "#define GRKIT_OFF_RECIPE_MONOCHROME_WORDS {}",
        words(Family::Gr4Monochrome)
    )
    .unwrap();
}

/// The recipe library: the offset and the size of each field.
fn recipe_table(out: &mut String) {
    comment(
        out,
        "A GRKR0001 recipe library has GRKIT_RCP_HEADER_SIZE bytes, then \
         GRKIT_RCP_RECORD_SIZE bytes for each of at most GRKIT_RCP_MAX recipes.",
    );
    writeln!(
        out,
        "#define GRKIT_RCP_HEADER_SIZE {}U",
        recipes::HEADER_SIZE
    )
    .unwrap();
    writeln!(
        out,
        "#define GRKIT_RCP_RECORD_SIZE {}U",
        recipes::RECORD_SIZE
    )
    .unwrap();
    writeln!(out, "#define GRKIT_RCP_MAX {}U", recipes::LIBRARY_MAX).unwrap();
    writeln!(out, "#define GRKIT_RCP_NAME_UNITS {}U", recipes::NAME_UNITS).unwrap();
    comment(
        out,
        "The family byte of a record: the camera line whose INSTALL imports it.",
    );
    for (name, family) in [
        ("GR3", recipes::Family::Gr3),
        ("GR4", recipes::Family::Gr4),
        ("GR4_MONOCHROME", recipes::Family::Gr4Monochrome),
    ] {
        writeln!(out, "#define GRKIT_RCP_FAMILY_{name} {}U", family.code()).unwrap();
    }
    for field in RCP_FIELDS.iter().chain(RCP_RECORD_FIELDS) {
        define(out, field.doc, field.name, format!("{}U", field.offset));
    }
}

fn grf_table(out: &mut String) {
    comment(
        out,
        "A GRFX0001 effect file has GRKIT_GRF_SIZE bytes, or GRKIT_GRF_MAX_SIZE with \
         hue levels (feature 16). Each byte that no field holds is zero.",
    );
    writeln!(out, "#define GRKIT_GRF_SIZE {}U", effects::SIZE).unwrap();
    writeln!(
        out,
        "#define GRKIT_GRF_MAX_SIZE {}U",
        effects::SIZE_WITH_LEVELS
    )
    .unwrap();
    for field in GRF_FIELDS {
        define(out, field.doc, field.name, format!("{}U", field.offset));
        writeln!(out, "#define GRKIT_{}_SIZE {}U", field.name, field.size).unwrap();
    }
    writeln!(out, "#define GRKIT_GRF_ID_MAX {}U", effects::ID_MAX).unwrap();
    writeln!(out, "#define GRKIT_GRF_NAME_MAX {}U", effects::NAME_MAX).unwrap();
}

/// The GRF extension features, and the hue sectors that INSTALL expands into the
/// MultiAxial set of a record (`effects`, `hue`).
fn hue_tables(out: &mut String) {
    writeln!(out, "#define GRKIT_FEATURE_POST {}U", effects::FEATURE_POST).unwrap();
    writeln!(
        out,
        "#define GRKIT_FEATURE_SELECTIVE {}U",
        effects::FEATURE_SELECTIVE
    )
    .unwrap();
    writeln!(
        out,
        "#define GRKIT_FEATURE_HUE {}U",
        effects::FEATURE_HUE_SECTORS
    )
    .unwrap();
    writeln!(
        out,
        "#define GRKIT_FEATURE_HUE_LEVELS {}U",
        effects::FEATURE_HUE_LEVELS
    )
    .unwrap();
    writeln!(
        out,
        "#define GRKIT_FEATURE_NATIVE_LOOK {}U",
        effects::FEATURE_NATIVE_LOOK
    )
    .unwrap();
    writeln!(
        out,
        "#define GRKIT_FEATURE_FN_DEFAULTS {}U",
        effects::FEATURE_FN_DEFAULTS
    )
    .unwrap();
    writeln!(out, "#define GRKIT_FEATURE_FILM {}U", effects::FEATURE_FILM).unwrap();
    comment(
        out,
        "The flags of the film of feature 128 (grkit_core::film), and the largest \
         exposure index. The smallest is 1.",
    );
    writeln!(out, "#define GRKIT_FILM_POSITIVE {}U", film::FLAG_POSITIVE).unwrap();
    writeln!(out, "#define GRKIT_FILM_CINE {}U", film::FLAG_CINE).unwrap();
    writeln!(
        out,
        "#define GRKIT_FILM_WEAK_ANTIHALATION {}U",
        film::FLAG_WEAK_ANTIHALATION
    )
    .unwrap();
    writeln!(out, "#define GRKIT_FILM_ISO_MAX {}U", film::ISO_MAX).unwrap();
    define(
        out,
        "The default Fn adjustments of feature 64: 9 i8 (-4..4) in the order of \
         GRKIT_RECORD_PARAMETERS, in a file of GRKIT_GRF_MAX_SIZE bytes.",
        "GRF_FN_DEFAULTS",
        format!("{}U", effects::FN_DEFAULTS),
    );
    writeln!(
        out,
        "#define GRKIT_GRF_FN_DEFAULTS_END {}U",
        effects::FN_DEFAULTS_END
    )
    .unwrap();
    writeln!(out, "#define GRKIT_HUE_SIZE {}U", hue::SIZE).unwrap();
    writeln!(out, "#define GRKIT_HUE_MATRICES {}U", hue::SECTORS * 6).unwrap();
    define(
        out,
        "Hue levels of feature 16: the sectors of levels 1 to 3 after the first \
         GRKIT_GRF_SIZE bytes.",
        "HUE_LEVEL_OFFSET",
        format!("{}U", effects::SIZE),
    );
    writeln!(out, "#define GRKIT_HUE_LEVEL_SIZE {}U", hue::LEVEL_SIZE).unwrap();
    array(
        out,
        "The fixed breakpoints of the weight curve, control fields 18..20.",
        "HUE_BORDERS",
        &hue::BORDERS,
    );
    array(
        out,
        "The quadrant bounds and the bank of each segment: 11 equal sectors, sector k \
         in bank k + 1.",
        "HUE_BOUNDS",
        &hue::BOUNDS,
    );
    array(out, "", "HUE_SELECTORS", &hue::SELECTORS);
    array(
        out,
        "Control fields 1..8 that spread the levels, and those for a capture with \
         highlight correction, which halves the stage's input.",
        "HUE_LEVEL_CONTROL",
        &hue::LEVEL_CONTROL,
    );
    array(
        out,
        "",
        "HUE_LEVEL_CONTROL_HALVED",
        &hue::LEVEL_CONTROL_HALVED,
    );
    define(
        out,
        "A native look (feature 32, grkit_core::native_look): 16 u16 bounds, 20 u8 \
         bank selectors, 21 u16 control fields, and 5 u16 level gains from GRKIT_GRF_HUE; \
         and 12 x 6 i16 level-0 coefficients and 4 x 12 x 6 i8 corrections of levels 1 \
         to 4 from GRKIT_GRF_SIZE.",
        "NATIVE_BOUNDS",
        format!("{}U", native_look::BOUNDS),
    );
    for (name, value) in [
        ("NATIVE_SELECTORS", native_look::SELECTORS),
        ("NATIVE_CONTROL", native_look::CONTROL),
        ("NATIVE_GAINS", native_look::GAINS),
        ("NATIVE_HEAD_END", native_look::HEAD_END),
        ("NATIVE_MATRICES", native_look::MATRICES),
        ("NATIVE_CORRECTIONS", native_look::CORRECTIONS),
        ("NATIVE_END", native_look::END),
    ] {
        writeln!(out, "#define GRKIT_{name} {value}U").unwrap();
    }
}

/// The icon IDs and host icon slots (`HOST_ICONS`, `ICON_RANGES`). The IDs
/// are plain numbers, so the ARM assembly can load them too.
fn icon_ids(out: &mut String) {
    comment(
        out,
        "Icon IDs: the camera's own icons are below GRKIT_ICON_FIRST. Host slot \
         s has the ID GRKIT_HOST_ICON_TOP - s; GRKIT_ICON_SLOT_<name> is the \
         first slot of a host icon and GRKIT_ICON_SLOTS_<name> its slots. IDs \
         only reach transient menu widgets, so they can change between \
         releases.",
    );
    writeln!(out, "#define GRKIT_ICON_FIRST {ICON_FIRST:#x}").unwrap();
    writeln!(out, "#define GRKIT_HOST_ICON_TOP {HOST_ICON_TOP:#x}").unwrap();
    let mut slot = 0;
    for icon in &HOST_ICONS {
        let id = HOST_ICON_TOP as usize - slot;
        writeln!(out, "#define GRKIT_ICON_SLOT_{} {slot}", icon.name).unwrap();
        writeln!(out, "#define GRKIT_ICON_SLOTS_{} {}", icon.name, icon.slots).unwrap();
        if icon.slots == 1 {
            writeln!(out, "#define GRKIT_ICON_{} {id:#x}", icon.name).unwrap();
        } else {
            writeln!(out, "#define GRKIT_ICON_{}(n) ({id:#x}-(n))", icon.name).unwrap();
        }
        slot += icon.slots;
    }
    let mut first = ICON_FIRST as usize;
    for range in &ICON_RANGES {
        writeln!(out, "#define GRKIT_ICON_{}(n) ({first:#x}+(n))", range.name).unwrap();
        first += range.size;
    }
    writeln!(
        out,
        "#define GRKIT_ICON_EFFECT(n) ({:#x}+(n))",
        HOST_ICON_TOP + 1
    )
    .unwrap();
}

/// The contents of `runtime/abi.h`.
pub fn header() -> String {
    let mut out = String::new();
    comment(
        &mut out,
        "Generated from crates/grkit-core/src/abi/. Do not edit: change the \
         tables there, then run GRKIT_UPDATE_GENERATED=1 cargo test -p grkit-core \
         --test generated.",
    );
    out.push_str("#ifndef GRKIT_ABI_H\n#define GRKIT_ABI_H\n\n");

    comment(
        &mut out,
        "The private header: the start of the registry array. ARM code addresses \
         it through the literal GRKIT_HEADER_REFERENCE, which the installer relocates.",
    );
    writeln!(out, "#define GRKIT_HEADER_REFERENCE {HEADER_REFERENCE:#x}").unwrap();
    writeln!(out, "#define GRKIT_HOST_HEADER_SIZE {HOST_HEADER_SIZE}").unwrap();
    comment(
        &mut out,
        "The most module pages, layers, and plane filters that the header holds.",
    );
    writeln!(out, "#define GRKIT_MODULE_PAGES_MAX {MODULE_PAGES_MAX}").unwrap();
    writeln!(out, "#define GRKIT_MODULE_PAGE_WORDS {MODULE_PAGE_WORDS}").unwrap();
    writeln!(out, "#define GRKIT_MODULE_LAYERS_MAX {MODULE_LAYERS_MAX}").unwrap();
    writeln!(out, "#define GRKIT_MODULE_FILTERS_MAX {MODULE_FILTERS_MAX}").unwrap();
    writeln!(out, "#define GRKIT_INDICATORS_MAX {INDICATORS_MAX}").unwrap();
    writeln!(out, "#define GRKIT_STATUS_ICONS_MAX {STATUS_ICONS_MAX}").unwrap();
    comment(
        &mut out,
        "The AF tables of Low-Light AF, the bytes of their copies, and the entries of the AF log and the \
         bytes of each (runtime/focus.h).",
    );
    writeln!(out, "#define GRKIT_FOCUS_TABLES {FOCUS_TABLES}U").unwrap();
    writeln!(out, "#define GRKIT_FOCUS_TABLE_BYTES {FOCUS_TABLE_BYTES}U").unwrap();
    writeln!(out, "#define GRKIT_FOCUS_LOG_ENTRIES {FOCUS_LOG_ENTRIES}U").unwrap();
    writeln!(out, "#define GRKIT_FOCUS_LOG_ENTRY {FOCUS_LOG_ENTRY}U").unwrap();
    comment(
        &mut out,
        "The recipes (runtime/recipes.h): the most recipes, the most recipes \
         that are on, the most undo steps, and the words of one recipe. The \
         recipes that are on come first. In the recipe file, word w of recipe n has \
         the key GRKIT_RECIPE_KEY_BASE + w * GRKIT_RECIPE_KEY_STRIDE + n. The \
         name of a recipe has GRKIT_RECIPE_NAME_WORDS words of four 7-bit \
         characters, at most GRKIT_RECIPE_NAME_CHARS; word w of the name of \
         recipe n has the key GRKIT_RECIPE_NAME_KEY_BASE + w * \
         GRKIT_RECIPE_KEY_STRIDE + n. The words after the names have one key \
         each from GRKIT_RECIPE_IMPORTED_KEY: the hash of the imported package \
         library, and the ID of recipe n at GRKIT_RECIPE_ID_KEY_BASE + n \
         (grkit_core::runtime::recipe_key). A recipe ID is a generated number, \
         1 to GRKIT_RECIPE_ID_MAX (runtime/recipe_id.h). The undo steps are not \
         saved.",
    );
    writeln!(out, "#define GRKIT_RECIPE_SLOTS {RECIPE_SLOTS}U").unwrap();
    writeln!(out, "#define GRKIT_RECIPE_ON_MAX {RECIPE_ON_MAX}U").unwrap();
    writeln!(out, "#define GRKIT_RECIPE_UNDO {RECIPE_UNDO}U").unwrap();
    writeln!(out, "#define GRKIT_RECIPE_WORDS {RECIPE_WORDS}U").unwrap();
    writeln!(out, "#define GRKIT_RECIPE_NAME_CHARS {RECIPE_NAME_CHARS}U").unwrap();
    writeln!(out, "#define GRKIT_RECIPE_NAME_WORDS {RECIPE_NAME_WORDS}U").unwrap();
    writeln!(out, "#define GRKIT_DIAL_USER_MODES {DIAL_USER_MODES}U").unwrap();
    comment(
        &mut out,
        "The bit layout of the recipe words (grkit_core::recipes::layout): the \
         index of each word, then for each field its _SHIFT and the _MASK of its \
         value after the shift, and the bit of each flag.",
    );
    for (name, value) in crate::recipes::layout::C_DEFINES {
        if *value > 0xff {
            writeln!(out, "#define GRKIT_RECIPE_{name} {value:#010x}U").unwrap();
        } else {
            writeln!(out, "#define GRKIT_RECIPE_{name} {value}U").unwrap();
        }
    }
    recipe_settings(&mut out);
    writeln!(
        out,
        "#define GRKIT_RECIPE_KEY_BASE {}U",
        crate::runtime::RECIPE_KEY_BASE
    )
    .unwrap();
    writeln!(
        out,
        "#define GRKIT_RECIPE_KEY_STRIDE {}U",
        crate::runtime::RECIPE_KEY_STRIDE
    )
    .unwrap();
    writeln!(
        out,
        "#define GRKIT_RECIPE_NAME_KEY_BASE {}U",
        crate::runtime::RECIPE_NAME_KEY_BASE
    )
    .unwrap();
    for (name, value) in [
        ("IMPORTED_KEY", crate::runtime::RECIPE_IMPORTED_KEY),
        ("ID_KEY_BASE", crate::runtime::RECIPE_ID_KEY_BASE),
        ("ID_MAX", crate::runtime::RECIPE_ID_MAX),
    ] {
        writeln!(out, "#define GRKIT_RECIPE_{name} {value}U").unwrap();
    }
    comment(
        &mut out,
        "The snapshot of a user mode of the mode dial: the GRKit settings that \
         Save Current Settings keeps in it (runtime/mode_dial.h, \
         grkit_core::abi::DIAL_SET_WORDS): GRKIT_DIAL_SET_WORDS \
         words, the number of pairs + 1 (0 without a set), a word for each of \
         the first capabilities, the Fn adjustments and the Toning of the \
         effect, GRKIT_DIAL_SET_PAIRS pairs of a state file ID and a value, \
         then a word for each other capability. Capability n has the word \
         GRKIT_DIAL_SET_CORE_WORDS[n]. The effect word is 0 for Off, else \
         GRKIT_DIAL_SET_EFFECT with the recipe code of the effect. In their \
         file, word w of user mode u (0 for U1) has the key \
         GRKIT_DIAL_SET_KEY_BASE + u * GRKIT_DIAL_SET_KEY_STRIDE + w, and a word \
         is at most GRKIT_DIAL_SET_VALUE_MAX.",
    );
    for (name, value) in [
        ("PAIRS", DIAL_SET_PAIRS as u32),
        ("COUNT", DIAL_SET_COUNT as u32),
        ("CORE", DIAL_SET_CORE as u32),
        ("FN", DIAL_SET_FN as u32),
        ("TONING", DIAL_SET_TONING as u32),
        ("PAIR", DIAL_SET_PAIR as u32),
        ("MORE", DIAL_SET_MORE as u32),
        ("WORDS", DIAL_SET_WORDS as u32),
        ("EFFECT", DIAL_SET_EFFECT),
        ("KEY_BASE", crate::runtime::DIAL_SET_KEY_BASE),
        ("KEY_STRIDE", crate::runtime::DIAL_SET_KEY_STRIDE),
        ("VALUE_MAX", crate::runtime::DIAL_SET_VALUE_MAX),
    ] {
        writeln!(out, "#define GRKIT_DIAL_SET_{name} {value}U").unwrap();
    }
    let words: Vec<_> = (0..capabilities::CAPABILITIES.len())
        .map(|index| format!("{}U", dial_set_core_word(index)))
        .collect();
    writeln!(
        out,
        "#define GRKIT_DIAL_SET_CORE_WORDS {{{}}}",
        words.join(", ")
    )
    .unwrap();
    comment(
        &mut out,
        "What a user mode does (GRKIT_HOST_DIAL_SLOTS, runtime/mode_dial.h): \
         GRKIT_DIAL_SLOT_WORDS words, its value, GRKIT_DIAL_VALUE_ON, \
         GRKIT_DIAL_VALUE_OFF, or GRKIT_DIAL_VALUE_SNAPSHOT, and a fingerprint \
         of the name that the core gave its native slot with the snapshot. In \
         the file of the sets, word w of user mode u (0 for U1) has the key \
         GRKIT_DIAL_SLOT_KEY_BASE + u * GRKIT_DIAL_SLOT_WORDS + w, and \
         GRKIT_HOST_DIAL_SHARED_OFF the key after the last of them.",
    );
    for (name, value) in [
        ("VALUE", DIAL_SLOT_VALUE as u32),
        ("NAME", DIAL_SLOT_NAME as u32),
        ("WORDS", DIAL_SLOT_WORDS as u32),
        ("KEY_BASE", crate::runtime::DIAL_SLOT_KEY_BASE),
    ] {
        writeln!(out, "#define GRKIT_DIAL_SLOT_{name} {value}U").unwrap();
    }
    comment(
        &mut out,
        "The copy of the switch, Enable at Start, Distance Unit, Uncropped RAW, \
         Simplified Info. Battery, Custom Picture, Show Text, Effect Icons in \
         Playback, Battery Percentage, Partial Color Base, Follow Film, and \
         Exposure Preview, the focus settings, UTC Offset, and Snap Dial (GRKIT_HOST_MANAGE_COPY, \
         runtime/manage.h): each as its value + 1, or \
         0 without a copy. In the file of the sets, word w has the key \
         GRKIT_MANAGE_COPY_KEY + w.",
    );
    for (name, value) in [
        ("SWITCH", MANAGE_COPY_SWITCH as u32),
        ("START", MANAGE_COPY_START as u32),
        ("UNIT", MANAGE_COPY_UNIT as u32),
        ("RAW", MANAGE_COPY_RAW as u32),
        ("BATTERY", MANAGE_COPY_BATTERY as u32),
        ("GOODBYE", MANAGE_COPY_GOODBYE as u32),
        ("GOODBYE_TEXT", MANAGE_COPY_GOODBYE_TEXT as u32),
        ("PLAYBACK_INFO", MANAGE_COPY_PLAYBACK_INFO as u32),
        ("BATTERY_PERCENT", MANAGE_COPY_BATTERY_PERCENT as u32),
        ("KEEP_LOOK", MANAGE_COPY_KEEP_LOOK as u32),
        ("FOLLOW_FILM", MANAGE_COPY_FOLLOW_FILM as u32),
        ("EXPOSURE_PREVIEW", MANAGE_COPY_EXPOSURE_PREVIEW as u32),
        ("LOW_AF", MANAGE_COPY_LOW_AF as u32),
        ("AFC_FAST", MANAGE_COPY_AFC_FAST as u32),
        ("AF_SNAP", MANAGE_COPY_AF_SNAP as u32),
        ("SNAP_SET", MANAGE_COPY_SNAP_SET as u32),
        ("UTC_OFFSET", MANAGE_COPY_UTC_OFFSET as u32),
        ("SNAP_DIAL", MANAGE_COPY_SNAP_DIAL as u32),
        ("WORDS", MANAGE_COPY_WORDS as u32),
        ("KEY", crate::runtime::MANAGE_COPY_KEY),
    ] {
        writeln!(out, "#define GRKIT_MANAGE_COPY_{name} {value}U").unwrap();
    }
    for (name, value) in [
        ("ON", DIAL_VALUE_ON),
        ("OFF", DIAL_VALUE_OFF),
        ("SNAPSHOT", DIAL_VALUE_SNAPSHOT),
    ] {
        writeln!(out, "#define GRKIT_DIAL_VALUE_{name} {value}U").unwrap();
    }
    writeln!(
        out,
        "#define GRKIT_MODULE_SETTINGS_MAX {}",
        MODULE_SETTINGS_MAX
    )
    .unwrap();
    writeln!(
        out,
        "#define GRKIT_MODULE_OWN_SETTINGS {MODULE_OWN_SETTINGS}U"
    )
    .unwrap();
    comment(
        &mut out,
        "The most modules that GRKit lists, and the words of the largest script \
         array, which holds the module array.",
    );
    writeln!(out, "#define GRKIT_MODULES_MAX {}U", MODULES_MAX).unwrap();
    writeln!(
        out,
        "#define GRKIT_MODULE_ARRAY_WORDS {}U",
        MODULE_ARRAY_WORDS
    )
    .unwrap();
    comment(
        &mut out,
        "The row views of the borrowed native settings page: the ADJ Order page \
         has a row for each listed module. Without a suffix, for the assembler.",
    );
    writeln!(out, "#define GRKIT_SUBMENU_ROWS {}", MODULES_MAX).unwrap();
    comment(
        &mut out,
        "Icon slots: the host icons, then the effect icons, then the module \
         tiles, in chunks of GRKIT_ICONS_PER_CHUNK (GRKIT_HOST_ICON_CHUNKS). \
         GRKIT_ICON_MODULE_TILE(n) is the icon ID of module tile n.",
    );
    writeln!(out, "#define GRKIT_HOST_ICON_COUNT {}", HOST_ICON_COUNT).unwrap();
    writeln!(out, "#define GRKIT_ICONS_PER_CHUNK {}", ICONS_PER_CHUNK).unwrap();
    writeln!(out, "#define GRKIT_MODULE_TILES_MAX {}", MODULE_TILES_MAX).unwrap();
    writeln!(out, "#define GRKIT_EFFECTS_LISTED {}U", EFFECTS_LISTED).unwrap();
    icon_ids(&mut out);
    // A change of a saved selection: the loader saves after the count changes.
    writeln!(
        out,
        "#define GRKIT_STATE_CHANGED(h) (++(h)[GRKIT_HOST_STATE_CHANGES/4])"
    )
    .unwrap();
    // A change of the recipes: the loader saves the recipe file.
    writeln!(
        out,
        "#define GRKIT_RECIPES_CHANGED(h) (++(h)[GRKIT_HOST_RECIPE_CHANGES/4])"
    )
    .unwrap();
    writeln!(out, "#define GRKIT_HOST_MAGIC_VALUE {HOST_MAGIC_VALUE:#x}").unwrap();
    writeln!(out, "#define GRKIT_HOST_VERSION_VALUE {HOST_VERSION_VALUE}").unwrap();
    for (name, value) in [
        ("UPDATE_WAITING", UPDATE_WAITING),
        ("UPDATE_CONFIRMED", UPDATE_CONFIRMED),
        ("UPDATE_READY", UPDATE_READY),
        ("CUE_PENDING", CUE_PENDING),
        ("CUE_UPDATE_READY", CUE_UPDATE_READY),
        ("CUE_UPDATE_RESTART", CUE_UPDATE_RESTART),
    ] {
        writeln!(out, "#define GRKIT_{name} {value}U").unwrap();
    }
    table(&mut out, HEADER_FIELDS, false);
    table(&mut out, PERSIST_FIELDS, false);
    for (name, value) in [
        ("PERSIST_CORE_COUNT", PERSIST_CORE_COUNT),
        ("PERSIST_EFFECT_WORDS", PERSIST_EFFECT_WORDS),
        ("PERSIST_MODULE_WORDS", PERSIST_MODULE_WORDS),
        ("PERSIST_SIZE", PERSIST_SIZE),
        ("PERSIST_WORDS", PERSIST_WORDS),
    ] {
        writeln!(out, "#define GRKIT_{name} {value}U").unwrap();
    }
    out.push('\n');

    table(&mut out, CONTROL_FIELDS, false);
    for (name, value) in [
        ("CONTROL_SIZE", CONTROL_SIZE),
        ("CONTROL_WORDS", CONTROL_WORDS),
    ] {
        writeln!(out, "#define GRKIT_{name} {value}U").unwrap();
    }
    for (name, value) in CONTROL_CONSTS {
        writeln!(out, "#define GRKIT_{name} {value}U").unwrap();
    }
    out.push('\n');

    comment(
        &mut out,
        "The capabilities of the core (grkit_core::capabilities): the handle of \
         each CORE setting, and for each handle in order, its header word and its \
         number of values. CORE.TONE has neither: its value is the active record, \
         and the effects give its number of values (runtime/tone.h).",
    );
    writeln!(
        out,
        "#define GRKIT_CORE_SETTING_BASE {:#x}U",
        capabilities::HANDLE_BASE
    )
    .unwrap();
    writeln!(
        out,
        "#define GRKIT_CORE_SETTING_COUNT {}U",
        capabilities::CAPABILITIES.len()
    )
    .unwrap();
    for (i, capability) in capabilities::CAPABILITIES.iter().enumerate() {
        writeln!(
            out,
            "#define GRKIT_CORE_{} {:#x}U",
            capability.key,
            capabilities::HANDLE_BASE as usize + i
        )
        .unwrap();
        writeln!(
            out,
            "#define GRKIT_CORE_{}_VALUES {}U",
            capability.key, capability.values
        )
        .unwrap();
        // The bit in GRKIT_HOST_CAPABILITIES, without a suffix for assembly.
        writeln!(
            out,
            "#define GRKIT_CORE_{}_BIT {:#x}",
            capability.key,
            1u32 << i
        )
        .unwrap();
    }
    let list = |values: Vec<String>| values.join(",");
    writeln!(
        out,
        "#define GRKIT_CORE_SETTING_WORDS {}",
        list(
            capabilities::CAPABILITIES
                .iter()
                .map(|c| match c.state {
                    capabilities::State::Word(word) | capabilities::State::Live(word) =>
                        word.to_string(),
                    capabilities::State::Effect
                    | capabilities::State::Recipes
                    | capabilities::State::Page => "0".into(),
                })
                .collect()
        )
    )
    .unwrap();
    writeln!(
        out,
        "#define GRKIT_CORE_SETTING_VALUES {}",
        list(
            capabilities::CAPABILITIES
                .iter()
                .map(|c| c.values.to_string())
                .collect()
        )
    )
    .unwrap();
    comment(
        &mut out,
        "The bits of the CORE settings that the core sets (capabilities::State::Live): \
         no page shows them, and the sets of the mode dial do not keep them.",
    );
    writeln!(
        out,
        "#define GRKIT_CORE_LIVE_BITS {:#x}U",
        capabilities::CAPABILITIES
            .iter()
            .enumerate()
            .filter(|(_, c)| matches!(c.state, capabilities::State::Live(_)))
            .fold(0u32, |bits, (i, _)| bits | 1 << i)
    )
    .unwrap();
    comment(
        &mut out,
        "The state file ID of each CORE setting that has a header word, or 0 \
         (grkit_core::runtime::state_key_id).",
    );
    writeln!(
        out,
        "#define GRKIT_CORE_SETTING_IDS {}",
        list(
            capabilities::CAPABILITIES
                .iter()
                .map(|c| match c.state {
                    capabilities::State::Word(_) =>
                        format!("{}U", crate::runtime::state_key_id(&c.name())),
                    capabilities::State::Effect
                    | capabilities::State::Live(_)
                    | capabilities::State::Recipes
                    | capabilities::State::Page => "0U".into(),
                })
                .collect()
        )
    )
    .unwrap();
    comment(
        &mut out,
        "The XMP packet of a photo (grkit_core::photo_xmp, runtime/photo_xmp.h): \
         its namespace, and each setting that changes the picture: its state file \
         ID, its core handle or 0, and its property.",
    );
    writeln!(
        out,
        "#define GRKIT_PHOTO_XMP_NAMESPACE \"{}\"",
        crate::photo_xmp::NAMESPACE
    )
    .unwrap();
    writeln!(
        out,
        "#define GRKIT_PHOTO_XMP_SETTINGS {}",
        crate::photo_xmp::c_settings()
    )
    .unwrap();
    out.push('\n');

    comment(
        &mut out,
        "An Image Control record. The records follow the header.",
    );
    writeln!(out, "#define GRKIT_RECORD_SIZE {RECORD_SIZE:#x}").unwrap();
    table(&mut out, RECORD_FIELDS, true);
    define(
        &mut out,
        "The R, G, and B tone curves in the coefficients: 256 14-bit samples \
         each, GRKIT_RECORD_CURVE_SIZE bytes apart.",
        "RECORD_CURVES",
        format!("{RECORD_CURVES:#x}"),
    );
    writeln!(
        out,
        "#define GRKIT_RECORD_CURVE_SIZE {RECORD_CURVE_SIZE:#x}"
    )
    .unwrap();
    comment(
        &mut out,
        "The Solarized looks of GR IV Monochrome (grkit_core::gr4_looks): the \
         start of their effect IDs, and the Fn adjustments that they take as bits \
         of their GRKIT_RECORD_PARAMETERS index. Their native type has no others, \
         so the others stay neutral.",
    );
    writeln!(
        out,
        "#define GRKIT_SOLARIZED_PREFIX \"{}\"",
        crate::gr4_looks::SOLARIZED_ID_PREFIX
    )
    .unwrap();
    writeln!(
        out,
        "#define GRKIT_SOLARIZED_FN {:#x}U",
        crate::gr4_looks::solarized_fn_mask()
    )
    .unwrap();
    comment(
        &mut out,
        "Partial Color of a monochrome effect (grkit_core::keep_color): the count \
         of colors with Off, the count of its looks and the index of each in \
         NATIVE_TYPE_CODES, the label of each color on the parameter page, and \
         the selective color bytes of each color after Off. Then the rows of the \
         bank of the MultiAxial stage that removes chroma (Q10), which shows the \
         kept color in the live view (runtime/keep_color.h).",
    );
    writeln!(
        out,
        "#define GRKIT_KEEP_COLORS {}U",
        crate::keep_color::COLORS.len()
    )
    .unwrap();
    writeln!(
        out,
        "#define GRKIT_KEEP_COLOR_LOOKS {}U",
        crate::keep_color::LOOKS.len()
    )
    .unwrap();
    writeln!(
        out,
        "#define GRKIT_KEEP_COLOR_LOOK_TYPES {{{}}}",
        crate::keep_color::look_types()
            .iter()
            .map(|t| format!("{t}U"))
            .collect::<Vec<_>>()
            .join(",")
    )
    .unwrap();
    writeln!(
        out,
        "#define GRKIT_KEEP_COLOR_LABELS {}",
        crate::keep_color::LABELS
            .iter()
            .map(|label| format!("\"{label}\""))
            .collect::<Vec<_>>()
            .join(",")
    )
    .unwrap();
    writeln!(
        out,
        "#define GRKIT_KEEP_COLOR_SELECTIVE {{{}}}",
        crate::keep_color::selective_bytes()
            .iter()
            .flatten()
            .map(|byte| format!("{byte:#04x}"))
            .collect::<Vec<_>>()
            .join(",")
    )
    .unwrap();
    writeln!(
        out,
        "#define GRKIT_KEEP_COLOR_ADJUST {{{}}}",
        crate::keep_color::adjust_matrices()
            .iter()
            .flatten()
            .map(|v| v.to_string())
            .collect::<Vec<_>>()
            .join(",")
    )
    .unwrap();
    writeln!(
        out,
        "#define GRKIT_KEEP_COLOR_DESATURATE {{{}}}",
        crate::keep_color::DESATURATE
            .iter()
            .map(|v| v.to_string())
            .collect::<Vec<_>>()
            .join(",")
    )
    .unwrap();
    grf_table(&mut out);
    recipe_table(&mut out);
    hue_tables(&mut out);
    define(
        &mut out,
        "The plan that SCAN writes: this header, the GRF file of each installed \
         effect, then an entry of GRKIT_PLANNED_EFFECT_SIZE bytes for each listed \
         effect.",
        "PLAN_HEADER_SIZE",
        PLAN_HEADER_SIZE,
    );
    writeln!(out, "#define GRKIT_PLAN_MAGIC_VALUE {PLAN_MAGIC_VALUE:#x}").unwrap();
    writeln!(out, "#define GRKIT_PLAN_SAFE {PLAN_SAFE}U").unwrap();
    writeln!(out, "#define GRKIT_PLAN_PROFILE {PLAN_PROFILE}U").unwrap();
    table(&mut out, PLAN_FIELDS, false);
    writeln!(
        out,
        "#define GRKIT_PLANNED_EFFECT_SIZE {PLANNED_EFFECT_SIZE}"
    )
    .unwrap();
    table(&mut out, PLANNED_FIELDS, false);
    define(
        &mut out,
        "The longest menu string, with its NUL: an Image Control summary is a \
         prefix and a 16-character effect name.",
        "SUMMARY_UNITS",
        menu_text::SUMMARY_UNITS,
    );
    // The icon slot differs between camera families, so the family header in
    // runtime/targets defines GRKIT_ICON_STRIDE.
    out.push('\n');

    define(
        &mut out,
        "Picture scratch after the records: the date stamp core and halo masks, \
         then the shot ring.",
        "PICTURE_MASKS",
        PICTURE_MASKS,
    );
    define(
        &mut out,
        "Shot ring: the record of each recent non-live-view parameter build, keyed \
         by its shot settings pointer, which the maker-note setter (+0x18) and the \
         JPEG encode configuration (+0x34) also hold. A later shot can start \
         processing before an earlier one is written, so a single \"last build\" \
         word is not enough. Word 0 counts the writes, and word 1 \
         (GRKIT_SHOT_LAST_TURNS) holds the turns of the last shot with a known posture. \
         Entry n is at GRKIT_SHOT_ENTRY + GRKIT_SHOT_STRIDE n and holds the key at \
         GRKIT_SHOT_KEY, the record at GRKIT_SHOT_RECORD, the posture of the \
         electronic level at GRKIT_SHOT_POSTURE, the effective capture crop \
         at GRKIT_SHOT_FRAME_CROP, the border at GRKIT_SHOT_BORDER, and the \
         angles of the level at GRKIT_SHOT_ROLL and GRKIT_SHOT_PITCH, or \
         GRKIT_SHOT_NO_ANGLE \
         (runtime/processing.h).",
        "SHOT_RING",
        PICTURE_MASKS,
    );
    for (name, value) in [
        ("ENTRIES", SHOT_ENTRIES),
        ("ENTRY", SHOT_ENTRY),
        ("STRIDE", SHOT_STRIDE),
        ("KEY", SHOT_KEY),
        ("RECORD", SHOT_RECORD),
        ("POSTURE", SHOT_POSTURE),
        ("FRAME_CROP", SHOT_FRAME_CROP),
        ("BORDER", SHOT_BORDER),
        ("ROLL", SHOT_ROLL),
        ("PITCH", SHOT_PITCH),
        ("NO_ANGLE", SHOT_NO_ANGLE as usize),
        ("LAST_TURNS", SHOT_LAST_TURNS),
    ] {
        writeln!(out, "#define GRKIT_SHOT_{name} {value}").unwrap();
    }
    for (name, value) in [
        ("TABLE", CANVAS_TABLE),
        ("ENTRIES", CANVAS_ENTRIES),
        ("ENTRY_SIZE", CANVAS_ENTRY_SIZE),
    ] {
        writeln!(out, "#define GRKIT_CANVAS_{name} {value}").unwrap();
    }
    writeln!(out, "#define GRKIT_PICTURE_SCRATCH {PICTURE_SCRATCH}").unwrap();
    out.push('\n');

    out.push_str(
        "/* The layout of GrkitShot (runtime/sdk/grkit.h) that picture_shot fills:\n   \
         its size in bytes, the byte offset of each field, and the bits of\n   \
         `known`. tests/runtime/layout_contract.c checks them against the SDK. */\n",
    );
    for (name, value) in SHOT_INFO {
        writeln!(out, "#define GRKIT_SHOT_INFO_{name} {value}").unwrap();
    }
    out.push('\n');

    define(
        &mut out,
        "Menu text after the picture scratch, in each menu language: 0 English, 1 \
         Simplified Chinese, 2 Traditional Chinese, 3 Japanese, 4 Korean, 5 Spanish. The installer copies the label \
         table of the build to offset 0: for each language, GRKIT_TEXT_STRINGS u16 \
         byte offsets from the text start, then NUL-terminated UTF-16 strings. At \
         GRKIT_TEXT_SUMMARY, the installer writes the Image Control summary of each \
         record in each language, GRKIT_SUMMARY_UNITS units each, language-major.",
        "TEXT_SIZE",
        menu_text::TEXT_SIZE,
    );
    define(
        &mut out,
        "Live-view labels after the menu text. The installer copies the label \
         table of the build (grkit_core::artwork::overlay_labels): the labels, \
         then the glyphs from GRKIT_GLYPH_FIRST. For entry n, a u16 width, a u16 \
         height, and the u32 offset of its pixels from the table start at 8 n. \
         Each pixel is one byte of text coverage, row by row.",
        "LABELS_SIZE",
        LABELS_SIZE,
    );
    define(
        &mut out,
        "The profile table after the labels (runtime/profile.h). For each of the \
         first GRKIT_PROFILE_MODULES listed modules, at GRKIT_PROFILE_MODULE_SIZE \
         n: its code start, its code end, and \
         GRKIT_PROFILE_NAME_BYTES ASCII bytes of its name. At GRKIT_PROFILE_SLOTS, \
         GRKIT_PROFILE_SLOT_COUNT slots of GRKIT_PROFILE_SLOT_SIZE bytes: calls, \
         cycles, and the cycles of the largest call. The core points come first, \
         then GRKIT_PROFILE_KINDS slots for each of those modules.",
        "PROFILE",
        PROFILE,
    );
    for (name, value) in [
        ("SIZE", PROFILE_SIZE),
        ("LOG", PROFILE_LOG - PROFILE),
        ("LOG_HEADER", PROFILE_LOG_HEADER),
        ("LOG_LINES", PROFILE_LOG_LINES),
        ("LOG_TEXT", PROFILE_LOG_TEXT),
        ("LOG_LINE_SIZE", PROFILE_LOG_LINE_SIZE),
        ("MODULES", PROFILE_MODULES),
        ("MODULE_SIZE", PROFILE_MODULE_SIZE),
        ("NAME_BYTES", PROFILE_NAME_BYTES),
        ("SLOTS", PROFILE_SLOTS),
        ("SLOT_SIZE", PROFILE_SLOT_SIZE),
        ("SLOT_COUNT", PROFILE_SLOT_COUNT),
        ("MODULE_BASE", PROFILE_POINTS.len()),
        ("KINDS", PROFILE_KINDS.len()),
    ] {
        writeln!(out, "#define GRKIT_PROFILE_{name} {value}").unwrap();
    }
    for (slot, (_, name)) in PROFILE_POINTS.iter().enumerate() {
        writeln!(out, "#define GRKIT_PROFILE_{name} {slot}").unwrap();
    }
    for (kind, (_, name)) in PROFILE_KINDS.iter().enumerate() {
        writeln!(out, "#define GRKIT_PROFILE_{name} {kind}").unwrap();
    }
    define(
        &mut out,
        "The tail array: the picture scratch, the profile table, and the curves.",
        "TAIL_SIZE",
        TAIL_SIZE,
    );
    define(
        &mut out,
        "The text area array: the menu text, then the live-view labels.",
        "TEXT_AREA_SIZE",
        TEXT_AREA_SIZE,
    );
    define(
        &mut out,
        "The own red and blue curves of the native looks with Toning: for each of \
         GRKIT_TONE_SLOTS slots, 256 u16 red samples, then the blue ones.",
        "TONE_CURVES",
        TONE_CURVES,
    );
    writeln!(out, "#define GRKIT_TONE_SLOTS {TONE_SLOTS}").unwrap();
    writeln!(out, "#define GRKIT_TONE_SLOT_SIZE {TONE_SLOT_SIZE}").unwrap();
    define(
        &mut out,
        "The red, green, and blue curves of a RAW development with its own Toning \
         (GRKIT_HOST_DEVELOP_TONED), 256 u16 samples each.",
        "DEVELOP_CURVES",
        DEVELOP_CURVES,
    );
    writeln!(
        out,
        "#define GRKIT_DEVELOP_CURVES_SIZE {DEVELOP_CURVES_SIZE}"
    )
    .unwrap();
    define(
        &mut out,
        "The softened curves of Fn Highlight below 0 (GRKIT_HOST_SOFT_BUILDS): \
         for the live view, then for the other builds, GRKIT_SOFT_TAG bytes (the \
         curves that the entry softened, the level, and GRKIT_HOST_CURVE_CHANGES), \
         then the red, green, and blue curves, 256 u16 samples each.",
        "SOFT_CURVES",
        SOFT_CURVES,
    );
    writeln!(out, "#define GRKIT_SOFT_TAG {SOFT_TAG}").unwrap();
    writeln!(out, "#define GRKIT_SOFT_ENTRY_SIZE {SOFT_ENTRY_SIZE}").unwrap();
    writeln!(out, "#define GRKIT_SOFT_ENTRIES {SOFT_ENTRIES}").unwrap();
    writeln!(
        out,
        "#define GRKIT_TEXT_SUMMARY {}",
        menu_text::TEXT_SUMMARY
    )
    .unwrap();
    define(
        &mut out,
        "The parameter page title of a GRKit session, after the summaries: the \
         page, its vtable, the descriptor of the effect name, and the descriptor \
         of the Partial Color row of a monochrome effect.",
        "TEXT_PARAMETER_TITLE",
        menu_text::TEXT_PARAMETER_TITLE,
    );
    define(
        &mut out,
        "The native settings page of a GRKit session, before the parameter page \
         title: the borrowed submenu entry, the text descriptors, and the views \
         that show settings (runtime/menu.c).",
        "TEXT_SETTINGS",
        menu_text::TEXT_SETTINGS,
    );
    define(
        &mut out,
        "The value of a group page in MENU and on the ADJ root, before the \
         native settings page: the titles of the children that are on, joined \
         by a slash, GRKIT_TEXT_GROUP_UNITS units with the NUL.",
        "TEXT_GROUP_VALUE",
        menu_text::TEXT_GROUP_VALUE,
    );
    writeln!(
        out,
        "#define GRKIT_TEXT_GROUP_UNITS {}",
        menu_text::GROUP_UNITS
    )
    .unwrap();
    writeln!(
        out,
        "#define GRKIT_TEXT_LANGUAGES {}",
        crate::language::Language::ALL.len()
    )
    .unwrap();
    writeln!(out, "#define GRKIT_TEXT_RECORDS {}", MAX_COUNT).unwrap();
    out.push_str("#define GRKIT_TEXT(h) ((h)[GRKIT_HOST_TEXT_AREA/4])\n");
    out.push_str("#define GRKIT_LABELS(h) (GRKIT_TEXT(h)+GRKIT_TEXT_SIZE)\n");
    writeln!(
        out,
        "#define GRKIT_LABEL_COUNT {}",
        crate::artwork::OVERLAY_LABELS.len()
    )
    .unwrap();
    writeln!(
        out,
        "#define GRKIT_LABEL_CROP_CAMERA {}",
        crate::artwork::camera_crop_badges()
    )
    .unwrap();
    // The labels that a module can name; the crop badges follow them.
    writeln!(
        out,
        "#define GRKIT_MODULE_LABEL_COUNT {}",
        crate::artwork::MODULE_LABELS
    )
    .unwrap();
    // The glyphs of printable ASCII follow the labels, from the space.
    writeln!(
        out,
        "#define GRKIT_GLYPH_FIRST {}",
        crate::artwork::OVERLAY_LABELS.len()
    )
    .unwrap();
    writeln!(
        out,
        "#define GRKIT_GLYPH_COUNT {}",
        crate::artwork::OVERLAY_GLYPH_COUNT
    )
    .unwrap();
    writeln!(
        out,
        "#define GRKIT_GLYPH_HEIGHT {}",
        crate::artwork::OVERLAY_GLYPH_HEIGHT
    )
    .unwrap();
    // The small glyphs of the same characters follow, then the caption
    // glyphs of a recipe tile (runtime/recipe_card.h).
    writeln!(
        out,
        "#define GRKIT_SMALL_GLYPH_FIRST {}",
        crate::artwork::OVERLAY_LABELS.len() + crate::artwork::OVERLAY_GLYPH_COUNT
    )
    .unwrap();
    writeln!(
        out,
        "#define GRKIT_SMALL_GLYPH_HEIGHT {}",
        crate::artwork::OVERLAY_SMALL_HEIGHT
    )
    .unwrap();
    writeln!(
        out,
        "#define GRKIT_CAPTION_FIRST {}",
        crate::artwork::OVERLAY_LABELS.len() + 2 * crate::artwork::OVERLAY_GLYPH_COUNT
    )
    .unwrap();
    writeln!(
        out,
        "#define GRKIT_CAPTION_CHARACTERS \"{}\"",
        std::str::from_utf8(crate::artwork::CAPTION_CHARACTERS).unwrap()
    )
    .unwrap();
    writeln!(
        out,
        "#define GRKIT_BATTERY_DIGIT_FIRST {}",
        crate::artwork::OVERLAY_LABELS.len()
            + 2 * crate::artwork::OVERLAY_GLYPH_COUNT
            + crate::artwork::CAPTION_CHARACTERS.len()
    )
    .unwrap();
    writeln!(
        out,
        "#define GRKIT_BATTERY_DIGIT_HEIGHT {}",
        crate::artwork::BATTERY_DIGIT_HEIGHT
    )
    .unwrap();
    writeln!(
        out,
        "#define GRKIT_CAPTION_TOP {}",
        crate::artwork::CAPTION_BASELINE - crate::artwork::CAPTION_GLYPH_BASELINE
    )
    .unwrap();
    writeln!(
        out,
        "#define GRKIT_CAPTION_INK {}",
        crate::artwork::CAPTION_INK
    )
    .unwrap();
    writeln!(out, "#define GRKIT_TILE_FILL {}", crate::artwork::TILE_FILL).unwrap();
    comment(
        &mut out,
        "String IDs of the label table, in grkit_core::menu_text order. A run of \
         IDs follows the rows or values that it names.",
    );
    for (run, id) in menu_text::ids() {
        comment(&mut out, run.doc);
        writeln!(out, "#define TEXT_{} {id}", run.name).unwrap();
    }
    writeln!(out, "#define GRKIT_TEXT_STRINGS {}", menu_text::STRINGS).unwrap();
    out.push_str("\n#endif\n");
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn check(fields: &[Field], size: usize, cover: bool) {
        let mut next = 0;
        for field in fields {
            assert!(field.size > 0, "{} is empty", field.name);
            if cover {
                assert_eq!(
                    field.offset, next,
                    "{} leaves a gap or overlaps",
                    field.name
                );
            } else {
                assert!(
                    field.offset >= next,
                    "{} overlaps the field before it",
                    field.name
                );
            }
            next = field.offset + field.size;
        }
        assert!(next <= size, "The fields end at {next}, after {size}");
        if cover {
            assert_eq!(next, size, "The fields leave the end of the header unnamed");
        }
    }

    #[test]
    fn every_header_byte_belongs_to_exactly_one_field() {
        assert!(HEADER_FIELDS
            .iter()
            .all(|field| field.offset % 4 == 0 && field.size % 4 == 0));
        check(HEADER_FIELDS, HOST_HEADER_SIZE, true);
        check(PERSIST_FIELDS, PERSIST_SIZE, true);
        check(CONTROL_FIELDS, CONTROL_SIZE, true);
        assert_eq!(PERSIST_CORE_COUNT, capabilities::state_keys().len());
    }

    #[test]
    fn a_dial_set_keeps_the_words_of_grkit_1_7() {
        // The file of the user modes of GRKit 1.7 holds these words, so a
        // newer core must read them at the same places.
        assert_eq!(
            DIAL_SET_KEYS[..DIAL_SET_FIRST],
            [
                "TONE",
                "ASPECT",
                "GRAIN",
                "GRAIN_SIZE",
                "ASPECT_MODE",
                "ADJ",
                "ADJ_MODULE",
                "CROP",
                "CROP_MODE",
                "BORDER",
                "BORDER_COLOR",
                "RECIPE"
            ]
        );
        assert_eq!(
            (DIAL_SET_FN, DIAL_SET_TONING, DIAL_SET_PAIR, DIAL_SET_MORE),
            (13, 14, 15, 201)
        );
        // Each capability has its own word outside the Fn adjustments, the
        // Toning, and the pairs.
        let mut words: Vec<_> = (0..capabilities::CAPABILITIES.len())
            .map(dial_set_core_word)
            .collect();
        assert_eq!(words[0], DIAL_SET_CORE, "the effect");
        words.sort_unstable();
        words.dedup();
        assert_eq!(words.len(), capabilities::CAPABILITIES.len());
        assert!(words
            .iter()
            .all(|&w| (DIAL_SET_CORE..DIAL_SET_FN).contains(&w)
                || (DIAL_SET_MORE..DIAL_SET_WORDS).contains(&w)));
    }

    #[test]
    fn the_recipe_fields_fit_the_file() {
        check(RCP_FIELDS, recipes::HEADER_SIZE, false);
        check(RCP_RECORD_FIELDS, recipes::RECORD_SIZE, false);
    }

    #[test]
    fn record_fields_do_not_overlap() {
        check(RECORD_FIELDS, RECORD_SIZE, false);
    }

    #[test]
    fn the_grf_fields_follow_each_other_in_the_file() {
        check(GRF_FIELDS, effects::SIZE, false);
        assert!(GRF_FIELDS
            .windows(2)
            .all(|pair| pair[0].offset + pair[0].size == pair[1].offset));
        assert_eq!(GRF_FIELDS[0].offset, 0);
    }

    #[test]
    fn the_plan_fields_cover_the_plan_header_and_entry() {
        check(PLAN_FIELDS, PLAN_HEADER_SIZE, true);
        check(PLANNED_FIELDS, PLANNED_EFFECT_SIZE, true);
        // The loader reads the words up to PLAN_MODULE_TILES in this order.
        assert_eq!(
            [
                PLAN_MAGIC,
                PLAN_COUNT,
                PLAN_HEADER_WORDS,
                PLAN_ICON_CHUNKS,
                PLAN_SIZE,
                PLAN_MODULE_WORDS,
                PLAN_MODULE_TILES
            ],
            [0, 4, 8, 12, 16, 20, 24]
        );
    }
}
