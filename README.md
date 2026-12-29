# GRKit

English | [简体中文](README.zh-Hans.md) | [繁體中文](README.zh-Hant.md) | [日本語](README.ja.md) | [한국어](README.ko.md) | [Español](README.es.md) | [ไทย](README.th.md)

[![Tests](https://github.com/ahonn/grkit/actions/workflows/tests.yml/badge.svg)](https://github.com/ahonn/grkit/actions/workflows/tests.yml)
[![License: AGPL-3.0](https://img.shields.io/badge/license-AGPL--3.0-blue.svg)](LICENSE)

GRKit adds film looks, XPan and other crops, date stamps, glow, and grain to RICOH GR III, GR IIIx, and GR IV. It runs from the SD card and never writes to the firmware. Take the card out and the camera is back to stock.

[Install](https://grkit.app/install/) · [Docs](https://grkit.app/docs/) · [Phone app](https://grkit.app/app/) · [Report a problem](https://tally.so/r/Z9jRgB)

<p>
  <img src="https://github.com/ahonn/grkit/raw/main/resources/images/grkit-root.jpg" alt="The GRKit page in the ADJ menu" width="49%">
  <img src="https://github.com/ahonn/grkit/raw/main/resources/images/grkit-menu.jpg" alt="The GRKit section in the Customize tab of MENU" width="49%">
</p>

Photo: [MIKI Yoshihito](https://www.flickr.com/photos/mujitra/53311001084/), [CC BY 2.0](https://creativecommons.org/licenses/by/2.0/).

## Features

- **Film Look**: film looks such as Portra 400 and Tri-X 400 with a live preview, plus your own LUTs and Lightroom presets ([sources](effects/NOTICE.md)).
- **Framing**: XPan, 2.35:1, 16:9, 4:3, 5:4, 7:6, 1:1, or 3:4 photos, or frame lines only.
- **Crop**: 35, 40, 50, or 70 mm crops (50 to 100 mm on GR IIIx).
- **Guides**: thirds, center, golden ratio, diagonals, golden spiral, or dynamic symmetry.
- **Date Imprint**: the date on the photo in classic, GR1s dot-matrix, or GR II style.
- **Glow**: bloom and film halation around bright lights, and softer fine detail.
- **Border**: a thin, wide, or instant-style white or black border around the full photo.
- **Grain**: film grain in four strengths and four sizes, in the camera's own style or a film style, with optional dust and scratches.
- **Flash**: flash compensation, flash exposure by distance, and a darker background for a flash on the hot shoe.
- **Wireless Transfer**: sends the photos that you reserve on the camera to a computer, with [LocalSend](https://localsend.org) over your home Wi-Fi or with AirDrop to a Mac.
- **Recipes**: save a look with its camera settings as a recipe, or add one from [grkit.app](https://grkit.app), and switch to it in one step.

## Supported cameras

| Camera | Tested on a camera | Supported |
| --- | --- | --- |
| GR III, GR III HDF | 2.10, 2.20 | 2.21 |
| GR IIIx, GR IIIx HDF | 1.60, 1.70 | 1.71 |
| GR IV, GR IV HDF | 1.11, 1.20 | 1.21 |
| GR IV Monochrome | 1.00 | 1.10, 1.11 |

On GR IV Monochrome, Film Look lists only the black-and-white looks. Other models and firmware versions aren't supported. If GRKit doesn't load on a supported camera, see the [firmware dump guide](resources/DUMP.md).

## Install

> [!WARNING]
> GRKit is experimental. Use it at your own risk.
> Installing it turns on the camera's SD script setting, which stays on until you turn it off. If GRKit fails, the camera can hang at startup, so read the [recovery guide](resources/RECOVERY.md) first.

Pick your camera, modules, and effects on [grkit.app](https://grkit.app), then either:

- **Write to the SD card** from Chrome or Edge on a computer. The site can also update or uninstall GRKit and add or remove modules and effects.
- **Download GRKit.zip** and follow the PDF guide inside it ([GR III and GR IIIx](resources/INSTALLATION.md), [GR IV](resources/INSTALLATION-GR4.md)).

The first time only, hold MENU while you turn the camera on. To update from a ZIP, replace the `SCRIPT` folder on the card. Your settings stay in `GRKIT`. Formatting the card removes GRKit, so copy `GRKIT` to a computer first.

## Use

Press the ADJ lever while shooting and pick the sixth item, GRK. GRKit takes about 8 to 10 seconds to load after power-on, and longer on GR IV or on the first start after an install or update. Until then, the camera uses its own settings. All the settings are in the GRKit section at the end of the Customize tab in MENU.

**Fast start:** with the optional [fast-boot firmware](resources/FASTBOOT.md), the same GRKit package loads soon after power-on. You make it on the [Fast start page](https://grkit.app/fastboot/) of grkit.app from the official Ricoh firmware and install it as a firmware update. GRKit itself never writes to the firmware.

## Phone app

The GRKit app for iPhone ([App Store](https://apps.apple.com/app/id6839017720)) and Android ([Google Play](https://play.google.com/store/apps/details?id=studio.techflow.grkit.android)) updates GRKit, manages film looks, recipes, and modules, and changes the settings over the camera's Wi-Fi. It can't do the first install, so put GRKit on the card first.

## Help

- **GRK doesn't show up**: follow [these steps](https://grkit.app/docs/grk-not-showing/).
- **Still stuck, or have a question**: use the [support form](https://tally.so/r/Z9jRgB).
- **Tried GRKit on your camera**: send a [device report](https://github.com/ahonn/grkit/issues/new?template=device-report.yml) whether it worked or not, especially for firmware that hasn't been tested on a camera yet. Attach `GRKIT/REPORT.TXT`, `GRKIT/BOOT.TXT`, and `SCRIPT/GRKIT/INSTALL.ERR` (if it exists).
- **Want a feature**: suggest it or vote on the [feedback board](https://grkit.userjot.com).

## Development

To build GRKit from source or send a change, see [CONTRIBUTING.md](CONTRIBUTING.md).

- [Architecture](docs/architecture.md)
- [Writing a module](docs/modules.md) and the [module reference](docs/module-reference.md)
- [Fast-boot firmware](docs/fastboot.md): the script interface for SD scripts
- [Wi-Fi service](docs/wifi-service.md)
- [Release process](docs/releasing.md)
- [Effects](effects/README.md)
- [Web site](web/README.md)

If you like GRKit, you can [buy me a coffee](https://buymeacoffee.com/yuexunjiang).

## License

The code is under the [GNU Affero General Public License v3.0](LICENSE) (AGPL-3.0-only). If you distribute a modified version, or offer it to others over a network, you must publish its source under the same license. Each package includes `LICENSES.md` with the licenses of its files.

- The effects are under CC BY-SA 4.0 or MIT. See [effects/NOTICE.md](effects/NOTICE.md).
- The menu and live view text uses [Roboto Condensed](https://github.com/googlefonts/roboto-classic) under the [SIL Open Font License 1.1](crates/grkit-core/assets/RobotoCondensed-LICENSE.txt).
- The effect fitting is ported from [gr3-film-mods](https://github.com/idontknownihil/gr3-film-mods) under the [MIT License](crates/grkit-core/GR3_FILM_MODS_LICENSE.txt).
- The film grain follows the grain model of [spektrafilm](https://github.com/andreavolpato/spektrafilm).

RICOH and GR are trademarks of Ricoh Company, Ltd. Film names are trademarks of their respective owners. GRKit is an independent project and is not affiliated with Ricoh or any film manufacturer. The GRKit name, logo, and app icon are not licensed under the AGPL. Do not use them for your own version or app.
