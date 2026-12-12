# Architecture

GRKit adds features to Ricoh GR cameras and changes no firmware on the camera.
A package on the SD card installs private code into RAM at each power-on.
Hooks connect that code to the running RTOS.
This document gives the design intent and the rules that contributors must follow.
The code and its comments hold the addresses, formats, and limits.

## Overview

GRKit runs in three places:

- The Rust tools run on the developer computer, and through WebAssembly in the browser. `Cargo.toml` lists the workspace members.
- The installer runs in the camera's Linux. On the official firmware, only Linux can write the RTOS code region. On the optional [fast-boot firmware](fastboot.md), the installer runs in the RTOS.
- The hooks, the core, and the modules run in the camera's RTOS.

The [Wi-Fi service](wifi-service.md) runs on the camera's Linux and serves the phone app.

## Targets

A target is one firmware build. A family is the set of targets of one camera line, and it shares the hooks and the runtime code. Each build of a family must define each hook and each definition of the family. So a change for one build fails until it reaches each build. `crates/grkit-build/src/target.rs` lists the targets, and `crates/grkit-core/src/camera.rs` maps each firmware release to its target.

## Modules

The core is per target. It owns each firmware hook, the state of each capability, and each hot path. A module is one file that runs on each camera. A module reaches the firmware only through the core: a core service or a `CORE.*` capability. If a module needs a firmware function, add a core service. Do not give the module an address.

The hooks read the state of a capability from a header word. So no module code runs in a hot path. INSTALL applies the firmware changes of a capability only when a loaded module uses it (`crates/grkit-core/src/capabilities.rs`).

[Writing a module](modules.md) is the guide for module authors. [The module reference](module-reference.md) gives the contracts and rules.

## Installation

INSTALL must leave an unexpected firmware unchanged. It checks that each address resolves in the running image and that each hook site holds its stock instruction. If a check fails, it changes nothing. It publishes the private code before it enables a hook, and it installs the hooks last. It installs only the extension points that the loaded modules need. See `runtime/installer.c`.

The camera's file systems do not rename or delete files reliably. So the installer never renames or deletes a file in the data folder. The resident loader in the RTOS writes the state files. Linux does not write them, because the camera can write photos at the same time.

### Card layout

A package holds only the package folder `SCRIPT/GRKIT` and the startup script. An update over Wi-Fi is in a folder of its own, and the startup script selects the folder that a start runs ([wifi-service.md](wifi-service.md)). The data folder at the card root holds user data, and no package holds it. So a copy of a new package, by replace or by merge, keeps the user data. A package copies its effects and recipes into the user library once, so an item that a person deleted stays deleted. `crates/grkit-core/src/card.rs` names each folder and file.

### Report and safe mode

The installer writes a report of each start to the data folder (`runtime/install_report.h`).

Safe mode loads no module, so a person can turn off a module that stops the camera. Safe mode starts only when a person adds its file. It does not start by itself, because a count of unfinished starts also counts each quick power-off. [Writing a module](modules.md) gives the steps.

## Relocation

Some cameras show a supported firmware version but run another build of it. For each firmware address, the runtime stores a window of the build that it was made from. INSTALL finds each window in the running image and moves each reference. The search takes seconds on a camera, so INSTALL keeps the found addresses on the card for the next start.

A symbol can fail to resolve. If only optional extension points use the symbol, INSTALL drops those points and installs the rest. If the core needs the symbol, INSTALL stops before it changes the firmware. See `relocate` in `runtime/installer.c`.

## Porting

If the code of a new firmware version moved only a little, the existing target runs on it. Otherwise, the version needs a new target in the family of the existing one. `grkit port` drafts the new target. It finds only the addresses whose code did not change. It does not check values that are not addresses.

1. Run `grkit port --target <target> --firmware <its firmware> --to <new firmware> --out <directory>`. For a build that Ricoh does not publish, give the RTOS image of a dump with `--to-rtos` instead of `--to`.
2. If the output gives `"relocatable": true`, add the release to `crates/grkit-core/src/camera.rs` and stop.
3. Make the build header and the target module from the drafts. Resolve each `PORT` comment. Check each value that is not an address.
4. Register the target in `crates/grkit-build/src/target.rs`, `runtime/firmware.h`, and `crates/grkit-core/src/camera.rs`. Then run `GRKIT_UPDATE_GENERATED=1 cargo test -p grkit-core --test generated`.
5. Check the script pause of the new firmware. The state export relies on a full memory barrier in the RTOS path of a pause with a positive delay. See `runtime/persist.h` and `state_script` in `crates/grkit-core/src/runtime/loader.rs`.
6. Add the firmware zip to the private firmware backup ([releasing.md](releasing.md)).
7. Run `grkit port` again with `--check <new target>`. Then run the tests.

## Firmware constraints

These facts of the firmware constrain the design. The code cannot show them.

- A recorded picture keeps the settings of its own shot, so continuous shooting is correct. The live view and the DNG files get no grain. When Framing crops a shot, the DNG stays at the native ratio, and only its default crop tags change (`runtime/picture.c`).
- The firmware keeps the native user-mode slots only at a normal power-off. On GR III, two user modes can share one slot. The firmware sends no dial event at power-on. So the core never writes, clears, or restores a slot. It drops a snapshot when the name of its slot changes (`runtime/mode_dial.h`).
- The firmware JPEG decoder does not return on data that ends early or does not decode, and the camera then does not turn off. So the core checks the shutdown picture fully before it uses it. While the Wi-Fi service changes the file, the core keeps the firmware picture (`runtime/goodbye.h`).

## Settings rules

- Enable GRKit is absolute. The mode dial never changes it, and no snapshot holds it. When the dial turns GRKit off, that is a flag of the session (`runtime/mode_dial.h`).
- A recipe holds each picture setting, so it gives the same picture after any other recipe. Apply checks each value against the tables of the running build first, and reports what it left out (`runtime/recipes.h`).
- Playback reads a small part of a photo once, in the App task. A draw never reads a file (`runtime/playback_info.h`).

## Testing

[CONTRIBUTING.md](../CONTRIBUTING.md) gives the test commands and the ARM toolchain setup.
