# Architecture

GRKit adds features to Ricoh GR cameras without changing the firmware on the camera.
A package on the SD card installs private code into RAM at each power-on, and hooks connect that code to the running RTOS.
This document describes the parts and the approach. The source code and its comments hold the addresses, formats, and limits.

## Overview

```text
 developer computer / browser            camera
 ────────────────────────────            ──────────────────────────────────────────
 grkit build    ──► runtime build        Linux:  loader script ──► INSTALL
 grkit module   ──► GRM modules                     │  checks firmware, links modules,
 grkit effects  ──► GRF effects                     │  writes records, icons, hooks
 grkit package  ──► GRKit.zip  ── SD card ──►       ▼
 site (wasm)    ──► GRKit.zip                RTOS:   hooks ──► core ──► modules
```

There are three execution domains:

- Rust tools run on the developer computer or, through WebAssembly, in the browser.
- The installer runs in the camera's Linux, started by an SD script. On the official firmware, only Linux can write the RTOS code region. On the optional [fast-boot firmware](fastboot.md), the installer runs in the RTOS.
- The hooks, the core, and the modules run in the camera's RTOS.

The core is per target. It owns the firmware hooks, the state of each capability, and the hot paths. A module is the same file on each camera. It gives data, such as settings, pages, and text, and callbacks that the core calls. A module reaches the firmware only through the core.

| Path | Contents |
| --- | --- |
| `crates/grkit-core` | Formats, effect compilation, artwork, runtime templates, package assembly. No file or process access. |
| `crates/grkit-build` | Firmware checks, patch generation, Clang and LLD invocation. |
| `crates/grkit-cli` | The `grkit` command. It embeds `runtime/` and `resources/`, so it works outside the checkout. |
| `crates/grkit-wasm` | Package assembly in the browser, with the same checks as the CLI. |
| `crates/grkit-serve` | The Wi-Fi service, `SERVE.BIN`, which runs on the camera's Linux. See [Wi-Fi service](wifi-service.md). |
| `runtime/` | Native C and assembly: the installer, the hooks, and the core. `runtime/sdk/` is the module SDK. |
| `modules/` | The official modules. |
| `effects/` | Built-in effect definitions. See [effects/README.md](../effects/README.md). |
| `resources/` | Installation guides. |
| `web/` | The site: package builder and effect preview. See [web/README.md](../web/README.md). |

## Targets

A target is one firmware build. It gives the hook sites and the firmware addresses of that build. The targets of one camera line, such as the GR IV builds, form a family. The family lists its hooks once and shares the runtime code. Each build of a family must have each hook, each definition, and each feature of the family. So a change for one build fails until it reaches each build.

| Target | Cameras |
| --- | --- |
| `gr3-2.10` | GR III 2.10 and 2.20, GR IIIx 1.60 and 1.70, and their HDF models |
| `gr3-2.21` | GR III 2.21, GR IIIx 1.71, and their HDF models |
| `gr4-1.11` | GR IV 1.11, GR IV HDF, GR IV Monochrome |
| `gr4-1.20` | GR IV 1.20 and GR IV HDF 1.20, GR IV Monochrome 1.10 |
| `gr4-1.20-0528` | GR IV 1.20, the factory build of GR IV 30th Anniversary Edition cameras |
| `gr4-1.21` | GR IV 1.21 and GR IV HDF 1.21, GR IV Monochrome 1.11 |

