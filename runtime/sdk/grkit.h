#ifndef GRKIT_SDK_H
#define GRKIT_SDK_H
/* The interface between a GRKit module and the core. A module includes only
   this file. It runs on the RTOS of the camera, in Thumb code, and calls the
   core only through the functions that this file declares. The installer
   links each call at boot (crates/grkit-core/src/grm.rs).

   A module describes itself with one constant descriptor, `grkit_module`
   (GRKIT_MODULE). It has no init function: the installer reads the
   descriptor and registers the module, but it cannot run module code.

   Module code runs on the stacks of firmware tasks: a call of a module
   function by the core, with each function that it calls, may use at most
   1536 bytes of stack, which `grkit module build` checks. Keep a filter below
   800 bytes, because the stack of its task also holds the picture code of the
   firmware. */

typedef unsigned int u32;
typedef unsigned short u16;
typedef unsigned char u8;
typedef signed int s32;
typedef signed short s16;

/* The ABI of this file. The installer loads a module whose major version
   equals that of the core and whose minor version is not larger. A minor
   version adds functions, registration types, or trailing descriptor fields. */
#define GRKIT_ABI_MAJOR 2U
#define GRKIT_ABI_MINOR 17U
#define GRKIT_ABI (GRKIT_ABI_MAJOR << 16 | GRKIT_ABI_MINOR)

/* ---- overlay.layer -------------------------------------------------------- */

/* A 32-bit drawing surface of 720 x 480 pixels over the still live view. A
   pixel holds red in its low byte, then green, blue, and alpha in its high
   byte (bytes R, G, B, A in memory), as the native graphics layer reads it.
   `area` identifies the displayed ratio: 0 for 3:2, otherwise a CORE.ASPECT
   ratio value. `box` is {left, top, right, bottom}. Each layer receives the
   framing area: the crop, or the composition frame in guides-only mode.
   Without one, a layer bound to CORE.ASPECT receives area 0 and other layers
   receive the native photo area. A crop (CORE.CROP) frames the center of
   that area: a layer bound to CORE.CROP receives the frame of the crop with
   the crop value as `area`, or area 0 without a frame, and other layers,
   except those bound to CORE.ASPECT, receive the frame as `box`. ADJ
   previews supply the highlighted ratio or crop. */
#ifndef GRKIT_CORE_SURFACE
typedef struct {
    u32 data;
    u32 stride;
    u32 area;
    const u16 *box;
} Surface;
#endif

/* The pixels at an address of the surface. A host test maps the addresses
   to its own buffer. */
#ifndef GRKIT_PIXELS
#define GRKIT_PIXELS(address) ((volatile u32 *)(address))
#endif
/* The pixel at (x, y). */
#define SURFACE_PIXEL(s,x,y) (GRKIT_PIXELS((s)->data+((y)*(s)->stride+(x))*4)[0])

#define GRKIT_CONDITION_EQUALS 1U
#define GRKIT_CONDITION_NOT_EQUALS 2U
typedef struct {
    u32 setting;
    u32 comparison;
    u32 value;
} GrkitCondition;

/* A drawing layer. The core calls `paint` for each draw of the live view
   with the value of `setting` (see GRKIT_USE), and does not call
   it while the value is 0, so a layer that is off costs nothing. With
   GRKIT_NO_SETTING, the value is always 1. While the page of the setting is
   open in ADJ, the core paints the highlighted value on the ADJ canvas.
   Layers paint in ascending `order`. The official layers give their orders
   in their module.toml: the Framing mask at 10, the Crop mask at 15, and
   Guides at 20. */
#define GRKIT_LAYER_FOLLOW_DISP 1U /* off while DISP hides the native information */
#define GRKIT_LAYER_FULL_DISP 2U   /* on only while DISP shows the full information */
#define GRKIT_LAYER_LIVE_ONLY 4U   /* not on the ADJ canvas */
#define GRKIT_LAYER_MOVIE 8U       /* also on the live view of movies (ABI 2.12) */
typedef struct {
    u32 size;
    u32 flags;
    void (*paint)(const Surface *s, u32 value);
    u32 setting;
    u32 order;
    /* Since ABI 2.3. All conditions must match before this layer is active.
       Zero conditions and a null pointer keep the ABI 2.0 behavior. */
    u32 condition_count;
    const GrkitCondition *conditions;
} GrkitLayer;

/* Live-view labels of the core (overlay_label): the GRKit cue, the name of
   each capture area (Surface.area), such as "XPan", and the sign that Date
   Imprint is on. A label keeps its number in each release. Capture areas 1
   to 7 have the labels of the same number. A later area, such as 3:4 (8),
   names its label through the core as LABEL_RATIO_AREA | area (since ABI
   2.7; a core before it has no such area). */
