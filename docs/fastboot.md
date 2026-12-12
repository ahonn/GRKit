# Fast-boot firmware

GRKit does not need this firmware. On the official firmware, GRKit loads from the SD card after the camera's Linux mounts the card, about 8 to 10 seconds after power-on.
The fast-boot firmware is the official firmware with two small changes. With it, SD scripts can run code from the card at power-on, and GRKit loads before Linux mounts the card.

> [!WARNING]
> The fast-boot firmware has been tested on GR III, GR IIIx, GR IIIx HDF, GR IV, GR IV HDF, and GR IV Monochrome cameras.
> To install it, you flash the camera with a firmware file that Ricoh did not make. If an update fails, the camera may not start.

## Changes

The changes are in the RTOS of the official update file. The rest of the firmware does not change.

1. `SYS_buildinfo` gets the identity check of `fastboot/patch/identify.S`.
2. `SYS_memovr` gets the loader of `fastboot/patch/stub.S`.

The official firmware has the two commands, but uses neither. The RTOS code stays read-only, as in the official firmware. The fast-boot firmware of interface 1 also made it writable at all times.

Each release table in `fastboot/releases/` names an official update file, and gives the SHA-256 of that file, of its RTOS, and of the result. The HDF model of a camera runs the same file. GR IV Monochrome runs the official files of GR IV releases, so the same fast-boot firmware runs on it. The factory build of GR IV 30th Anniversary Edition cameras has no fast-boot firmware.

## Script interface

Any SD script can use the two commands. A script gives a script array by its number in the order of `intdim`, where 0 is the first array.

`SYS_buildinfo INDEX` writes four words into array `INDEX`, if the array has at least four words:

| Word | Value |
| --- | --- |
| 0 | `1129202771` (`0x434e4453`) |
| 1 | the interface version, 2 (1 in earlier fast-boot firmware) |
| 2 | the project number: 588 GR III, 609 GR IIIx, 636 GR IV |
| 3 | the firmware version: 210 for 2.10 |

The official command prints the build information and does not change the array.

`SYS_memovr PATH INDEX [call]` reads the card file `PATH` into array `INDEX`. `PATH` is an RTOS path with 8.3 names, such as `C:\SCRIPT\APP\CODE.BIN`.

- The command reads at most the size of the array.
- After the read, it cleans the data cache and invalidates the instruction cache.
- With a fourth argument, it calls the array as ARM code, with r0 = the address of the array, r1 = the bytes read, and r5 = the address of the command arguments. Word 1 at r5 is the address of `PATH`. The code runs in the script task and returns to the script. The task can move to another core during the call.
- Code that writes the RTOS code makes its sections writable for the call, and read-only again before it returns. `runtime/fastboot/head.S` shows how.
- The command does nothing if the index is not that of an array, or if the file is empty, missing, or not read.

> [!CAUTION]
> On the official firmware, `SYS_memovr` is a memory test that overruns a buffer.
> Send `SYS_memovr` only after `SYS_buildinfo` gave word 0 = `1129202771` and an interface version that the script knows.

```text
intdim identity 256
identity[0] = 0
sendln 'SYS_buildinfo 0'
if identity[0] <> 1129202771 goto official
if identity[1] <> 2 goto official
sendln 'SYS_memovr C:\SCRIPT\APP\CODE.BIN 0 call'
:official
```

A later interface has another version in word 1. A script that does not know the version must not use the commands.

## How GRKit uses it

A GRKit package has a fast-boot file and an install file for each release of its camera (`runtime::fastboot` in `grkit-core`). The same package works on the official firmware.

On the fast-boot firmware, the loader script runs SCAN and INSTALL from the fast-boot file at power-on, before Linux mounts the card. The fast path writes no plan or lock file to the card. It keeps the card files of a start in memory, and caches them in one file for the next start. A check covers that cache and the loaded code. So the loader does not use a file that a power loss cut, or code that another program changed.

If the fast path fails, the loader runs SCAN and INSTALL on Linux, as on the official firmware. After a failed fast INSTALL, a marker file turns the fast path off for that code. A new package has other code, so its first start tries the fast path again. A failed rollback stops the loader instead.

`crates/grkit-core/src/runtime/loader.rs` gives the steps of the loader. `runtime/fastboot/` has the RTOS side of the installer and the head.

### BOOT.TXT

When a start does not use the fast-boot files, or stops using them, the loader adds one line to `GRKIT/BOOT.TXT`. A start that installs through them adds no line.

| Line | Meaning |
|---|---|
| `fast-boot off: official firmware` | `SYS_buildinfo` found no fast-boot firmware. |
| `fast-boot off: interface N` | The fast-boot firmware has another interface version. |
| `fast-boot RELEASE off: not in this package` | The package has no fast-boot file for the firmware release. |
| `fast-boot RELEASE off: files missing` | The fast-boot file or its install file is not on the card. |
| `fast-boot RELEASE off: an earlier fast install failed` | An earlier fast INSTALL of this fast-boot file failed, so the start uses Linux. |
| `fast-boot RELEASE scan STATUS, Linux used` | SCAN wrote no plan. |
| `fast-boot RELEASE install STATUS, Linux used` | INSTALL failed. |
| `fast-boot RELEASE install STATUS at ADDRESS count N, Linux used` | Other code wrote into the memory of the fast-boot file after SCAN, so INSTALL did not run. |
| `fast-boot RELEASE install 37 check C value V, Linux used` | INSTALL found no valid plan, or a layout other than the plan. C names the check, and V is its value. |
| `fast plan C W K M T, Linux plan C W K M T` | After a failed fast INSTALL, the Linux SCAN planned other arrays than the fast SCAN. |

STATUS is an installer status (`runtime/install_status.h`), or a status of the fast-boot head (the `FAST_STATUS_*` constants in `crates/grkit-core/src/runtime/fastboot.rs`). The comment of `fast_log_script` in `crates/grkit-core/src/runtime/loader.rs` describes each line.

## Make the fast-boot firmware

A person who does not build GRKit uses the Fast start page of grkit.app (`/fastboot/`) and the [fast start guide](../resources/FASTBOOT.md). The page runs the same code in the browser. The page and the `grkit` command take the official ZIP or its update file of any release that has a release table. The page recommends the latest release of each camera (`LATEST` in `web/src/fastboot.ts`).

1. Download the official firmware of your camera and version from Ricoh.
2. Run `grkit firmware patch` with the official ZIP or the update file in it:

   ```sh
   grkit firmware patch --firmware gr3_v221.zip --out patched/fwdc239b.bin
   ```

   The command refuses any file that is not the official ZIP or update file of a release that has a table. It checks the result against the SHA-256 of the release.
   Expected result: JSON output with the release, such as `gr3-2.21`, and the SHA-256 of the new file.

3. Install the new file as an official update, with the procedure of the camera's manual.

To go back to the official firmware, install the official update file of the same version or of a later version in the same way.

## Add a release

1. Add the release table `fastboot/releases/<camera>-<firmware>.json` and the target header `runtime/fastboot/targets/<camera>-<firmware>.h`. If the table has no result yet, run `grkit firmware patch` with the official file. The error gives the size and the SHA-256 of the new file for `result`.
2. Register the release in `TABLES` in `crates/grkit-firmware/src/lib.rs`.
3. Add the release to `RELEASES` and `LATEST` in `web/src/fastboot.ts`.
4. Run `scripts/check.sh fastboot` and the web tests (`pnpm test` in `web/`).
