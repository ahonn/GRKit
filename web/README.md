# GRKit site

The site lets a user select a camera, the modules, and the effects, and preview the effects. The user then gets `GRKit.zip` or writes the package to an SD card. The browser builds the package with `grkit-wasm`. The only server code is the Cloudflare Pages worker (`src/edge.ts`). It sends a visitor of the root page to the page of their language, and `/app/GRKit.apk` to the newest APK.

The site serves its fonts and scripts itself. Photos, firmware files, and LUTs stay in the browser. `scripts/prerender.mjs` lists the pages of each language. It renders the first screen of each page into its HTML, so search engines can read the text without the script.

`pnpm build` writes `THIRD_PARTY_LICENSES.txt` with `scripts/third-party-licenses.mjs`. The script reads the crate licenses from `cargo metadata`, so Cargo must be on `PATH`.

## Develop

You need Node.js, pnpm, the `wasm32-unknown-unknown` Rust target, and the wasm-bindgen CLI at the version that `Cargo.toml` pins. `scripts/build-wasm.sh` checks that version.

1. Install the dependencies: `pnpm install`.
2. Build the browser bindings: `pnpm wasm`. If `wasm-bindgen` is not on `PATH`, set `WASM_BINDGEN` to its path.
3. Make the site data from the repository root. You need the official firmware and the ARM toolchain ([CONTRIBUTING.md](../CONTRIBUTING.md)). Follow the step "Build the runtimes and effects from the official firmware" in `.github/workflows/release.yml`. For each runtime build that `grkit release-plan` lists, the step runs `grkit build`, `grkit site`, and `grkit effects publish`. Each build that `grkit build --help` lists needs its site data. Without it, the page cannot make a package for that firmware.

   The step "Build the installation guides" of the same workflow makes the guides.
4. Start the development server: `pnpm dev`. The server reads the site data from `../dist/site-data`. To use another directory, set `GRKIT_SITE_DATA`.

The site data must come from the current source. If the runtime templates change, the page rejects an older runtime with "Runtime scripts differ from the production templates".

To add Plausible analytics to a build, set `PLAUSIBLE_HOST` to the Plausible origin. The release reads the repository variable `PLAUSIBLE_HOST`.

## Check

```sh
pnpm typecheck
pnpm test
pnpm build
```

## Preview

The page decodes a DNG with LibRaw in the browser and applies the preview tables of `grkit effects publish` (`src/preview/`). Photos are not uploaded. The previews are approximations. The effects are fitted to the GR III, and the color processing of LibRaw differs from the camera.

## Fast start

The Fast start page makes the fast-boot firmware (`docs/fastboot.md`) from an official firmware update file that the user selects. `patchFirmware` of `grkit-wasm` refuses any other file and checks the result. The file is not uploaded.

## LUT import

The import dialog fits a LUT or an editor preset into an effect in the browser. It uses the fit of `grkit effects import` ([Import a LUT](../effects/README.md#import-a-lut)). The browser keeps the imported effects in IndexedDB (`src/import/store.ts`). This store is a convenience of one browser. Without it, the page works as before.

## SD card

In a browser with the File System Access API, the page writes the package to an SD card. Other browsers download `GRKit.zip`. `src/card.ts` reads the card, plans the changes, and writes them. `src/card.test.ts` checks it against an in-memory card that behaves like a FAT card on macOS.

The card code keeps these guarantees:

- Nothing on the card changes before the user confirms the listed changes.
- A write changes only the files that differ. It writes the files that start GRKit last, and it reads back each file.
- The page never writes to `GRKIT/MODULES`, because a file there replaces a newer package module.
- The page does not create the effect library `GRKIT/EFFECTS`. SCAN migrates the effects of GRKit 1.2 only when SCAN creates the library.
- The GRKit 1.2 folder `SCRIPT/PLUGINS` stays until GRKit 1.3 has started on the card and moved its effects.
- Uninstall deletes only the files of GRKit. Other files in `SCRIPT` stay.

## Default sample

The default image is "Sakiko buys a delicious soup at Kitchen Grizzly" by MIKI Yoshihito, a GR IIIx JPEG under CC BY 2.0. `public/samples/kitchen-grizzly.json` records its source, license, and hashes. `THIRD_PARTY_LICENSES.txt` and the landing page credit the photo.

To make `public/samples/kitchen-grizzly.grlinear` again:

1. Download the JPEG from the source URL in `public/samples/kitchen-grizzly.json` to a directory outside the repository.
2. Get `effects/gr3-2.10/preview/standard.lut` from the site data, for example from the site archive of a release.
3. From `web/`, run `node scripts/build-sample.mjs /path/to/photo.jpg /path/to/standard.lut`. The script checks the SHA-256 of the JPEG first.
4. Run `pnpm test`. The sample test checks the hash, the attribution, the dimensions, and the pixel format.