#define LABEL_GRKIT 0U
#define LABEL_RATIO_AREA 0x100U
#define LABEL_RATIO(area) ((area) < 8U ? (area) : LABEL_RATIO_AREA | (area))
#define LABEL_DATE 8U
/* The Date Imprint formats, YMD to DMY HM, follow DATE (since ABI 2.3). */
#define LABEL_DATE_FORMAT(style) (LABEL_DATE+(style))
/* The top of a label in the second row of the native live-view text, and
   the left edge of a label that lines up with the native icons. A capture
   area label is at most 80 pixels wide, so a second label of the row starts
   at LABEL_NEXT_LEFT and never covers it. */
#define LABEL_TOP 45U
#define LABEL_LEFT 7U
#define LABEL_NEXT_LEFT (LABEL_LEFT + 88U)
/* Draw a label of the core with its top left at (left, top), in the style of
   the native live-view text. A label that does not fit draws nothing. */
#ifndef GRKIT_CORE_SURFACE
void overlay_label(const Surface *s, u32 label, u32 left, u32 top);
#endif

/* ---- settings -------------------------------------------------------------

   The core stores the value of each setting, and the resident loader saves
   the values of settings with GRKIT_SETTING_SAVED in the state file. A value
   is 0 to values - 1, initially default_value (0 for older modules). INSTALL restores
   the saved values before the core starts, and the user can change a value
   at any time, so read a setting each time that you use it, and do not keep
   a copy. A handle names one
   setting: GRKIT_SETTING(n) is setting n of this module, and GRKIT_USED(n)
   is used setting n (GrkitModule.uses).

   The core has public settings of its own, its capabilities. A module uses
   one by its name, and the core applies its value:

     CORE.TONE    the effect of still pictures and the live view: 0 Off,
                  then each installed effect in the order of Image Control.
                  The core installs the effects only for a module that uses
                  it. A page of CORE.TONE gets its rows from the core. In
                  movie mode the page sets the effect of movies, which this
                  value does not show.
     CORE.GRAIN   5 values: the grain of recorded pictures, 0 Off, 1 weak,
                  2 medium, 3 strong, 4 extra strong.
     CORE.GRAIN_SIZE  4 values: the grain size, 0 Auto (by the ISO of the
                  shot), 1 small, 2 medium, 3 large.
     CORE.ASPECT  9 values: the composition ratio, 0 Off, 1
                  XPan 65:24, 2 16:9, 3 4:3, 4 2.35:1, 5 1:1, 6 5:4, 7 7:6,
                  8 3:4. Value 8 since ABI 2.7. Each camera offers some of
                  them, and a choice page shows only those. Selecting a
                  nonzero ratio sets native 3:2 in both modes. Crop mode crops
                  it; guides-only displays the frame without that crop. Off
                  preserves the current native aspect.
     CORE.ASPECT_MODE  2 values: 0 Crop (default), 1 Guides Only. A module
                  without this capability retains crop behavior. Changing
                  only this mode preserves the native aspect.
     CORE.CROP    5 values: a focal-length crop, 0 Off, then 35, 40, 50, and
                  70 mm of a 28 mm lens (the same factors of the 40 mm lens
                  of GR IIIx). The live view shows the crop, or its frame
                  (Surface).
     CORE.CROP_MODE  3 values: 0 crops photos, in every aspect and Framing
                  ratio (default), 1 shows the frame only. Since ABI 2.6.
                  2 crops photos and shows the frame in the uncropped live
                  view. Since ABI 2.8.
     CORE.BORDER  4 values: a border around each recorded picture, 0 Off,
                  1 Thin, 2 Wide, 3 Instant. The picture keeps its pixels and
                  the JPEG grows; plane filters see the picture without the
                  border. Since ABI 2.6.
     CORE.BORDER_COLOR  2 values: 0 white, 1 black. Since ABI 2.6.
     CORE.BORDER_FIT  3 values: the narrowest shape of the upright picture
                  with its border, 0 Off, 1 3:4, 2 4:5. The side
                  margins of a narrower picture grow. Since ABI 2.14.
     CORE.FLASH_COMP  10 values: the flash compensation of a shot with a
                  flash whose output the camera sets, in steps of 1/3 EV:
                  0 is 0 EV, 1 to 3 are +1/3 to +1 EV, 4 to 9 are -1/3 to
                  -2 EV. On GR III and GR IIIx, the GF-2 Flash Mode keeps
                  the flash at full output and gives the subject the
                  compensation with the aperture and the sensitivity.
                  Since ABI 2.12.
     CORE.FLASH_MODE  2 values: how the flash exposure of a shot is set,
                  0 by the camera, 1 by the subject distance: the flash at
                  full output, and the core sets the exposure. On GR III
                  and GR IIIx, 1 gives the GF-2 Flash Mode of the camera the
                  background of CORE.FLASH_AMBIENT and the Snap focus
                  distance when it has no subject distance. Since ABI 2.12.
     CORE.FLASH_AMBIENT  4 values: the background of CORE.FLASH_MODE 1,
                  0 to 2 are 1 to 3 EV darker than a correct exposure,
                  3 the flash first. Since ABI 2.12.
     CORE.FLASH_SLOWEST  8 values: the slowest shutter speed with the flash,
                  0 that of the camera, 1 to 3 1/60, 1/125, 1/250 s, and 4
                  to 7 1/4, 1/8, 1/15, 1/30 s, which have an effect only in
                  the slow-sync flash modes. Since ABI 2.12, 4 values before
                  ABI 2.15.
     CORE.FLASH_POWER  2 values: 1 keeps the flash on the hot shoe on when
                  the camera turns off. GR IV only. Since ABI 2.12.
     CORE.FLASH_SYNC  2 values: when the flash on the hot shoe fires, 0 at
                  the start of the exposure, 1 at its end. GR IV only.
                  Since ABI 2.12.
     CORE.FLASH_GN  14 values: the guide number that the GF-2 Flash Mode
                  plans for, 0 that of the GF-2 (about 3), 1 to 9 GN 4, 6,
                  8, 10, 12, 14, 16, 20, 24 at ISO 100 in metres, and 10 to
                  13 GN 5, 7, 15, 18. On GR IV, 1 to 13 make
                  CORE.FLASH_MODE 1 plan for a flash that the camera does
                  not set. Since ABI 2.12, 10 values before ABI 2.13.
     CORE.FLASH_OUTPUT  7 values: the output of the flash of
                  CORE.FLASH_GN, 0 full, 1 to 6 are 1/2 to 1/64. The plan
                  takes the guide number at that output. Since ABI 2.13.
     CORE.FLASH_RANGE  3 values, set by the core from each plan of
                  CORE.FLASH_MODE 1: 0 none, as without a GF-2, 1 within the
                  range of the flash, 2 out of it (the plan misses the
                  subject by more than 1/2 EV). No page shows it; an
                  indicator can read it. Since ABI 2.12.
     CORE.RECIPE  no value: the camera recipes, which hold and set the
                  other capabilities that loaded modules use. A page of
                  CORE.RECIPE gets its rows from the core. Since ABI 2.6.
     CORE.WIRELESS  no value: photos to a device with LocalSend, over a
                  network of the person. GR III only. A page of
                  CORE.WIRELESS gets its rows from the core and shows
                  only in MENU. Since ABI 2.16. */

