# GRKit app

Phone app for iOS and Android that connects to a RICOH GR camera and manages
GRKit on it: updates, Film Looks, recipes, modules and GRKit settings. The app
finds the camera over BLE, joins its Wi-Fi, and talks to the GRKit service on
the camera. Updates use official signed packages. See
[camera connection](docs/connection.md) and [updates](docs/updates.md) for protocol,
cancellation, recovery, and hardware verification.

## Requirements

- Rust 1.99.1 (see `rust-toolchain.toml`)
- NSH CLI 0.6.0 (`nsh --version`)
- Xcode (for iOS simulator packaging)

## Commands

```sh
# Unit + headless UI tests
cargo test

# Format and lint
cargo fmt --check
cargo clippy --all-targets -- -D warnings

# Desktop (macOS), demo mode
GRKIT_DEMO=1 cargo run
# or
cargo run -- --demo
# a release build has demo mode only with the feature
cargo run --release --features demo -- --demo

# iOS simulator
GRKIT_DEMO=1 nsh run --target ios
nsh package --target ios-simulator

# Android APK (needs JAVA_HOME with JDK 17+ and the Android SDK)
python3 android/build.py --install
```

### Demo failures

Force an error path in demo mode:

```sh
GRKIT_DEMO=1 GRKIT_DEMO_FAIL=card_full cargo run
# also: refused | connection_lost
```

### Demo screens (screenshots)

With demo on, jump straight to a design screen (sheet / alert already open).
The ids and what each shows are the screen tables in `src/dev/screens/`, one per tab.

```sh
GRKIT_DEMO=1 GRKIT_DEMO_SCREEN=A5 cargo run
GRKIT_DEMO=1 cargo run -- --demo-screen B3
# or alone (also turns demo on):
cargo run -- --demo-screen C4
```

| Ids | Screens |
|-----|---------|
| A1–A15 | Connect, camera tab, Settings, saved cameras |
| B1–B5, C4, U1–U19 | Software Update and the update sheet |
| H1–H3 | Camera tab while it reads the camera |
| L1–L7, L9–L15, L17–L33 | Film Looks |
| R1–R14 | Recipes |
| M1–M18 | Modules |
| S1–S4, S8–S10 | GRKit Settings, Look unlock, Shutdown Screen picture |
| SH1–SH8, SH10 | Share links: Share buttons, a shared recipe or Film Look, Add from Link |

Unknown ids fall back to the normal demo home.

An id names the same screen here and in the Figma file (page Screens). A
new screen takes the next free number; an id is never reused for another
screen.

### Development camera URL (no Bluetooth)

In a debug build, a build with `--features demo`, or a build started with the
variable set (as below), when demo mode is off and
`GRKIT_CAMERA_URL` is set, Add Camera skips Bluetooth and
Wi-Fi and runs the connect's readiness poll and version read against that base
URL. `GRKIT_RELEASE_BASE` (a local release fixture, `scripts/mock-release.py`)
is read under the same conditions.
Useful on the iOS simulator, which has no Bluetooth:

```sh
# Run a local GRKit HTTP service, then:
GRKIT_CAMERA_URL=http://127.0.0.1:8080 nsh run --target ios-simulator
```

Without the variable, behavior is unchanged. On a build where Bluetooth is
unavailable (simulator Unsupported), the Camera tab still shows A1; Add Camera
shows a Bluetooth unavailable message instead of an endless scan.

### Device build (signing)

`GRKit.xcodeproj` wraps `nsh package --target ios` so Xcode can sign for a device:

```sh
cd app
xcodebuild -project GRKit.xcodeproj -scheme GRKit \
  -destination 'generic/platform=iOS' -allowProvisioningUpdates build
```

The shell script `scripts/xcode-build.sh` is the only build phase. Entitlements
live only in `ios/GRKit.entitlements` (HotspotConfiguration), which Xcode signs
into device builds. `nsh.json` has no `ios.entitlements`: `nsh package` signs
them into the ad hoc simulator build, and the simulator then refuses to launch
the app.

## Layout

- `src/domain/` — camera model, update state machine, request and answer types
- `src/camera_api/` — `CameraApi`, what the store reads and writes: the camera service and the release site
- `src/link/` — `CameraLink`: finding, reaching and letting go of a camera
- `src/records/` — `PhoneRecords`: what the phone keeps about cameras
- `src/store/` — tabs, sheets, the camera session (`session`) and the update flow
- `src/dev/` — demo mode (debug builds and `--features demo`): `FakeCamera`, demo screens
- `src/shell/` — tab bar and nav stacks
- `src/pages/` — the Camera, Looks, Recipes and Settings tabs, Modules, Software Update, share links, sheets
- `src/ui/` — shared chrome
- `src/platform/` — Bluetooth, Wi-Fi and system bridges: iOS (objc2), Android (JNI to `android/src/`), desktop stubs
- `locales/app.yml` — all UI text in the five languages; `android.<key>` replaces `<key>` on Android
- `assets/` — camera line art, confirm screenshots, GR Snap icon
