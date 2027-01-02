# Module reference

This document gives the contracts and rules of the GRKit module interface. [modules.md](modules.md) shows how to write, test, build, and install a module.

The interface is experimental in GRKit 1.x. A minor release can change it. Its changelog then says so.

## Where each contract is defined

The code defines each key, field, limit, and number. This document does not copy them.

- The manifest keys and their checks: the `*Spec` structs and their doc comments in `crates/grkit-build/src/module.rs`.
- The text keys: `PageText` in `crates/grkit-build/src/module.rs`.
- The services, events, descriptor structs, and their fields: `runtime/sdk/grkit.h`.
- The host test harness: `runtime/sdk/grkit_test.h`.
- The capabilities and their values: `crates/grkit-core/src/capabilities.rs`, and the comment on settings in `runtime/sdk/grkit.h`.
- The limits: `runtime/abi.h`, `runtime/grm_format.h`, and `crates/grkit-core/src/runtime`.
- The load errors: the numbers in `runtime/module_link.h`, and the reason texts in `runtime/install_report.h`.
- The file format: `crates/grkit-core/src/grm.rs`.

## Module folder

A module folder holds `module.toml`. A module with a page also holds its text, `text/<language>.toml`. `text/en.toml` is necessary, and a menu language without a file gets the English text. The menu languages are `Language::ALL` in `crates/grkit-core/src/language.rs`. A module with C sources also holds `test.c`, the host test. A module with only data has no C sources and no test.

The package modules are in `SCRIPT/GRKIT/MODULES`. A person adds modules in `GRKIT/MODULES`. A file in `GRKIT/MODULES` replaces the package module with the same name. The installer loads a file only if its name is `<ID>.GRM`.

## module.toml

`grkit module build` turns the manifest into the descriptor of the module. A module author does not write the descriptor in C. An unknown key is an error.

These rules connect several keys:

- A manifest gives at least one page, layer, indicator, filter, or event subscriber.
- Each layer, indicator, filter, and the event subscriber is one registration. A page is one registration, and each child of a group page is one more. The limit of registrations counts all of them.
- A setting reference is a key of `settings`, or a name of `uses` without its `?`.
- `order` gives the default place of the module in ADJ and in the GRKit tab of MENU. The official modules use small orders, so a module without `order` follows them. ADJ Order in MENU changes the place in ADJ.
- A `color_only` module does not load on GR IV Monochrome. The GRKit tab of MENU does not list it there.

### settings

The core stores each value from 0 to `values` - 1. Value 0 is Off for a page, a layer, and a filter.

To add a value to a setting, add it as the last value. Then give the setting an `order` to list the new value between the others. The old values keep their numbers, so saved values, recipes, and photos stay valid.

Each row of a page shows the `order` of its setting: in ADJ, in MENU, and in the app. A used setting has no `order`. When the first row of a page is a capability, the `order` of the page gives the order of its values, as `modules/flash` shows. For a later row that is a capability, `orders` of the page gives the order by the setting, as `modules/flash-gr3` shows for `CORE.FLASH_GN` (ABI 2.13).

A `color_only` setting keeps its value on GR IV Monochrome, but its rows do not show there. It cannot be the first row of a page or of a group child.

### page

A module has at most one page. The page kinds are `choice`, `settings`, and `group`.

A choice page has one row for each value of its setting. OK on a row sets the value. The text gives one row label for each value, and the build checks the count. For a page of a used setting, the build counts the rows of `text/en.toml`, and the installer checks this count against the setting.

A page can also list up to 9 rows of a native settings page in `settings` (8 before ABI 2.14, 5 before ABI 2.12). The first row is the page setting. The other rows are settings of the module or used settings. This is also true for a page of a used setting, as `modules/framing` shows. Fn in ADJ opens the native settings page when it has two rows or more. INSTALL leaves out the row of an optional used setting that no module has. A row with more values than a native value page holds lists them on a long value page.