#define GRKIT_SETTING_PUBLIC 1U /* other modules can use it */
#define GRKIT_SETTING_SAVED 2U  /* the value survives a restart */
/* Since ABI 2.4: the rows of the setting show only on a camera with a color
   sensor. On GR IV Monochrome the installer leaves them out of each page, and
   the setting keeps its value. It cannot be the first row of a page. */
#define GRKIT_SETTING_COLOR_ONLY 4U
/* The handle of an optional used setting that no module has. */
#define GRKIT_NO_SETTING 0xffffffffU
/* The setting of a page or a layer: n for setting n of
   this module, or GRKIT_USE(n) for used setting n. The installer does not
   register a page or a layer of an optional used setting that no module
   has. */
#define GRKIT_USE(n) (0x80000000U | (n))

typedef struct {
    u32 size;
    /* 1 to 15 characters A-Z, 0-9, or _. The full name is <module ID>.<key>. */
    const char *key;
    /* 1 to 65536. */
    u32 values;
    u32 flags;
    /* Used when no valid saved value exists. Less than values. Since ABI 2.1. */
    u32 default_value;
} GrkitSetting;

/* What the installer gives this module (the import grkit_self). */
typedef struct {
    u32 settings;      /* the handle of setting 0 of this module */
    u32 setting_count;
    u32 tiles;         /* reserved */
    u32 uses[];        /* the handle of each used setting */
} GrkitContext;
extern const GrkitContext grkit_self;

/* The value of a setting, or 0 for GRKIT_NO_SETTING. */
u32 setting_get(u32 handle);
/* Set a setting. A value out of range does nothing. */
void setting_set(u32 handle, u32 value);

/* The asm keeps the compiler from folding the field offset into the address
   of the import, which the installer fills as one whole word. */
static inline const GrkitContext *grkit_context(void)
{
    const GrkitContext *c = &grkit_self;
    __asm__("" : "+r"(c));
    return c;
}
#define GRKIT_SETTING(n) (grkit_context()->settings + (n))
#define GRKIT_USED(n) (grkit_context()->uses[n])

/* ---- viewfinder.indicator ------------------------------------------------- */

/* Icons are shared by viewfinder indicators and ADJ group children. TILE
   resolves to first_tile + the setting value, or first_tile with NO_SETTING.
   TONE resolves the committed CORE.TONE effect icon; first_tile is zero.
   Setting references use the same local/GRKIT_USE form as layers. */
