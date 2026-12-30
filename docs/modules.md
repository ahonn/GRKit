# Writing a module

A module adds one feature to GRKit. It is one file, `<ID>.GRM`, that runs on each supported camera.
This guide shows how to write, test, build, and install a module. [module-reference.md](module-reference.md) gives the contracts and rules.

The official modules in `modules/` are complete examples. The first line of each `modules/*/module.toml` says what the module does.

## Prerequisites

- Rust 1.99 or later, to build the `grkit` command.
- Clang with ARM support. Apple Clang works. The build does not need an ARM libc or sysroot.
- LLD. The command uses `ld.lld` on PATH, or else the LLD of the Rust toolchain.
- A host C compiler as `cc`, for the host tests.

Install the command, then check the ARM toolchain:

```sh
cargo install --path crates/grkit-cli --locked
grkit doctor
```

If you give `--lld` or `--clang` to `grkit doctor`, give the same option to `grkit module build`.

## Create a module folder

A module ID has 1 to 8 characters: `A`-`Z`, `0`-`9`, or `_`. The ID is also the file name. Select an ID that no other module on the card has.

```sh
grkit module new --id HELLO --out hello
```

The new folder holds a working module. It has the manifest `module.toml`, the C source `module.c`, its test `test.c`, the page text in each menu language, and two tiles. Change it one part at a time, and run the test after each change.

## Describe the module

`module.toml` tells the build what the module gives the core. This is the manifest that `grkit module new` writes, without its comments:

```toml
id = "HELLO"
version = 1
order = 100
sources = ["module.c"]
tiles = ["tiles/0-module.png", "tiles/1-on.png"]

[[settings]]
key = "MODE"
values = 2
saved = true

[page]
setting = "MODE"
off_row = true

[[layers]]
paint = "module_paint"
setting = "MODE"
order = 20
follow_disp = true
```

- `order`: the default place in ADJ and in MENU. A smaller order comes first.
- `[[settings]]`: the setting `HELLO.MODE` has 2 values, 0 Off and 1 On. The state file keeps it (`saved`).
- `[page]`: a choice page of `MODE` in ADJ and in MENU, with one row for each value. Row 0 shows the Off icon of the core (`off_row`).
- `[[layers]]`: the core calls `module_paint` for each draw of the live view while `MODE` is not 0. The layer hides while DISP hides the native information (`follow_disp`).

