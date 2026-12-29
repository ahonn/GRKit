# Contributing

## Set up

- The Rust toolchain that `rust-toolchain.toml` pins. Use the checked-in `Cargo.lock`.
- Clang and LLD with ARM support for runtime builds. No ARM libc or sysroot is necessary. Effect builds and package verification need no ARM compiler.
- The official Ricoh firmware file of each target that you build. `grkit build --help` lists the targets. The build accepts only the official file of the target.

If a compiler is not on `PATH`, pass `--clang` or `--lld`. `grkit doctor` checks the toolchain.
The reference toolchain is Apple Clang 21.0.0 with LLD 21.1.8. Other versions can change instructions or code sizes.

## Build packages

These commands build a GR III package from the official firmware file:

```sh
cargo install --path crates/grkit-cli --locked
grkit effects build --source effects --out build/effects
grkit build --target gr3-2.10 --firmware firmware/fwdc239b.bin --out build/runtime
for module in modules/*/; do grkit module build --dir "$module" --out "build/modules/$(basename "$module").GRM"; done
sh .github/scripts/install-guide-tools.sh build/guide-tools
sh .github/scripts/build-guides.sh grkit build/guide-tools build/guides
grkit package --single-build --build build/runtime --effects build/effects $(for m in build/modules/*.GRM; do printf -- '--module %s ' "$m"; done) \
  --guide build/guides/gr3/en.pdf --out dist/GRKit.zip
grkit verify --single-build dist/GRKit.zip
```

For other packages:

- Builds: a package holds the runtime of each firmware build of its camera, in release order. `grkit cameras` lists them. Give one `--build` for each. To package one build only, add `--single-build`. That package installs only on that firmware.
- GR IIIx: package with `--camera gr3x` and `--guide build/guides/gr3x/en.pdf`. The runtime is the same as for GR III.
- HDF models: package for the base camera, for example `--camera gr3` for GR III HDF.
- GR IV: build the GR IV targets from their `fwdc248b.bin`, then package with `--camera gr4` and `--guide build/guides/gr4/en.pdf`.
- GR IV Monochrome: package as for GR IV. On that camera, Film Look lists only the monochrome effects.
- Fewer modules: give `--module` only for the modules to install. Effects need the Film Look module.
- Guide language: add `--language zh-Hans`, `zh-Hant`, `ja`, `ko`, or `es`, and give the guide in that language, for example `build/guides/gr3/zh-Hans.pdf`.

## Test

Run `scripts/check.sh`. It has these modes:

- `scripts/check.sh`: the Rust and web checks. It adds the ARM builds and the firmware tests when their variables are set.
- `scripts/check.sh stack`: the two Date Imprint stack-budget tests.
- `scripts/check.sh sanitize`: the native tests with the address and undefined-behavior sanitizers. It uses `clang`, or the compiler that `GRKIT_SANITIZER_CC` names.
- `scripts/check.sh fastboot`: the fast-boot code tests.

The header of `scripts/check.sh` lists the variables: the toolchain, the firmware files, and the optional RTOS capture.
CI runs the same modes. CI also runs `cargo deny` against `deny.toml`.

CI builds the ARM code with LLVM 21 on Ubuntu. Code sizes depend on the LLVM version. With another version, a component can exceed its reserved region.

Host C tests compile parts of the runtime with a host C compiler. If no host compiler is available, the tests are skipped. `GRKIT_REQUIRE_NATIVE_TESTS=1` makes them fail instead.
The NEON parity tests run under `qemu-arm`. `GRKIT_QEMU_ARM` names another program.

To port a target to a new firmware build, see [Porting](docs/architecture.md#porting).

For the web site, see [web/README.md](web/README.md).

## Rules

- Put target addresses in the target definition or its native adapter. Check the hook bytes before you patch them.
- Do not edit `runtime/abi.h`, `runtime/native.h`, or `web/src/generated/`. Change the layout tables in `crates/grkit-core/src/abi/`, the capabilities in `crates/grkit-core/src/capabilities.rs`, or the official modules in `crates/grkit-core/src/modules.rs`. Then run `GRKIT_UPDATE_GENERATED=1 cargo test -p grkit-core --test generated`.
- To add a module, follow [Writing a module](docs/modules.md). [docs/module-reference.md](docs/module-reference.md) gives the contracts and rules, and where the code defines the keys, services, and limits.
- Keep firmware details in the core. A module includes only its local headers, `runtime/sdk/grkit.h`, and the generated `grkit_module.h`. If a module needs a firmware function, add a core service: an export of `grkit_core::grm::EXPORTS`, or a capability.
- Give each new hook a site in each target of its family (`crates/grkit-build/src/target/<family>.rs`). The build fails if a target has no site.
- Keep processing records valid while camera tasks use them.
- Do not change persistent native camera settings.
- Add focused tests for new behavior. Keep GRF bytes unchanged in compatible refactors.
- Host tests and builds do not verify device behavior. State in the pull request what you tested on a camera.
- Changes to cache synchronization or camera task lifetimes need a camera test.
- Use conventional commits.
- Add a change file in `.changeset/` only for a change that a user can notice. Use `default` for a change on the camera, and `app` for a change in the phone app. Changes to the site, the docs, CI, or the packaging get no change file. [docs/releasing.md](docs/releasing.md#record-a-change) gives the format.
- Keep firmware, build outputs, archives, and local paths out of Git.
- Keep third-party notices. Review each new effect input and its license.
- Change each language version of a document in `resources/` together. Keep the headings and the steps in the same order. The installation guides use only the Markdown that `grkit guides` converts to Typst: headings, paragraphs, lists, images, strong text, code spans, and links. To check the PDFs, build them as the `guides` job of `.github/workflows/tests.yml` does.

## License of contributions

- A code contribution is licensed under the GNU Affero General Public License v3.0 (AGPL-3.0-only). By submitting it, you also agree that the project owner, Yuexun Jiang, may distribute it under other terms, including through app stores.
- An effect contribution uses the license that its source requires. A fit of a spektrafilm LUT uses CC BY-SA 4.0. A fit of a Spectral Film LUT uses the MIT License.
- For a new effect source, add its attribution and license to `effects/NOTICE.md`. Add its license text and its changes to `effects/sources/`.
- Do not contribute an effect if its source license does not permit redistribution of derived data.

Maintainers release GRKit as [docs/releasing.md](docs/releasing.md) describes.