#define GRKIT_ICON_TILE 1U
#define GRKIT_ICON_TONE 2U
/* Since ABI 2.3, for a status_row indicator only: core live-view label
   first_tile + n for setting value n, or first_tile without a setting. The
   labels are the Framing ratios (1 to 7, by CORE.ASPECT), DATE (8), and the
   Date Imprint formats (9 to 13, by Date Imprint STYLE 1 to 5). */
#define GRKIT_ICON_LABEL 3U
typedef struct {
    u32 size;
    u32 kind;
    u32 setting;
    u32 first_tile;
} GrkitIcon;

#define GRKIT_INDICATOR_NATIVE_SLOT 1U
#define GRKIT_INDICATOR_STATUS_ROW 2U
#define GRKIT_SLOT_IMAGE_CONTROL 1U
#define GRKIT_INDICATOR_CONDITIONS_MAX 4U
/* Since ABI 2.2. All conditions must match. A module's soft Off and the
   GRKit switch also hide its indicators. STATUS_ROW has slot 0, shows only
   on the full-information still viewfinder, and never previews ADJ values.
   NATIVE_SLOT replaces the still Image Control icon while active; otherwise
   the core retains the current native icon. Neither affects photo playback.
   At most 12 STATUS_ROW indicators fit (8 before ABI 2.17); IMAGE_CONTROL has one registrant.
   The core owns placement, redraw, and removal of the previous drawing. */
typedef struct {
    u32 size;
    u32 placement;
    u32 slot;
    u32 condition_count;
    const GrkitCondition *conditions;
    const GrkitIcon *icon;
} GrkitIndicator;

/* ---- menu.page ------------------------------------------------------------ */

/* The menu languages, in this order: English, Simplified Chinese,
   Traditional Chinese, Japanese, Korean, Spanish (since ABI 2.8). Each text
   list of a module has `languages` entries for each text (GrkitModule): a
   module of an earlier ABI has 5, and the core shows its English text in a
   later language. */
#define GRKIT_LANGUAGES 6U
/* A 40 x 40 tile in RGBA order. */
#define GRKIT_TILE_BYTES 6400U

/* A row of a native settings page (GrkitPage.settings): a setting of this
   module (an index) or a used setting (GRKIT_USE), its label, and the text
   of each of its values. A setting has at most GRKIT_SETTING_ROW_VALUES
   values (since ABI 2.7; at most 8 before); a row with more than 8 lists
   them on a long value page. The first row is the page setting, with a
   value for each row of the page. The installer leaves out the row of an
   optional used setting that no module has. */
#define GRKIT_SETTING_ROW_VALUES 64U
typedef struct {
    u32 size;
    u32 setting;
    const u16 *const *label;  /* GRKIT_LANGUAGES */
    const u16 *const *values; /* values x GRKIT_LANGUAGES */
} GrkitSettingRow;

/* A choice page: one row for each value of `setting` (see GRKIT_USE),
   `rows` rows. OK on a row sets the value. The root row shows the summary and
   the tile of the value; row n shows tile n. Row 0 shows the core Off icon
   with GRKIT_CHOICE_OFF_ROW, else the page `icon` if there is one.
   Each text is one UTF-16 string for each language.
   The installer rejects the module if `rows` is not the number of values.

   A page can also have 1 to GRKIT_SETTING_ROWS rows of a native settings
   page, the first the page setting, also when the page setting is a used
   setting. Fn on the root row or on the page opens
   it when it has 2 rows or more. Each module also has a row in the GRKit
   tab of the native MENU, which opens the native
   settings page with an Enable row before its rows, or Enable and the row
   of the page setting for a page without settings rows;
   so MENU shows Enable and at most GRKIT_SETTING_ROWS rows of a page. The row of a page of CORE.TONE
   opens Enable and the Fn adjustments of the committed effect.

   A page of CORE.TONE has GRKIT_CHOICE_CORE_ROWS and only its title: the
   core gives its rows, the effects, with their names, icons, live-view
   preview, and Fn adjustments. The page shows only with effects. */
#define GRKIT_PAGE_CHOICE 1U
/* ADJ opens the native settings directly. The title and tile 0 identify
   the entry. No summaries or labels are needed. The first settings row
   supplies setting and rows. MENU_ONLY hides a child from the ADJ root.
   Since ABI 2.1. */
#define GRKIT_PAGE_SETTINGS 2U
/* An ADJ icon list: OK on a child opens the list of the values of its first
   setting, and Fn opens its native settings. Tile 0 is the root; child n
   uses tile n + 1 when it has no icon. Children are registered MENU_ONLY
   pages whose first setting has 2 to 64 values: 0 is Off, and the others
   turn the child on. */
#define GRKIT_PAGE_GROUP 3U
#define GRKIT_PAGE_MENU_ONLY 8U
#define GRKIT_PAGE_CHILDREN 4U
#define GRKIT_CHOICE_OFF_ROW 1U
#define GRKIT_CHOICE_CORE_ROWS 2U
/* The settings page of the module in the GRKit tab of MENU has an
   Options row: a list that turns each value of the page but Off on or off in
   ADJ, or each effect for a page of CORE.TONE. A value that is off does not
   show in ADJ, and Off of the value of the setting sets the setting to 0. A
   page of a setting with options has GRKIT_CHOICE_OFF_ROW and at most 16
   values. */