A build whose code moved only a little runs the runtime of another build through [relocation](#relocation). An HDF camera runs the firmware of its base camera. `camera.rs` lists the releases of each camera and the runtime of each release.

## Installation

At each power-on, a loader script in the RTOS waits until the camera mounts the card. Then it runs two steps on Linux and stays resident:

1. SCAN lists the modules and the effects and writes an allocation plan. A new package also copies its effects into the effects library. The loader allocates the arrays of the plan in the RTOS.
2. INSTALL links the modules, writes the effect records and the icons, restores the saved settings, and installs the hooks last.

The resident loader then saves the settings when they change. Its resident part is a second script, `SCRIPT/GRKIT/RESIDENT.TTL`, which the loader includes after INSTALL: the interpreter reads a whole script before it runs it, so the start reads only the steps up to INSTALL.

INSTALL changes nothing on a firmware that it does not expect. Each address must resolve in the running image, and each hook site must hold its stock instruction. Each hook belongs to one extension point, and INSTALL installs only the points that the loaded modules need. When a camera has several targets, its package holds the installer of each, and the installer of the running build runs.

On the optional [fast-boot firmware](fastboot.md), the loader runs SCAN and INSTALL on the RTOS side right after power-on, through the fast-boot files of the package. It falls back to Linux if that SCAN writes no plan.

The loader writes `INSTALL.ERR` from the RTOS before each Linux step and removes it after the install. So a start that stops leaves its step on the card. The fast-boot steps write no file to the card: SCAN gives the plan header and INSTALL gives its status in the script array. The scripts also write a boot log, `GRKIT/BOOT.TXT`, with the time of each step.

### Card layout

A package holds only `SCRIPT`. `GRKIT` at the card root is the data folder: no package holds it, so a new package, copied by replace or by merge, keeps it.

| Path | Contents |
| --- | --- |
| `SCRIPT/GRKIT` | the loader, the installers, the package list, and the modules, effects, and recipe library of the package |
| `GRKIT/EFFECTS` | the effects library |
| `GRKIT/MODULES` | the modules that a person adds |
| `GRKIT/STATE.TXT` | the saved settings |
| `GRKIT/RECIPES.TXT` | the recipes |
| `GRKIT/GOODBYE.JPG` | the picture of Shutdown Screen |
| `GRKIT/USERMODE.TXT` | the settings of the mode dial: the snapshot and the value of each user mode, and the P/Av/Tv/M row; a copy of Enable GRKit, Enable at Start, Distance Unit, Uncropped RAW, Simplified Info. Battery, Custom Picture, Show Text, Effect Icons in Playback, Battery Percentage, Partial Color Base, and Follow Film |
| `GRKIT/REPORT.TXT`, `GRKIT/BOOT.TXT` | the result and the boot log of the last starts |
| `GRKIT/SAFE` | starts the safe mode |

A package module loads only if the package list names it, and a module in `GRKIT/MODULES` replaces the package module with the same name. A new package copies its effects into the library once, so an effect that a person deleted stays deleted. INSTALL adds the recipes of a package library to `GRKIT/RECIPES.TXT` once for each library, so a recipe that a person deleted stays deleted. The installer never renames or deletes a file in the data folder, because the camera's file systems do not support it reliably.

### Report and safe mode

`GRKIT/REPORT.TXT` gives the GRKit version and target, the result of each module, and the installed effects.

While `GRKIT/SAFE` exists, no module loads, and only module management stays in MENU, so a person can turn off the module that stopped the camera. The safe mode does not start by itself, because a count of unfinished starts also counts each quick power-off.

## Modules

Each feature is a module, `<ID>.GRM`, linked at power-on. The same file runs on each camera. A module that does not link is skipped, and the others load.

| Module | Contents |
| --- | --- |
| `FILMLOOK` | a page of `CORE.TONE` |
| `FRAMING` | a page of `CORE.ASPECT`, the mask, and the ratio label |
| `CROP` | a page of `CORE.CROP` and `CORE.CROP_MODE`, and the mask of the crop frame |
| `GUIDES` | the guides |
| `DATE` | the date imprint |
| `GLOW` | independent Bloom and Halation around the highlights of each recorded picture |
| `BORDER` | a page of `CORE.BORDER` and `CORE.BORDER_COLOR`: a white or black border around each recorded picture: the picture keeps all its pixels, and the JPEG grows by the border |
| `GRAIN` | a page of `CORE.GRAIN` and `CORE.GRAIN_SIZE`, and the plane filter of its Film-like style |
| `RECIPES` | a page of `CORE.RECIPE` ([Recipes](#recipes)) |

The core keeps the value of each setting. The capabilities, `CORE.<KEY>`, are settings of the core. The core keeps each in a header word that its hooks read, so module code never runs in a hot path. INSTALL applies the patches of a capability only when a loaded module uses it.

The core calls module code for these parts:

- Pages give the rows in ADJ and MENU.
- Layers paint on the live view.
- Plane filters change each recorded picture.
- Events, timers, and UI callbacks run in the App task.

[Writing a module](modules.md) is the guide for module authors, and [the module reference](module-reference.md) gives the keys, services, and limits.

## Menu

GRKit adds an entry to the ADJ toolbar that lists the module pages. It reuses the native ADJ list, so it behaves like a native entry. Fn on a row opens the native settings page of the module. ADJ Order can give up to four modules an entry of their own, before the GRKit entry: it shows the page of its module at once, and MENU there closes ADJ, as on a native entry. A title of ADJ that would reach under these entries moves down below the toolbar. ADJ Order can also hide a module from ADJ; the module keeps working.

### GRKit section of MENU

The Customize tab of MENU gets a GRKit section. It has **Enable GRKit**, **GRKit Settings**, a row for each module file in the default order, which turns the module on or off and opens its settings, and **About GRKit**. The switch Enable GRKit, which ADJ shows too, turns all modules off and on again and keeps the Enable of each. GRKit Settings has **Enable at Start**, which sets the switch at each start: On, Off, or Keep Last. It groups the other settings of the core in pages, and shows a group only while it has a setting. **Shooting Settings** has **Uncropped RAW**, which keeps the whole picture of the sensor in each DNG, and **Partial Color Base**, the look of a kept color of a monochrome effect. **Display Settings** has **Distance Unit**, which shows the Snap focus distances and the labels of the manual focus scale in meters or in feet, at once, **Simplified Info. Battery**, which shows the battery icon also in the simple information of the live view, where the camera shows it only for a low battery, **Battery Percentage**, which shows the charge in the battery icon in steps of 2 % and keeps the native icon for a low battery or external power, and **Effect Icons in Playback** ([Playback information](#playback-information)). **Shutdown Screen** has **Custom Picture** and **Show Text** ([Shutdown screen](#shutdown-screen)). A group page holds settings only. Then come **Mode Dial** ([Mode dial](#mode-dial)) and **ADJ Order**. ADJ Order lists the modules that ADJ can show and gives each a place: Top 1 to Top 4, an entry of its own in the ADJ toolbar; a position in the GRKit entry; or Hidden. A module that takes the entry of another one gives that one its own place. MENU on a page that another page opened returns to that page, with the cursor on the row that opened it. The settings pages are native pages of the camera. A module that is off loads stopped: the core calls none of its code, so on applies at once. A page with options can turn each of its values, or each effect, on or off in ADJ, and order them there.

The menu text follows the camera language.

## Pictures

- **Film Look** (`CORE.TONE`) replaces the color matrix and tone curves of Standard for still pictures and the live view. It can also drive the camera's hue-sector stage. Each effect has its own Fn adjustments, kept apart from the native ones. The Fn page of a monochrome effect shows the rows of the native Monotone type without its Toning and grain, with Partial Color: Off, Red, Orange, Yellow, Green, Blue, or Purple. That of a Solarized look of GR IV Monochrome shows only High/Low Key, Sharpness, Partial Color, and Clarity, as its native type does; its other adjustments stay neutral, also when a recipe or the saved state holds them. A kept color renders the effect with the colors of a look of the camera and the tone curves of the effect: **Partial Color Base** in Shooting Settings chooses Standard, the default, Vivid, or Positive Film for each monochrome effect, and a change applies at once. The hue-sector stage removes the chroma of the other hues, so the live view and the review after a shot show the kept color, and selective color then removes the faint chroma of near-gray parts from the recorded picture (`runtime/keep_color.h`). The live-view highlight warning and histogram follow the white of the effect. **Follow Film**, a row of the Film Look page of MENU after Film Stock, is Off by default. While it is On, a choice of an effect with film data in ADJ, MENU, Fn, or the app sets Grain size to Auto, the Grain tone to Slide for a positive film or Print, and the Halation color to Scarlet for a weak anti-halation layer or Orange; Auto then follows the exposure index of the film, in both Grain styles. It does not turn Grain or Halation on or off or change their strengths, and a recipe or the mode dial keeps its own settings (`runtime/follow_film.h`).
- **Framing** (`CORE.ASPECT`) selects a ratio and sets the native aspect to 3:2. `CORE.ASPECT_MODE` selects Crop or Guides Only, with Crop as the default. Crop changes JPEG dimensions. Guides Only marks composition on the 3:2 live view without applying the selected crop. Off and changes to the mode preserve the current native aspect. A later change to another native aspect hides the composition frame. The Custom mask uses the Transparency setting, from 0% (black) to 100% (clear) in 5% steps; its default is 50%.
- **RAW default crop**: when Framing crops a shot, DNG defaults to native 3:2 and preserves the shot's digital crop setting. The DNG writer changes only `DefaultCropOrigin` and `DefaultCropSize`. The capture snapshot identifies the shot's Framing crop. Embedded previews keep the selected composition.
- **Guides** follow the framing area in both Framing modes, so that they divide the frame that the photographer composes in. Without a framing area, they follow the native aspect ratio.
- **Recorded pictures**: a hook on the JPEG encode changes the main picture, the screennail, and the thumbnail. It applies the selective color of the effect and the plane filters of the modules. Each shot keeps its own settings, so continuous shooting is correct. Grain uses the camera's grain stage in its System style, and the plane filter of the Grain module in its Film-like style, which turns that stage off. Either way the live view and DNG files have no grain.

## Recipes

A recipe is a named set of picture settings that OK applies in one step: the look (a Film Look effect with its Fn adjustments and, for a monochrome effect, its kept color, or a native Image Control type with its parameters), Grain, Glow, white balance, the correction and noise reduction settings, the exposure settings, and the border. The capability is `CORE.RECIPE`; the `RECIPES` module is its page in ADJ and in MENU. In MENU a person chooses a recipe, then Apply, View, Rename, or Delete.

- **Store.** The camera keeps at most 64 recipes in `GRKIT/RECIPES.TXT`, with its own change count, so a change of a setting does not write the recipes again. At most 40 are on; the camera lists only those and keeps the others for the site. Undo steps stay in memory.
- **IDs.** Each recipe has a generated ID, which the recipe file keeps. A reference to a recipe holds the ID, so it stays with the recipe when the recipes move. A reference to a deleted recipe refers to nothing.
- **Record.** A recipe is the same six words in the core, in the recipe file, and in the package library. `grkit_core::recipes` defines them, generates their layout for the core, and gives the site the same codec through the wasm build. The words hold portable values, so a recipe of one camera line fails the checks of another. An effect recipe finds its effect by a hash of the effect ID.
- **Whole look.** A recipe holds each setting of the picture, so it gives the same picture after any other recipe. A save on the camera also holds the exposure settings and, while the `BORDER` module is loaded, the border, and apply sets them. It holds the color of a border only while the border is on. A preset can leave the exposure settings and the border out; apply then keeps those of the camera. The exposure settings and the border do not decide which recipe matches the current settings (`runtime/recipes.h`).
- **Details.** The core makes a list of the settings that a recipe holds: one item for each setting, with an icon, an English name, and a short value (`runtime/recipe_details.h`). Native settings use the icons of the firmware. While the cursor of ADJ is on a recipe, the core paints a panel on the ADJ canvas at the left of the live view: the groups look, levels, modules, white balance, corrections, and exposure, as icons with short values and only the name of the look as text. The panel paints only when the cursor moves to another row. View in MENU opens the camera information page with the name of the recipe as its title, and the core paints the items in two columns: icon, name, and value. A page holds 14 items; with more, Up and Down turn the pages, and the page number shows at the bottom right.
- **Tiles.** In ADJ, the tile of each recipe is the tile of the Recipes module with the abbreviation of the recipe name below it: the initials of the words and the digits that start a word, at most four characters (`runtime/recipe_abbreviation.h`). The core writes the tiles at run time into a small set of host icons and keeps the tiles of the rows on screen (`runtime/recipe_card.h`).
- **Preview.** In ADJ, a move of the cursor to a recipe shows it in the live view, as on the Film Look page: the look as a live-view-only override, and the native settings written as the native ADJ writes a highlighted value. A copy of the native settings from before the preview gives each capture its current settings and is written back when the cursor leaves without OK (`runtime/recipe_preview.h`).
- **Off.** Both lists start with Off, a fixed recipe that no slot holds: Film Look Off, Standard (Monochrome Standard on GR IV Monochrome) with each level neutral and no native grain, Grain, Bloom, Halation, and the border Off, and Auto white balance without a shift. It keeps the color of Halation, the style of Grain, the corrections, and the exposure settings. It previews, applies with an undo step, and shows its check mark as a recipe does; it has no name, panel, or actions. `grkit_core::recipes::off_recipe` defines it and generates its words for the core.
- **Apply.** Apply checks each value against the tables of the running build first, so a value that the camera does not have changes nothing. It sets the settings of the capabilities and modules that run, writes the native settings by name and label as the native menu does (the build generates those tables from each firmware, `grkit_build::userdata`), and reports what it left out.
- **Site and packages.** The camera makes and edits recipes. The site turns them on and off, adds presets, and writes the recipe file again in full, keeping each recipe that it cannot read. A ZIP package carries a library in `SCRIPT/GRKIT/RECIPES.BIN`; INSTALL adds the recipes of the camera's line that the list does not hold, once for each library.

## Mode dial

The mode dial belongs to the core (`runtime/mode_dial.h`). Its hooks (point `mode.dial`) and the shooting screen install whenever INSTALL lists a module. The modules that load and their Enable do not change this. Mode Dial in GRKit Settings always shows.

- **Positions.** P, Av, Tv, and M, and Sn on GR IV, share one set of GRKit settings, the shared settings, which `GRKIT/STATE.TXT` keeps. Mode Dial has an On or Off row for each of them. Each user mode, U1, U2, or U3, has a value: On with the shared settings (the default), Off, or its snapshot.
- **Switch.** Enable GRKit is absolute. With the switch Off, GRKit does nothing at any position. The dial never changes the switch, and a snapshot does not hold it. Enable at Start sets the switch only at a start.
- **Off by the dial.** Off of a position or of a user mode stops the modules there, as the switch Off does. It is a flag of the session, not the switch. The Enable row of ADJ shows whether GRKit runs. Where the dial turned GRKit off, On in that row turns GRKit on until the dial goes to another position or the camera turns off. Elsewhere, the row sets the switch. The Enable GRKit row of MENU always shows and sets the switch.
- **Snapshot.** Save Current Settings on a user mode asks with Execute or Cancel. Execute opens the keyboard with an automatic name: the recipe that the current settings match, else the Film Look effect, else GRKit. A name is printable ASCII of at most 32 characters. OK on the keyboard does these steps:
  1. It saves the current native settings in the native slot of the user mode, as the native save does. On GR III, the slot is the box that the user mode has. On GR IV, it is USER n.
  2. It gives the slot the name and registers it.
  3. It keeps the current GRKit settings in the user mode, and the user mode gets its snapshot as its value.

  A way out of the keyboard without OK saves nothing. While the firmware loads the settings of the dial position, OK saves nothing. The save applies no recipe and changes no current setting.
- **Content.** A snapshot holds the value of each capability, with the effect by the hash of its ID and its Fn adjustments and Toning, or the kept color of a monochrome effect. It does not hold where the next ADJ opens (`CORE.ADJ` and `CORE.ADJ_MODULE`). By their state file IDs, it holds each saved module setting and the Enable of each module, the `RECIPES` module too. It holds no switch, no ADJ order or options, no Enable at Start, and no value of Mode Dial. A setting that no longer exists is skipped. An effect that is missing selects Film Look Off.
- **Apply.** The core waits for a stable dial position and its native settings. Before applying a user-mode snapshot, the core copies the shared settings. It applies changed values through their setters, so Framing updates the native aspect as its page does. Changes within that snapshot are temporary, and leaving the snapshot restores the shared settings. The firmware loads and restores the native settings itself.
- **Shared persistence.** The App task exports a complete view for `STATE.TXT`, including core settings, all effect adjustments, and module settings. While a user-mode snapshot applies, the export reads dial-owned values from the shared copy and global values from the current settings. The resident loader reads the change counts of the header every two seconds. It requests a view after a count changes, while a save is pending, and once in about a minute, and it saves after two captured revisions agree. Temporary user-mode edits do not change that revision. The export stays frozen until the loader releases it, including after a failed save.
- **Save lifecycle.** Failed saves remain pending. Recipes and user-mode settings keep independent save counters. INSTALL captures the baseline before hooks start, so edits before the resident loop starts remain pending.
- **Memory ordering.** The App task publishes ready after a `dmb ish` barrier. The resident uses `mpause 1` after ready and before release. Each supported firmware passes this positive delay to an RTOS path with `dmb sy`. A zero delay returns early without that barrier. A new firmware port must verify this call path before using the export protocol.
- **Start.** The firmware sends no dial event at power-on, so at a start the core acts once the shooting screen shows.
- **Let go.** A snapshot holds until the next save of its slot, and while the slot is registered and has the name that the core gave it. A hook at the save of the firmware sees each save, also a native save that keeps the name, which the name cannot show. A rename or clear of the slot, or a lost slot, breaks the name: the firmware keeps the slots only at a normal power-off. Then the core forgets the snapshot, and a user mode with the snapshot as its value goes back to On. The core checks the names at each start, when the Mode Dial page opens, and when the dial lands on a user mode. It never writes, clears, or restores a slot by itself. On GR III, two user modes can use one box. A save for one of them makes the other lose its snapshot.
- **Store.** The header holds the snapshots, the value of each user mode with a fingerprint of the name of its slot, and the positions that are Off. The resident loader saves them in `GRKIT/USERMODE.TXT` after they change, with their own change count, and INSTALL restores them. Only the camera writes that file. The recipe file holds no value of the dial.
- **Core settings on a snapshot.** On a user mode with a snapshot, `GRKIT/STATE.TXT` does not save. `GRKIT/USERMODE.TXT` also keeps a copy of Enable GRKit, Enable at Start, Distance Unit, Uncropped RAW, Simplified Info. Battery, Custom Picture, Show Text, Effect Icons in Playback, Battery Percentage, Partial Color Base, and Follow Film, and the core updates it with each change of them, so these changes save on any position. When the copy is present, INSTALL uses it instead of `GRKIT/STATE.TXT` for these eleven settings. Other changes on that user mode, such as the ADJ order, save only after the dial goes to another position.

## Shutdown screen

When the camera turns off, the firmware shows a JPEG of its own for a second, with its text over it. With **Custom Picture** on, the default, a hook gives the firmware the path of `GRKIT/GOODBYE.JPG` in place of its own picture (`runtime/goodbye.h`). The firmware reads and decodes the file as it does its own picture.

- **File.** The firmware reads the file into a buffer of a fixed size, and its decoder takes the size of the frame from the file. A decoder that meets data that ends early or does not decode does not end, and the camera then does not turn off. So the core checks the file: its length, a frame as that of the pictures of the firmware, a baseline JPEG of 720 by 480 pixels with 4:2:0 chroma, and the whole scan, which it decodes to its end marker without the pixels. Without a file that passes, the camera shows its own picture. The check runs once, at the first shooting screen after the start, so a power-off without a usable file does not read the card. When the Wi-Fi service writes or removes the file, it first asks the core to hold the picture: until the next check, a power-off shows the picture of the firmware, so a write that a power loss cuts is never read. After the change, the core checks the file again at once, so the next power-off shows it. A service that cannot change the file leaves the hold until the next start. Another changed file applies at the next start. A power-off before a check checks the file then.
- **Text.** The GoodBye controller draws the shot counts and the firmware version over the picture. With **Show Text** off, hooks at the two functions that show this text hide the views over the picture in their place, over the picture of the firmware too.
- **Tools.** `grkit_core::goodbye` writes the file with its own JPEG encoder, so each platform gives the same bytes. The decoder of the camera shows nothing for data that a strict decoder refuses, so the tests read the data of a picture to its end. The site crops a picture to the ratio of the screen and writes the file to the card, or gives it as a download to copy into the `GRKIT` folder.

## Playback information

In playback of one photo, DISP turns the detailed information on, and the camera turns its two pages. The first page shows the Film Look effect of the photo in the place of its Image Control. With **Effect Icons in Playback** on, the default, the core also shows a row of icons against the right end of the row of the drive mode, a part of the first page that each Image Control leaves free: one for each of Grain, Bloom, Halation, Border, and Date Imprint that was on, from `grkit:State` and the properties of the XMP packet of the photo (`runtime/playback_info.h`). The crop of the photo shows as the crop badge of the live view in the place of the camera's own badge, right of the focal length, which it covers for 35 and 50 mm. Framing shows no icon: the size and the thumbnail of the photo show its ratio. For a photo of interval shooting, whose shot number the camera shows at the right of that row, the row ends before the number, and for interval composite before its time as well; the drive mode comes from the maker note of the photo, and the icons that do not fit are not shown. A photo of a GRKit version without the state, or without GRKit, shows no icons. The App task reads at most two blocks of 4 KB of a photo when the first page shows it for the first time, and keeps the items for that photo; the draw reads no file. With the setting off, nothing reads or draws.

## Wi-Fi service

While the camera's access point is on, `SERVE.BIN` runs on the camera's Linux and serves the GRKit phone app over HTTP. It writes card files through Linux, and it sends each setting change through a mailbox in RAM that the App task of the camera polls. An update over Wi-Fi installs at the next start, after the person confirms it on the camera. See [Wi-Fi service](wifi-service.md).

## Relocation

Some cameras show a supported version but run another build of it. For each firmware address, the runtime stores a window of the build it was made from. INSTALL finds each window in the running image and moves each reference. The search takes seconds on a camera, so INSTALL first checks the addresses that an earlier search found, kept in `GRKIT/RELOC.BIN`. A window that is not found, or found twice, stops INSTALL with status 47 before it changes the firmware.

## Porting

If the code of a new firmware version moved only a little, the existing target runs on it: add the release to `camera.rs`. Otherwise, the version needs a new target in the family of the existing one. `grkit port` drafts it: it finds each address of the existing target in the new build. It cannot find an address whose code changed, and it does not check values that are not addresses.

1. Run `grkit port --target <target> --firmware <its firmware> --to <new firmware> --out <directory>`. If the output gives `"relocatable": true`, add the release to the existing target instead.
2. Make the build header and the target module from the drafts. Resolve each `PORT` comment, and check each value that is not an address.
3. Register the target in `crates/grkit-build/src/target.rs`, `runtime/firmware.h`, and `camera.rs`, then run `GRKIT_UPDATE_GENERATED=1 cargo test -p grkit-core --test generated`.
4. Add the firmware zip to the private firmware backup (`docs/releasing.md`).
5. Run `grkit port` again with `--check <new target>`, then the tests.

## Code areas

Private code uses the existing executable mapping after the RTOS image, below `0x55000000`. GRKit changes no other image bytes except hook sites and the listed instruction patches.

The core components share this area without fixed partitions. The builder places Processing, Menu, and Framing in order, using each component's compiled size. Each component starts on a 256-byte boundary. The first 256 bytes after the tail base remain unused.

```text
RTOS image | page alignment | 256-byte gap | Processing | Menu | Framing | modules | free space
                           ^ tail base                  (each start is aligned)             ^ 0x55000000
```

The aligned end of Framing determines the core span, `TAIL_BYTES`. Modules start immediately after that span. A larger component moves the following components and modules, without changing the module ABI or the executable mapping.

At installation, relocation finds the running image's end and aligns the tail base to 4 KiB. The installer checks that the core and selected modules fit before writing their contents. It publishes code before enabling firmware hooks and keeps the existing cache synchronization.

The builder rejects address overflow, overlapping patches, and changed hook instructions. `build.json` reports each component's address and size. Its `code_memory` section reports the core span and remaining executable capacity before modules load.

The writable script tail, `GRKIT_TAIL_SIZE`, is separate. It holds image scratch buffers, text, and Toning curves in heap memory. Code growth does not change that allocation.

## Testing

- Rust tests pin the formats, the artwork, the generated headers, and the loader scripts.
- Host C tests compile parts of the runtime with a host compiler.
- `grkit module test` runs the host test of a module against a fake core.
- `--ignored` tests build the runtime with an ARM toolchain. See [CONTRIBUTING.md](../CONTRIBUTING.md).