A module can also use a setting of another module or a capability of the core, such as `uses = ["CORE.ASPECT"]`. A plane filter (`[[filters]]`) changes each recorded picture, as `modules/date` does. The `*Spec` structs in `crates/grkit-build/src/module.rs` give each key. [module.toml](module-reference.md#moduletoml) gives the rules that connect the keys.

## Add a viewfinder status icon

An indicator declares a status icon and its visibility. The core draws it. For example, take a module with a setting `BLOOM` of 5 values: 0 Off, then four strengths. Tiles 11 to 14 show the strengths. This indicator shows the tile of the strength, and hides while `BLOOM` is Off:

```toml
[[indicators]]
id = "bloom"
placement = "status_row"
enabled = { setting = "BLOOM", not_equals = 0 }
icon = { setting = "BLOOM", first_tile = 10 }
```

Use `status_row` for an additional icon. Use `native_slot` with `slot = "image_control"` to provide the native still-viewfinder icon, as `modules/film-look` does. A module does not need an indicator if its effect already shows its state, as the lines of Guides do. Status-row icons follow the [icon guidelines](icon-guidelines.md). [indicators](module-reference.md#indicators) gives where and when the core shows them.

## Write the text and the tiles

A page has one text file for each menu language in `text/`. This is `text/en.toml` of the new module:

```toml
title = "HELLO"
rows = ["Off", "On"]
```

`text/en.toml` is necessary. A menu language without a file shows the English text.

The tiles are 40 x 40 PNG files. Tile n shows value n of the page setting. Tile 0 is also the module tile.

## Write the C code

A module source includes only `grkit.h`, the module SDK in `runtime/sdk/`, and the generated `grkit_module.h`. `grkit_module.h` defines a handle for each setting: `SETTING_<KEY>`, and `USED_<MODULE>_<KEY>` for each used setting.

```c
#include "grkit.h"
#include "grkit_module.h"

/* A layer: called for each draw of the live view with the value of its setting. */
void hello_paint(const Surface *s, u32 value);
/* A plane filter: called for each recorded picture with the value of its setting. */
void hello_apply(PictureSet *set, u32 value);
```

The core does not call a layer or a filter while the value of its setting is 0. Read other settings with `setting_get(SETTING_<KEY>)` each time that you use them.

Follow the [code rules](module-reference.md#code-rules). The build stops with a message for each rule that the module breaks.

A module has no init function. To run code when GRKit is ready or when a setting changes, add an event handler:

```toml
[events]
handle = "hello_event"
on = ["system_ready", "setting_changed"]
```

The handler runs in the App task, so it can start a timer and show a message box. See [Services](module-reference.md#services), [events](module-reference.md#events), and [UI](module-reference.md#ui).

## Test the module on the computer

`grkit module test` compiles the module with the host compiler. It runs `test.c` against a harness that stands in for the core. `runtime/sdk/grkit_test.h` declares the harness.

```sh
grkit module test --dir hello
```

`grkit_test_surface` gives a surface for a layer, and `grkit_test_picture` gives a recorded picture for a filter:

```c
PictureSet set = grkit_test_picture(480, 320);
hello_apply(&set, 1);
grkit_test_picture_check();
```

`grkit_test_picture_check` fails if the filter wrote a byte that no picture owns. A test also sets what the services give, such as `grkit_test_shot` and `grkit_test_camera`.

The command prints `"test": "passed"`, or the failed assertion and exit status 1. A module without C sources has no test, and the command checks only the manifest and the text. A host test checks the logic and the pixels. It does not check the behavior on a camera.

## Build the module file

```sh
grkit module build --dir hello --out HELLO.GRM
```

The output file and the objects folder (`HELLO.objects`) must not exist. The build stops with a message for each rule that the module breaks, for example:

```text
grkit: The module uses __aeabi_uidiv, which the core does not export (runtime/sdk/grkit.h)
```

The result gives two values to check:

- `abi`: the lowest ABI that the module needs. A camera with an older GRKit does not load the module. See [Compatibility](module-reference.md#compatibility).
- `stack`: the largest stack that a call of the module uses, and the functions of that call.

The installer loads a file only if its name is `<ID>.GRM`.

## Install the module on a card

The card must already hold a GRKit package for the camera.

1. Copy `HELLO.GRM` into `GRKIT/MODULES` on the card.
2. Power on the camera, and wait until ADJ shows the GRK entry.
3. Power off the camera, and open `GRKIT/REPORT.TXT` on the computer.

The report gives one line for each module file. A module that did not load has an error number and the reason, for example:

```text
HELLO.GRM (GRKIT\MODULES)  not loaded: error 55, it uses a setting that no module has: GUIDES.STYLE
```

[Report errors](module-reference.md#report-errors) tells where the error numbers are defined. To turn a module off or move its page, use its row and ADJ Order in the GRKit section of MENU. To remove a module, delete its file.

GRKit loads up to 16 modules. MENU shows as many of them as fit in its tab. The others are on the **More Modules** page at the end of the GRKit section. **Not Loaded** on that page gives the number of module files that did not fit in the 16 places.

## If the camera stops at power-on

Turn the module off with its **Enable** row in the GRKit section of MENU. If the camera stops before MENU opens, put an empty file `GRKIT/SAFE` on the card. Then no module loads. Remove the module, then delete `GRKIT/SAFE`. See [Report and safe mode](architecture.md#report-and-safe-mode).

## Write a log on the camera

`debug_log` writes a line with a text and a number:

```c
debug_log("strength", (s32)value);
```

1. Put an empty file `GRKIT/PROFILE.TXT` on the card.
2. Power on the camera, and do what you want to test.
3. Wait 10 seconds, then power off the camera.
4. Open `GRKIT/PROFILE.LOG`. Each line of a module starts with `log` and the module ID.
5. Delete `GRKIT/PROFILE.TXT` to stop the log.

Without the file, `debug_log` returns at once. The core keeps the last 32 lines until it writes them. Log a change, not each frame.

## Measure the CPU use on the camera

1. Put an empty file `GRKIT/PROFILE` on the card.
2. Power on the camera, and do what you want to measure, such as keeping the live view open or taking photos.
3. Power off the camera, and open `GRKIT/PROFILE.LOG`. Delete `GRKIT/PROFILE` to stop the profile.

Every 10 seconds, the file gets a period line with the number of live-view frames. Then it gets a line for each point that ran:

```text
period <number> frames <live-view frames>
<point> <calls> <cycles> <cycles of the largest call>
<MODULE> <paint|filter|call> <calls> <cycles> <cycles of the largest call>
```

`PROFILE_POINTS` in `crates/grkit-core/src/abi/mod.rs` lists the core points. `frame.paint` includes the module layers, and `picture.encode` includes the plane filters. On GR III, `picture.grain` measures the grain noise of a GRKit shot in microseconds, not in cycles.

The profile counts each module. It does not count the Image Control processing of each frame. It writes the card every 10 seconds, so do not use it to measure battery life.