#define GRKIT_CHOICE_OPTIONS 4U
/* The most rows of a native settings page: 9 since ABI 2.14, 8 since ABI
   2.12, 5 before. An earlier runtime does not install a page with more. The
   children of a group have at most 20 rows in all. */
#define GRKIT_SETTING_ROWS 9U
/* The abbreviation of a value (GrkitPage.row_abbreviations): up to four
   characters, 0 after the last, as GRKIT_ABBREVIATION('S', 'L', 'D', 0). */
#define GRKIT_ABBREVIATION(a, b, c, d) \
    ((u32)(a) | (u32)(b) << 8 | (u32)(c) << 16 | (u32)(d) << 24)

typedef struct GrkitPage {
    u32 size;
    u32 kind;
    u32 setting;
    u32 flags;
    const u16 *const *title;     /* GRKIT_LANGUAGES */
    const u16 *const *summaries; /* values x GRKIT_LANGUAGES */
    const u16 *const *labels;    /* values x GRKIT_LANGUAGES */
    u32 rows;
    u32 setting_rows;            /* 0 to GRKIT_SETTING_ROWS */
    const GrkitSettingRow *settings;
    /* Since ABI 2.1; read only for GROUP. Older 40-byte pages remain valid. */
    const struct GrkitPage *const *children;
    /* Since ABI 2.2; optional. For a GROUP child, its icon in the group
       and in its value list, also while its first setting is Off. For a
       CHOICE page without GRKIT_CHOICE_OFF_ROW, the icon of row 0. */
    const GrkitIcon *icon;
    /* Since ABI 2.5; optional, CHOICE only. Fn on the row of value
       `fn_value` in ADJ sets `fn_setting` (see GRKIT_USE) to its next value,
       and to 0 after the last one, and the live view shows the change at
       once. Fn on the other rows opens the settings as before. 0 for none:
       value 0 is Off. */
    u32 fn_value;
    u32 fn_setting;
    /* Since ABI 2.9; optional, CHOICE and SETTINGS pages only: of a setting
       of this module, or since ABI 2.12 also of a used setting. The order of
       the values of the page setting in ADJ and MENU: `rows` values, each
       once, or 0 for the order of the values. The value of a setting stays
       its number, so a value added last can show between others. */
    const u8 *order;
    /* Since ABI 2.11; optional. For each row of `settings`, the order of
       the values of its setting in MENU and in the app, as `order` gives
       for the page setting: the values of the setting, each once, or 0 for
       the order of the values. Entry 0 is 0. Since ABI 2.13, a row of a
       used setting can have an order too. */
    const u8 *const *row_orders;
    /* Since ABI 2.12; optional, CHOICE and SETTINGS pages with `settings`.
       For each row of `settings`, the abbreviations of the values of its
       setting, from which the core draws the icon of each value in the GRKit
       list of an in-camera RAW development, which shows only icons: one word
       for each value, up to four characters of 0-9 and A-Z, the first in the
       low byte (GRKIT_ABBREVIATION), or 0 for a row that shows tile 0 of the
       module. Entry 0 is 0: the page setting shows the icons of the page. */
    const u32 *const *row_abbreviations;
} GrkitPage;

/* ---- picture.plane -------------------------------------------------------- */

#ifndef GRKIT_CORE_SURFACE
/* One YCbCr plane of a recorded picture, with its visible area. Luma rows are
   `pitch` bytes apart. Interleaved CbCr rows follow, one for every second
   luma row when `half` is set. A plane owns only the first `width` bytes of
   each row. The bytes from `width` to `pitch` can hold another picture, so
   work row by row, never on `pitch * height` bytes as one block. Y, Cb, and Cr
   use the full range of a JPEG: Y is 0 for black and 255 for white, and Cb and
   Cr are 128 for gray. */
typedef struct { u32 y, c, width, height, pitch, half, left, top, right, bottom; } Plane;
/* The planes of one encode: the main picture, the screennail, and the
   thumbnail, without duplicates. `mono` is set for a monochrome picture.
   `scratch` holds GRKIT_PLANE_SCRATCH bytes for this call. The planes keep
   the landscape layout of the sensor in each posture of the camera; `turns`
   is the quarter turns clockwise that show the picture upright, as its EXIF
   Orientation does: 0 (Orientation 1), 1 (6), 2 (3), or 3 (8). The core
   reads `reserved_shot` for picture_shot (since ABI 2.1); a module does
   not use it, as it does not use `reserved`. `preview` is 1 for the preview of
   a RAW development (since ABI 2.17): `planes[1]` is the picture that shows,
   and `planes[0]` is the main picture, to measure by. No one sees changes to
   the main picture then, so a filter leaves it out to save time. `seed` is a
   number that differs from picture to picture, for a filter that draws
   something random (since ABI 2.17). The preview of a RAW development and its
   JPEG have the same one. */