A `settings` page is one ADJ entry that opens its native settings directly. It has no `setting`, `off_row`, or `options`. It needs a module tile. Its text gives `title`, and the label and values of each row. Its first row must be available for the page to load. INSTALL leaves out a later optional row that is not available. This excerpt shows only the page and its settings:

```toml
[[settings]]
key = "BLOOM"
values = 4

[[settings]]
key = "HALATION"
values = 4

[page]
kind = "settings"
settings = ["BLOOM", "HALATION"]
```

A `group` page is one ADJ entry with an icon list of its children. Each child is a native settings page that shows only in MENU. The first setting of a child has value 0 for Off, and the other values turn the child on. That setting must be available, so it cannot be an optional use. Each child takes one page slot from the limit of loaded pages. The children have at most 20 settings rows in all. `modules/glow/module.toml` is a complete group page.

A page of `CORE.TONE`, `CORE.RECIPE`, or `CORE.WIRELESS` gets its rows from the core. Its text has only `title`. It has no `off_row` and no `settings`.

With `options`, the settings page of the module in MENU has an Options row. Options turns each value of the page on or off in ADJ. A page with options needs `off_row`, because Off stays on. With two options or more, the settings page also has an Order row. A page of `CORE.CROP` or `CORE.BORDER` has no Order row, because its values are steps of one scale.

`fn_cycle` makes Fn on the row of one value step another setting. ADJ stays on the row, and the live view shows the change at once.

`off_icon` gives the icon of the Off row of a choice page without `off_row`. The root row still shows tile 0 while the setting is Off.

#### Pages in ADJ and in MENU

A settings page opens its native settings on OK, Right, Fn, or a touch. Each row changes only its own setting. MENU shows Enable, then the same rows.

OK on a group child opens the list of the values of its first setting. OK on a value sets it and returns to the row of the child. MENU returns there without a change. Fn on a child opens the native settings page of the child. A selection mark shows each child that is on.

In MENU, a group page shows Enable and one row for each child. Each child row shows the value of the first setting of the child, and opens the same native settings page as ADJ. The Enable setting of the module controls the whole module.

Each module also has a row in the GRKit tab of MENU. The row of a module opens Enable, then the rows of the settings page, or the row of the page setting for a page without settings rows.

