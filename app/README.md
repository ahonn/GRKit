# GRKit app

The GRKit app is a phone app for iOS and Android. It connects to a RICOH GR
camera and manages GRKit on it: updates, Film Looks, recipes, modules, and
GRKit settings. The app finds the camera over BLE, joins its Wi-Fi, and talks
to the GRKit service on the camera. Updates use official signed packages. See
[camera connection](docs/connection.md) and [updates](docs/updates.md).

## Requirements

- Rust at the version of `rust-toolchain.toml`
- NSH CLI at the version of the `nsh-*` crates in `Cargo.toml` (`nsh --version`)
- Xcode, for iOS
- For Android: `JAVA_HOME` with a JDK 17 or later, and the Android SDK

## Commands

```sh
# Unit and headless UI tests, format, and lint
cargo test
cargo fmt --check
cargo clippy --all-targets -- -D warnings

# Desktop (macOS), demo mode
GRKIT_DEMO=1 cargo run
# a release build has demo mode only with the feature
cargo run --release --features demo -- --demo

# iOS simulator
GRKIT_DEMO=1 nsh run --target ios
nsh package --target ios-simulator

# Android APK
python3 android/build.py --install
```

`src/dev/mod.rs` lists the development variables, such as forced demo
failures and the camera URL.

## Demo screens

With demo mode on, `GRKIT_DEMO_SCREEN=<id>` or `--demo-screen <id>` opens a
design screen. The screen tables in `src/dev/screens/` give each id and what
the screen shows.

An id names the same screen here and in the Figma file (page Screens). A new
screen takes the next free number. Never use an id again for another screen.

## Development camera URL

The iOS simulator has no Bluetooth. In a development build, set
`GRKIT_CAMERA_URL` to the base URL of a GRKit HTTP service. Add Camera then
skips Bluetooth and Wi-Fi:

```sh
GRKIT_CAMERA_URL=http://127.0.0.1:8080 nsh run --target ios-simulator
```

## Device build (signing)

`GRKit.xcodeproj` wraps `nsh package --target ios`, so Xcode can sign for a
device:

```sh
cd app
xcodebuild -project GRKit.xcodeproj -scheme GRKit \
  -destination 'generic/platform=iOS' -allowProvisioningUpdates build
```

Keep the entitlements only in `ios/GRKit.entitlements`. Do not add
`ios.entitlements` to `nsh.json`. If you add it, `nsh package` signs the
entitlements into the ad hoc simulator build, and the simulator then refuses
to launch the app.

## Layout

The module comment at the top of each `src/` directory describes its part.
`locales/app.yml` holds all UI text. A key `android.<key>` replaces `<key>`
on Android.