typedef struct {
    Plane planes[4];
    u32 count;
    u32 reserved;
    u32 mono;
    u8 *scratch;
    u32 turns;
    u32 reserved_shot;
    u32 preview;
    u32 seed;
} PictureSet;
/* The address of the chroma row of luma row y. */
static inline u32 chroma_row(const Plane *p, u32 y) { return p->c + (p->half ? y >> 1 : y) * p->pitch; }
#endif
#define GRKIT_PLANE_SCRATCH 141376U
/* The bytes at an address of a plane. A host test maps the addresses to its
   own buffers. */
#ifndef GRKIT_BYTES
#define GRKIT_BYTES(address) ((volatile u8 *)(address))
#endif

/* A filter of the planes of each recorded picture. The core calls `apply`
   with the value of `setting` (see GRKIT_USE) for each recorded picture, and
   does not call it while the value is 0. Filters run in ascending `stage`,
   after the color of the effect: */
#define GRKIT_STAGE_FRAME 20U /* frames over the picture */
#define GRKIT_STAGE_MARK 30U  /* marks over the picture, such as the date */
typedef struct {
    u32 size;
    u32 stage;
    u32 setting;
    void (*apply)(PictureSet *set, u32 value);
    /* Since ABI 2.12. Zero for no extra condition, otherwise one plus the
       setting reference whose nonzero value enables this filter. */
    u32 enabled_by;
} GrkitPlaneFilter;

/* The local time: u16 year, then u8 month, day, hour, minute, and second. */
typedef struct { u16 year; u8 month, day, hour, minute, second, reserved; } GrkitDateTime;
void local_time(GrkitDateTime *out);
/* n / d, rounded down, for d > 0. The core exports no compiler helper for
   division, so a module divides by a variable only through this function. */
u32 divide(u32 n, u32 d);
/* Write a line to GRKIT/PROFILE.LOG on the card: the module name, `text`, and
   `value` as a signed number. It works only while the card has the file
   GRKIT/PROFILE.TXT, and otherwise returns at once. Module code of each task may
   call it. The core copies the first 47 characters of `text`, printable
   ASCII, and writes the lines every few seconds. It keeps the last 32 lines
   until then, and the file tells how many it lost, so log a change and not
   each frame. Since ABI 2.17. */
void debug_log(const char *text, s32 value);
/* The camera that runs the module. An HDF camera is its base camera. A later
   GRKit can add numbers, and it is GRKIT_CAMERA_UNKNOWN on a firmware that the core
   does not know. Since ABI 2.17. */
#define GRKIT_CAMERA_UNKNOWN 0U
#define GRKIT_CAMERA_GR3 1U
#define GRKIT_CAMERA_GR3X 2U
#define GRKIT_CAMERA_GR4 3U
#define GRKIT_CAMERA_GR4_MONOCHROME 4U
u32 camera_model(void);
/* The white of the effect of a recorded picture: the R, G, B levels (0-255)
   that its brightest light reaches, input 255 of the effect's curves after
   its post matrix. It is 255 each without an effect. A color effect ends
   below 255, so a filter that looks for clipped light compares levels with
   this white. The Fn adjustments are not in it. Since ABI 2.1. */
void picture_white(const PictureSet *set, u8 white[3]);
/* The shooting data of a recorded picture, as the camera records it in the
   EXIF of the picture. Set `size` to sizeof(GrkitShot) before the call:
   picture_shot fills the fields of that size that the core knows, sets
   `size` to the bytes it filled, and sets `known` to the GRKIT_SHOT_* bits of
   the fields that hold a value. A `size` below 8 (no room for `size` and
   `known`) gets nothing. A later ABI adds fields at the end, so a module
   built with this header keeps working. Since ABI 2.1.
   The exposure is in APEX values in 1/256 EV, as the camera computed them.
   f_number, iso, and exposure_us come from them; the EXIF shows the
   nominal value of the nearest third of a stop (f/5.6 for f/5.66, ISO 2500
   for 2780). In a RAW development the data are those of the DNG.
   scene_ev is the exposure value at ISO 100, the light of the scene: about
   12 to 15 in sunlight, 8 to 11 indoors or at dusk, and 3 to 7 on a lit
   street at night. */