In an in-camera RAW development, the GRK row is the first row of the list. It lists Recipes, Film Look, Grain, Dust & Scratches, Glow, Border, and Date Imprint. OK on a module, or on a child of a group, shows the rows of its settings page that change the picture, and OK on a row shows its values. The rows show only icons, and the subtitle names the highlighted module or setting with its value: a row shows the icon of its value, and each value its own icon, from the page for the first row, and for a later row a text tile that the core draws from [`abbreviations`](#icon-sources). A page with one such row shows its values at once. OK on a value sets it for that development only, and shows the row again. MENU goes back one step: from a child, to the children of its group. The first row always shows. A later row shows if the development copies its setting, which is each module setting and the core settings of Grain and Border, and if the setting is no condition of an indicator of a module that is not stopped, except the setting of the icon of that indicator. So the `ICON` switch of a module does not show, and a setting that changes the picture must not be a condition of an indicator. Film Look lists Off and the looks of its page in ADJ, and Fn on a look opens its parameters. The Image Control list shows the native types and then the looks, and a native type that the user selects there turns Film Look off. Recipes lists Off and the recipes that ADJ shows. A recipe there sets the look, the white balance, and the corrections of the development, and leaves its exposure settings out. Off, and each recipe for what it does not set, gives back the white balance and the corrections of the photo. When the development has a value that no row shows, such as settings that match no recipe or a look that is off in ADJ, the values start with a row for it, and OK on that row changes nothing. An effect that the DNG does not record starts off: a development sets the setting of each filter to 0 before it reads the record.

### layers

A layer paints over the still live view. The core calls `paint` for each draw of the live view with the value of the layer setting. The core does not call a layer whose value is 0 or whose `enabled` conditions do not match. A layer without a setting gets the value 1.

`follow_disp` hides a layer while DISP hides the native information. `full_disp` shows a layer only while DISP shows the full information. A layer has one of them at most.

While the page of a layer setting is open in ADJ, the core paints the layer with the highlighted value on the ADJ canvas. On the ADJ canvas, a condition on the previewed setting reads the highlighted value. The other conditions read committed values. `live_only` keeps a layer off the ADJ canvas.

`movie` also paints a layer on the live view of movies, from ABI 2.12. There the layer area is the 16:9 picture, without a Framing ratio or a crop, and a layer bound to `CORE.ASPECT` or `CORE.CROP` does not paint. The lines show on the screen only, not in the movie. ADJ of movie mode shows the page of a layer setting that a `movie` layer has, and previews it in that area.

Layers paint in ascending `order`. A layer with the same order as another paints after the layers of earlier modules. Select an order relative to the official layers in `modules/*/module.toml`. For example, the Framing mask paints at 10 and Guides at 20.

A layer gets the displayed area in `Surface`. The comment on `Surface` in `runtime/sdk/grkit.h` gives how Framing and Crop change that area.

### indicators

An indicator declares a viewfinder status icon and its visibility. The core owns its placement, its redraw, and its removal. The core does not call module code to draw an indicator.

Indicators show committed settings, not the highlighted values of ADJ. An enabled icon does not mean that the effect has a live preview. The core also hides the indicators of a stopped module, and all indicators while GRKit is off. The installer reports registration conflicts and capacity failures.

The status row shows only in the full-information still viewfinder. It does not show in ADJ previews, video, or playback. It uses screen coordinates, independent of the photo area. It ends before the native focus distance. The indicators show in module order, then in declaration order. A disabled indicator leaves no gap. When the camera shows its own information in the row, such as the white balance shift or the dial guide of Snap mode, the row moves to the free space next to it. The row waits while the load cue shows. An indicator that does not fit is not shown, and the indicators after it are not shown.

The `image_control` slot has one owner. Its indicator replaces the native Image Control icon of the still viewfinder. When the indicator is disabled or cannot resolve its icon, the core shows the native icon again. The slot does not change the Image Control setting of the camera or the playback icons.

### Icon sources

Indicators, group children, and the `off_icon` of a choice page use the same icon table. `IconSpec` in `crates/grkit-build/src/module.rs` gives its forms: a fixed tile, a tile for each value of a setting, the icon of the committed `CORE.TONE` effect, or a core label.

A tile mapping covers every value of its setting. An icon source does not decide whether a feature is on. An indicator uses its `enabled` condition for that.

A core label is the native live-view text, such as the focus distance `2.5m`. Only a status-row indicator shows one. The labels that a module can name are the first entries of `OVERLAY_LABELS` in `crates/grkit-core/src/artwork.rs`, up to `MODULE_LABELS`. A label keeps its place in each release. With a setting, value n shows the label n places after the named one. `label = "ratio"` with `CORE.ASPECT` shows the label of each Framing ratio, also of a ratio that a later release adds.

`abbreviations` of a page or of a group child names each value of a later settings row, for the GRKit list of an in-camera RAW development (`Abbreviations` in `crates/grkit-build/src/module.rs`). The key is the setting of the row, and the list has one abbreviation for each value. The core draws each abbreviation as a text tile when the list opens, so the module needs no tile for it. An abbreviation has 1 to 4 characters of 0-9 and A-Z. Use a letter where it is clear, as S, M, and L, and a short word where a letter is not, as AUTO or GR1S. Each value of a row needs a different abbreviation. A later row without `abbreviations` shows tile 0 for each value. The first row shows the tiles of the page. The core reads the abbreviations from `GrkitPage.row_abbreviations`, which ABI 2.12 adds. This excerpt of `modules/date/module.toml` shows only the rows of the page:

```toml
[page]
setting = "STYLE"
settings = ["STYLE", "LOOK", "POSITION", "ICON"]
abbreviations = { LOOK = ["CLSC", "GR1S", "GRII"], POSITION = ["FILM", "UPRT"] }
```

### filters

A plane filter changes the YCbCr planes of each recorded picture. The core calls `apply` with the value of the filter setting. It does not call `apply` while the value is 0. Since ABI 2.12, `enabled_by` can name a second setting. The filter runs only when both settings are nonzero. An absent optional setting in `enabled_by` disables the filter.

Filters run after the color of the effect, in ascending stage. In one stage, they run in module order. Use the `frame` stage for frames over the picture, and the `mark` stage for marks such as the date.

The planes keep the landscape layout of the sensor. `PictureSet.turns` gives the quarter turns that show the picture upright. A filter sees the picture without the border of `CORE.BORDER`.

Since ABI 2.17, the core also calls `apply` for the preview of a RAW development, with `PictureSet.preview` at 1. Then `planes[1]` is the picture that shows, and `planes[0]` is the main picture. Read `planes[0]` to measure, and change only `planes[1]`. `PictureSet.seed` differs from picture to picture. A filter that draws something random starts from it, so that the preview and the JPEG get the same result.

A filter can use only these bytes of a plane:

- Read the first `width` bytes of each row, for `height` rows.
- Write only the visible area, from `left` to `right` and from `top` to `bottom`. `right` and `bottom` are not part of the area.
- Get the address of a chroma row from `chroma_row`. Keep temporary data in `scratch`.

`pitch` is the distance between two rows. The bytes from `width` to `pitch` do not belong to the plane and can hold another picture. So process a plane row by row. Do not copy or fill `pitch * height` bytes as one block.

### events

The core calls the event handler in the App task, the task of the camera UI. So a handler can call the timer and UI services. A handler must return at once. A `setting_set` in a handler sends no second event, so a handler cannot loop. `runtime/sdk/grkit.h` gives the events and their arguments.

## Text files

An unknown key is an error. The build checks that the font of the camera can draw each text of each language.

`description` is optional. It says in one short sentence, without a period, what the module does. The camera does not show it. The phone app shows it for an official module that the camera does not have.

The GRKit tab of MENU shows the title of the page as the module name. A choice root row shows the title and the summary of the value. A group root row shows the title and the titles of the children that are on, or Off. A settings root row shows only the title. The length limit of a text also applies to the composed root row.

## Tiles

A tile is a 40 x 40 PNG file. Built-in artwork follows the [icon design rules](icon-guidelines.md).

On a choice page, tile n shows value n. Tile 0 also identifies the module, and the root row shows it while the setting is Off. A settings page needs only tile 0. A group page needs tile 0 and at least one more tile for each child. It also needs each tile that an explicit icon names.

The build stores the tiles after the module code. INSTALL copies them to icon slots. So the tiles do not count toward the code size of a module. All loaded modules share one limit of tiles.

## Settings

A module reads and changes a value only through `setting_get` and `setting_set`. Read a setting each time that you use it. The menu, recipes, and other modules can change it at any time. `setting_set` with a value out of range does nothing.

### Saved settings

The state file keeps a saved setting under a number that the core computes from its full name, `MODULE.KEY`. So a new module ID or a new key loses the saved value.

- A setting without a valid saved value starts at `default`.
- If a new version has fewer values, a saved value out of the range is not restored.
- INSTALL restores a saved value only when its module loads. If the module is Off or missing, the file keeps the value.
- The resident loader writes the file 2 to 4 s after the last change.

### Used settings

A module names each setting of another module or of the core in `uses`, at most 12 (8 before ABI 2.13). A used setting is a public setting of another loaded module, or a capability of the core.

- If a required used setting is missing, the module does not load. The report names the setting.
- A name that starts with `?` is optional. If it is missing, its handle is `GRKIT_NO_SETTING`, and `setting_get` returns 0. The installer does not register a page, a layer, or a filter of a missing optional setting.
- A setting of a module that does not load is missing. This is also true when that module comes later in the order.
- A module that is Off loads stopped. So its settings are not missing.
- A capability needs hooks in the camera firmware. If the running firmware build does not have them, a required use of the capability stops the module from loading. An optional use goes without it.

## Capabilities

A capability is a public setting of the core, `CORE.<KEY>`. A module uses one by its name in `uses`. The core applies the value, so no module code runs in the hot path. INSTALL installs the firmware changes of a capability only when a loaded module uses it.

The values of each capability are in `crates/grkit-core/src/capabilities.rs` and in the comment on settings in `runtime/sdk/grkit.h`. These rules are camera behavior that the code does not state in one place:

- `CORE.TONE`: the page gives only its title. The core gives the rows: the effects, their icons, the preview, and the Fn adjustments. The value of an effect is valid only during one start, because the effects and their order can change. Keep no value across a restart. Movies take the same effect, and ADJ of movie mode shows the same page.
- `CORE.RECIPE`: the page gives its title and four tiles: the module, Undo, Save, and Default or a recipe without an effect icon or a native Image Control icon. The core gives the rows. A recipe holds each setting of the picture, and sets only the capabilities that loaded modules use. `setting_get` returns 0, and `setting_set` does nothing. With `options`, Options lists each recipe that is on and selects the recipes that ADJ shows.
- `CORE.WIRELESS`: the page gives its title and its module tile, and shows only in MENU. The core gives the rows. The program `WIRELESS.BIN` in the package folder sends the photos. The camera leaves its own Wi-Fi network during a send, so the phone loses its connection until the send ends. `setting_get` returns 0, and `setting_set` does nothing.
- `CORE.ASPECT`: a page shows only the ratios that the camera offers. `setting_set` with an unsupported ratio does nothing. A nonzero ratio sets the native aspect to 3:2. Off clears the ratio and keeps the current native aspect.
- `CORE.ASPECT_MODE`: Crop crops JPEG photos to the ratio. Guides Only shows the ratio in the native 3:2 live view and does not crop. A later change to another native aspect hides this frame. A change of only the mode keeps the native aspect. When Framing crops a shot, the DNG keeps the native 3:2 area as its default crop. Embedded previews can show the selected ratio.
- `CORE.CROP`: a page shows only the crops that the camera offers. The focal lengths are those of a 28 mm lens. GR IIIx has the same crop factors of its 40 mm lens. In Crop mode, the camera crops JPEG and DNG in each native aspect and with each Framing ratio, and Exif names the focal length. The live view magnifies to 35, 40, and 50 mm. At 70 mm it shows the frame in the view of 50 mm. In ADJ, the live view follows the highlighted crop. The crop button of the camera steps through the crops.
- `CORE.CROP_MODE`: Frame Only shows the frame of the crop and does not crop photos. Crop + Frame crops photos, keeps focus and exposure inside the crop, and shows the frame in the uncropped live view.
- `CORE.BORDER`: the picture keeps its pixels, and the JPEG grows by the border. When the camera has too little free memory, such as GR IV in a long burst, the border is as wide as fits. An in-camera RAW development adds the current border. DNG raw data and the live view have no border.
- `CORE.GRAIN` and `CORE.GRAIN_SIZE`: the grain is in recorded pictures only. The live view and DNG files have no grain.
- `CORE.FLASH_COMP`: on GR IV, it changes the flash output that the camera computes for a shot with a flash on the hot shoe. On GR III and GR IIIx, it applies to the GF-2 Flash Mode, which keeps the flash at full output: the camera plans the aperture and the ISO for the compensation, within their range. The exposure of the background does not change. Each camera has its own official Flash module: `modules/flash` on GR IV and `modules/flash-gr3` on GR III and GR IIIx. A package leaves out the one that the camera cannot install.
- `CORE.FLASH_MODE`, `CORE.FLASH_AMBIENT`, and `CORE.FLASH_SLOWEST` on GR IV: they apply to a GF-2 whose output the camera sets, in P, Tv, Av, and M with ISO Auto. With Distance, the GF-2 fires at full output, and the core sets the shutter speed, aperture, ISO, and ND filter from the subject distance and the guide number of the GF-2. Without a subject distance, as when focus fails, Distance plans for the Snap focus distance of the camera. Tv keeps its shutter speed, Av its aperture, and M both. The background is as dark as `CORE.FLASH_AMBIENT` sets, at a shutter speed between the slowest one and 1/2500 s. Snap Distance Priority, a manual output, and a subject that no exposure within 1 EV fits keep the exposure of the camera. With Camera, `CORE.FLASH_SLOWEST` makes the shutter speed in P and Av no slower than it: ISO, and in P the aperture, make up the exposure. The camera itself goes down to 1/30 s, and to 32 s in the slow-sync flash modes, so the values from 1/4 to 1/30 s (ABI 2.15) have an effect only in these modes.
- `CORE.FLASH_GN` and `CORE.FLASH_OUTPUT` on GR IV: the camera sets the output only of the GF-2, and a flash with only the trigger contact looks like no flash to it. With a guide number in `CORE.FLASH_GN`, Distance also plans while the camera knows no flash. The plan is for a flash of that guide number at the output of `CORE.FLASH_OUTPUT`, which stays. It applies to still pictures, and it sets a shutter speed of 1/1000 s at most in P and Av. Without a flash on the hot shoe, the pictures are then too dark. A GF-2 keeps its own plan.
- `CORE.FLASH_MODE`, `CORE.FLASH_AMBIENT`, `CORE.FLASH_SLOWEST`, `CORE.FLASH_GN`, and `CORE.FLASH_OUTPUT` on GR III and GR IIIx: they apply to the GF-2 Flash Mode of the camera. In this mode, the camera plans the aperture and the ISO from the subject distance and a guide number, with the flash at full output, and the shutter speed for the background. `CORE.FLASH_GN` sets the guide number that the camera plans for: the GF-2 (about 3), or GN 4 to 24 for another flash at its full output. `CORE.FLASH_OUTPUT` (ABI 2.13) gives the output of that flash, from full to 1/64. The camera plans for the guide number at that output, which is 1.41 times smaller for each halving. With Distance, a background 1 to 3 EV darker gives a shutter speed 1 to 3 EV faster than that of the camera. Flash First gives at least the slowest shutter speed, 1/125 s with Camera. Without a subject distance, Distance plans for the Snap focus distance of the camera. `CORE.FLASH_SLOWEST` applies with Camera and with Distance, also in the slow-sync flash modes. The core never sets a shutter speed slower than that of the camera or faster than 1/4000 s, and the aperture and the ISO of the camera stay.
- `CORE.FLASH_POWER`: only GR IV has it. When the camera turns off, it does not send the GF-2 the command that turns it off.
- `CORE.FLASH_SYNC`: only GR IV has it. 1 fires the flash 2 ms before the end of the exposure, in place of at its start, so that the light of a moving subject trails behind it. When the exposure is too short to fire later, the flash fires at the start.
- `CORE.FLASH_RANGE`: the core sets it, and no page can show it. It is 1 while Distance plans the exposure with the subject within the range of the flash, and 2 while the exposure of the subject is off by more than 1/2 EV. On GR IV, 2 also means that the plan keeps the exposure of the camera because no exposure within 1 EV fits, such as for a subject too far for the GF-2. On GR III and GR IIIx, 2 means that the ISO range of ISO Auto, the aperture range, or the 8 m limit of the camera stops the plan more than 1/2 EV from the exposure that the guide number needs at the distance. The camera also gives a bright scene less flash on purpose; this does not set 2. It is 0 when Distance plans nothing, such as without a GF-2, outside the GF-2 Flash Mode, with Snap Distance Priority, or with a manual output. An indicator can use it in its conditions or its icon.

## Services

A module calls the core only through the functions that `runtime/sdk/grkit.h` declares. The installer links each call at power-on by the name. `EXPORTS` in `crates/grkit-core/src/grm.rs` lists the functions that the core exports. A new service is an addition to that list and to `grkit.h`, and it raises the minor ABI version.

The timer and UI services work only in the App task: in an event handler, a timer callback, or a UI callback. Layers and filters run in other tasks, where these services return 0. All modules share the timers. `timer_start` returns 0 when no timer is free.

## UI

The UI services show the native message box of the camera. A text is one UTF-16 string for each menu language.

- The box shows only while the GRKit page of ADJ is open. A call returns 1 when the box shows, else 0.
- One box shows at a time. A toast closes when a new box opens. A message, a confirm, or a progress box takes each key until it closes.
- ADJ exit closes the box without a callback.
- OK on a row of a choice page commits the value and returns to the GRKit list. On the page of a module's own ADJ entry, OK closes ADJ, as OK on a native value does. A commit can make the module show a box or open a native screen in its `SETTING_CHANGED` handler. ADJ then stays open on the page, so the box shows.
- `ui_open_native` opens the native screen after the current event. MENU on that screen returns to the GRKit page that was open, and then the core calls `back`.

## Code rules

The build or the installer rejects a module that breaks these rules:

- Call only the services that `grkit.h` declares. Do not name a firmware address or symbol, because the same file runs on each camera.
- Do not divide by a variable with `/` or `%`. Do not clear or copy a large array in one statement. The compiler calls helpers for them, which the core does not export. Use `divide(n, d)` and loops.
- Use at most 1536 bytes of stack in each call from the core, with all nested calls. Module code runs on the stacks of firmware tasks. Keep a filter below 800 bytes, because its task also runs the picture code of the firmware.
- Do not call a function recursively.

The build cannot check these rules:

- Return at once from an event handler, a timer callback, and a UI callback. They run in the task of the camera UI.
- Keep `paint` short. The core can call it for each frame of the live view. Compute a value one time, when its setting changes, and not for each pixel.
- Keep a filter short. The camera records the next picture of a burst after it. [Measure](modules.md#measure-the-cpu-use-on-the-camera) the module, and compare it with the official modules on the same camera.
- Layers, filters, and event handlers run in different tasks, and one can interrupt another. Share data between them only through settings or one aligned `volatile u32`. Do not expect two variables to change together.
- Write only the pixels of the surface or plane: 720 pixels of a surface row, and `width` bytes of a plane row. The bytes after them belong to others.
- Y, Cb, and Cr of a plane use the full range. Y is 0 for black and 255 for white. Cb and Cr are 128 for gray.

A module has no init function. The installer runs no module code at power-on: it reads the constant descriptor. Constant data is read-only. Static variables are writable.

## Compatibility

The installer loads a module whose ABI major version equals that of the core, and whose minor version is not larger. A minor version only adds functions, registration types, capabilities, or fields at the end of a descriptor. It does not change an existing contract. The installer accepts the smaller descriptors of earlier minor versions. `grkit module build` finds the lowest minor version that has everything that the module uses, writes it to the module file, and prints it as `abi`. So a module that uses only older services also loads on an older GRKit.

## Limits

The build checks the limits of one module. The installer checks the limits that all loaded modules share. A module that does not fit in what the earlier modules left does not load. The limits are in `runtime/abi.h` and `crates/grkit-core/src/runtime`.

GRKit loads up to 16 module files from both folders. A full list keeps the package modules, then the first other files in the default order. A file of `GRKIT/MODULES` never takes the place of a package module. The report gives the number of files that it left out, and the GRKit tab of MENU shows it as Not Loaded.

## Report errors

`GRKIT/REPORT.TXT` gives one line for each listed module. The line of a module from `GRKIT/MODULES` names that folder after the file name. A module that did not load has an error number and its reason text. `runtime/module_link.h` gives the numbers, and `runtime/install_report.h` gives the texts.

When a module does not load, the other modules still load. A module that requires a setting of it does not load either. A page, a layer, or a filter of an optional setting of it is not registered.

A module that loaded but is stopped has a line that names the cause: its Enable, Enable GRKit, or Enable at Start. The core calls none of its code until it is on. On applies at once. In safe mode, no module loads. A `color_only` module does not load on GR IV Monochrome, and this is not an error.