#define GRKIT_SHOT_EXPOSURE 0x01U     /* av to iso */
#define GRKIT_SHOT_COMPENSATION 0x02U /* compensation */
#define GRKIT_SHOT_FOCAL 0x04U        /* focal, focal_35mm */
#define GRKIT_SHOT_TAKEN 0x08U        /* taken */
#define GRKIT_SHOT_FLASH 0x10U        /* flash */
#define GRKIT_SHOT_PROGRAM 0x20U      /* program */
#define GRKIT_SHOT_METERING 0x40U     /* metering */
#define GRKIT_SHOT_LEVEL 0x80U        /* roll, pitch */
typedef struct {
    u32 size;
    u32 known;
    s32 av;           /* Av: the f-number is 2^(Av / 2) */
    s32 tv;           /* Tv: the exposure time is 2^-Tv s */
    s32 sv;           /* Sv: the ISO speed is 3.125 x 2^Sv (ISO 100 is 5) */
    s32 scene_ev;     /* Av + Tv - Sv + 5 */
    s32 compensation; /* the exposure compensation, 1/256 EV */
    u32 exposure_us;  /* the exposure time in microseconds, also of a bulb or time exposure */
    u16 f_number;     /* times 10 */
    u16 iso;
    u16 focal;        /* the focal length in 1/10 mm */
    u16 focal_35mm;   /* in mm, as on 35 mm film */
    u8 program;       /* EXIF ExposureProgram */
    u8 metering;      /* EXIF MeteringMode */
    u16 flash;        /* EXIF Flash */
    GrkitDateTime taken; /* the capture time, as EXIF DateTimeOriginal */
    /* Since ABI 2.17: the angles of the camera body in 1/100 degree, from the
       electronic level when the core starts to process the picture, just
       after the exposure. They do not include Horizon Correction. A RAW
       development does not know them.
       roll: 0 in landscape, positive with the camera turned clockwise as
       seen from behind, -18000 to 18000. Turn the picture clockwise by it to
       make the horizon level. With the lens almost straight up or down, it
       means nothing.
       pitch: 0 with the lens level, positive with the lens up, -9000 to 9000.
       A GR III measures steps of 1/4 degree. */
    s16 roll, pitch;
} GrkitShot;
void picture_shot(const PictureSet *set, GrkitShot *shot);
/* The film of the effect of a recorded picture, for a filter that draws what
   the film would, such as grain: GRKIT_FILM_KNOWN, the GRKIT_FILM_* bits,
   and the exposure index of the film (GRKIT_FILM_ISO). It is 0 while Follow
   Film is Off, without an effect, and for an effect without a film. Since
   ABI 2.10. */
#define GRKIT_FILM_POSITIVE 1U          /* a slide film, scanned directly; else a negative printed on paper */
#define GRKIT_FILM_CINE 2U              /* a motion picture film; else a still film */
#define GRKIT_FILM_WEAK_ANTIHALATION 4U /* a weak anti-halation layer */
#define GRKIT_FILM_KNOWN 0x80U
#define GRKIT_FILM_ISO(film) ((film) >> 16)
u32 picture_film(const PictureSet *set);

/* ---- events --------------------------------------------------------------

   A module subscribes to events with one GrkitSubscriber (GRKIT_POINT_EVENT,
   `[events]` in module.toml). The core calls `handle` in the App task, the
   task of the camera UI, so the handler can call the timer and UI services:

     GRKIT_EVENT_SYSTEM_READY     once after each start, when the shooting
                                  screen first shows GRKit. a and b are 0.
     GRKIT_EVENT_SETTING_CHANGED  after a setting or a capability changes in
                                  the GRKit menu or through setting_set: a is
                                  the handle, b the new value.

   A handler returns at once. A setting_set in a handler does not send a
   second SETTING_CHANGED. */
#define GRKIT_EVENT_SYSTEM_READY 1U
#define GRKIT_EVENT_SETTING_CHANGED 2U
typedef struct {
    u32 size;
    u32 events; /* GRKIT_EVENT_* bits */
    void (*handle)(u32 event, u32 a, u32 b);
} GrkitSubscriber;

/* ---- timer ---------------------------------------------------------------

   timer_start calls `fire(arg)` once, `ms` milliseconds later, in the App
   task. It returns a timer, or 0 when no timer is free (GRKIT_TIMERS for all
   modules). timer_cancel stops a timer that has not fired. Call both only in
   the App task: in an event handler, a timer callback, or a UI callback. */
#define GRKIT_TIMERS 8U
u32 timer_start(u32 ms, void (*fire)(u32 arg), u32 arg);
void timer_cancel(u32 timer);

/* ---- UI -----------------------------------------------------------------

   The core shows the native message box of the camera on the GRKit page of
   ADJ, so a module looks like the native camera. A text is one string for
   each menu language (GRKIT_LANGUAGES), as the texts of a page. The UI
   shows only while the GRKit page of ADJ is open, and one box at a time: a
   call returns 1 when the box shows, else 0. ADJ exit closes the box
   without a callback. Call these in the App task.

     ui_toast           a panel that closes after `ms` milliseconds.
     ui_message         a message. OK or MENU closes it and calls done(arg).
     ui_confirm         Execute and Cancel, the cursor on Cancel. OK calls
                        done(1, arg) for Execute, else done(0, arg). MENU
                        calls done(0, arg).
     ui_progress_open   a message with a progress bar at 0 %. The box takes
                        the keys until ui_progress_close.
     ui_progress_set    the bar, 0 to 100 %.
     ui_progress_close  closes the bar. With a text, it shows the text for
                        1.5 s, else it closes the box. */
typedef const u16 *const *GrkitText;
u32 ui_toast(GrkitText text, u32 ms);
u32 ui_message(GrkitText text, void (*done)(u32 arg), u32 arg);
u32 ui_confirm(GrkitText text, void (*done)(u32 executed, u32 arg), u32 arg);
u32 ui_progress_open(GrkitText text);
void ui_progress_set(u32 percent);
void ui_progress_close(GrkitText text);
/* ui_slider shows a message with the native slider for a value from min to
   max. Up and Down move it by one, Left and Right by a tenth of the range,
   and each move calls changed(value, arg), for example to preview the value.
   OK calls done(1, value, arg), MENU done(0, the value at the start, arg).
   changed and done can be 0. It returns 0 when max <= min, max - min is
   more than 65535, or value is out of the range, and as the other boxes. */
u32 ui_slider(GrkitText text, u32 min, u32 max, u32 value, void (*changed)(u32 value, u32 arg),
              void (*done)(u32 committed, u32 value, u32 arg), u32 arg);

/* ui_open_native opens a native screen of the camera from the GRKit page,
   after the current event. MENU on the screen returns to ADJ, which opens
   the GRKit page that was open, and then the core calls back(arg) (back
   can be 0). It returns 1 when the screen will open, else 0: an unknown
   screen, the GRKit page is not open, a confirm or a message shows, or a
   screen already waits to open. The same rules as for the boxes apply. */
#define GRKIT_NATIVE_WHITE_BALANCE 1U /* the white balance list (still) */
#define GRKIT_NATIVE_LCD 2U           /* the LCD settings */
u32 ui_open_native(u32 screen, void (*back)(u32 arg), u32 arg);

/* ---- descriptor ----------------------------------------------------------- */

#define GRKIT_POINT_OVERLAY_LAYER 1U
#define GRKIT_POINT_MENU_PAGE 2U
#define GRKIT_POINT_PICTURE_PLANE 3U
#define GRKIT_POINT_EVENT 4U
#define GRKIT_POINT_VIEWFINDER_INDICATOR 5U
/* Since ABI 2.17: another STATUS_ROW indicator of the module. The update
   service of GRKit 1.8 refuses a package with more than 8 indicators of the
   point above and skips this one, so `grkit module build` uses it from the
   second STATUS_ROW indicator of a module that has more than two. */
#define GRKIT_POINT_MORE_INDICATOR 6U

typedef struct {
    u32 point;
    const void *impl;
} GrkitRegistration;

typedef struct {
    u32 size;
    u32 abi;
    const GrkitRegistration *registrations;
    u32 registration_count;
    const GrkitSetting *settings;
    u32 setting_count;
    /* Full names of settings of other modules or of the core, MODULE.KEY.
       A name that starts with '?' is optional. Only public settings. */
    const char *const *uses;
    u32 use_count;
    /* The artwork tiles of the module, GRKIT_TILE_BYTES each. Since ABI 2.3,
       `grkit module build` puts them after the module file, where INSTALL
       copies them to the icons without loading them as code: then `tiles`
       is 0 and `tile_count` gives their number. Tiles in the code still
       work. */
    const u8 *tiles;
    u32 tile_count;
    /* Since ABI 2.4: GRKIT_MODULE_COLOR_ONLY, or 0. A 40-byte descriptor of
       an earlier ABI has no flags. */
    u32 flags;
    /* Since ABI 2.8: the number of languages of each text of the module,
       from 5 to GRKIT_LANGUAGES: GRKIT_LANGUAGES for a module of this
       header. A descriptor of an earlier ABI has none, and its texts have
       5 languages. */
    u32 languages;
} GrkitModule;

/* The module loads only on a camera with a color sensor. On GR IV
   Monochrome the installer does not load it, and the GRKit tab of MENU
   does not list it. */
#define GRKIT_MODULE_COLOR_ONLY 1U

/* The descriptor of this module. */
extern const GrkitModule grkit_module;

#define GRKIT_COUNT(array) (sizeof(array) / sizeof((array)[0]))

/* Define the descriptor of the module by hand. A module with a module.toml
   gets it from `grkit module build`. Pass 0 and 0 for no settings, no used
   settings, or no tiles. */
#define GRKIT_MODULE(registrations, settings, setting_count, uses, use_count, tiles, tile_count) \
    __attribute__((used)) const GrkitModule grkit_module = { \
        sizeof(GrkitModule), GRKIT_ABI, (registrations), GRKIT_COUNT(registrations), \
        (settings), (setting_count), (uses), (use_count), (tiles), (tile_count), 0, GRKIT_LANGUAGES }

#endif
