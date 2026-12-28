# Licenses

This file gives the licenses of the files in this package.

## GRKit

The files in `SD_ROOT/` are GRKit software, except the effect files. GRKit is licensed under the GNU Affero General Public License v3.0 (AGPL-3.0-only). The license text is in "GRKit license" below.

Each `CORE.BIN` file (`CORE1.BIN` and on, in a package for several firmware builds) also contains some bytes of the official RICOH firmware. GRKit uses them to identify the firmware before it changes the camera memory. These bytes are not GRKit software, and the GRKit license does not apply to them.

The text in the menu icons and in the live view uses the [Roboto Condensed](https://github.com/googlefonts/roboto-classic) typeface, which is licensed under the SIL Open Font License 1.1. GRKit uses its Light, Bold, and Black weights, with only the ASCII characters.

The film covers in the GRKit app use the outlines of the ASCII characters of [IBM Plex Sans Condensed](https://github.com/IBM/plex) Bold, which is licensed under the SIL Open Font License 1.1.

The Image Control icons in the GRKit app use the outlines of a few characters of [D-DIN](https://github.com/amcchord/datto-d-din) and D-DIN Condensed Bold, which are licensed under the SIL Open Font License 1.1 (`app/assets/D-DIN-LICENSE.txt`).

The installation guide uses the [Noto Sans CJK](https://github.com/notofonts/noto-cjk) typefaces, which are licensed under the SIL Open Font License 1.1. Its code text uses DejaVu Sans Mono, which is licensed under the DejaVu Fonts License.

The screenshots in the README and the installation guide show the photo [Sakiko buys a delicious soup at Kitchen Grizzly](https://www.flickr.com/photos/mujitra/53311001084/) by MIKI Yoshihito, which is licensed under [CC BY 2.0](https://creativecommons.org/licenses/by/2.0/). The photo is cropped and scaled, and the screenshot shows the GRKit menu and the Portra 400 effect over it.

The GRKit app shows the same photo as the sample of each film look (`app/data/look-sample.grlin`), at half size in linear light, with the effect of the look applied. The app credits the photo in Settings, with a link to its source.

## Wireless Transfer programs

A package for GR III or GR IIIx has two programs for the Wireless Transfer module in `SD_ROOT/SCRIPT/GRKIT/`:

- `WIRELESS.BIN` is GRKit software. It contains [ring](https://github.com/briansmith/ring) (Apache-2.0 and ISC), [rustls](https://github.com/rustls/rustls) (Apache-2.0, ISC, or MIT), [owly](https://github.com/t4t5/owly) (MIT License, Copyright © 2026 T4T5), and other Rust libraries, which `Cargo.lock` in the GRKit source names.
- `WPASUP` is [wpa_supplicant](https://w1.fi/wpa_supplicant/) 2.11, which is licensed under the BSD License. It contains [libnl](https://github.com/thom311/libnl) 3.11.0, which is licensed under the GNU Lesser General Public License v2.1, and [musl](https://musl.libc.org/), which is licensed under the MIT License (Copyright © 2005-2020 Rich Felker, et al.). The license texts are in "wpa_supplicant license" and "libnl license" below. Each [GRKit release](https://github.com/ahonn/GRKit/releases) has the source and the build script of `WPASUP` in `GRKit-<version>-wpasup-source.zip`.

## Effects

Each file in `SD_ROOT/GRKIT/EFFECTS/` is one Film Look effect. Each effect of the GRKit catalog is a fit of one film simulation LUT. GRKit contributors made the fits. The files contain the fitted parameters, not the LUTs. "Changes to the LUTs" below describes the changes.

If an effect is not in the GRKit catalog, its author gives its license.

### spektrafilm

Portra 400, Gold 200, Ektar 100, Pro 400H, Superia 400, Vision3 250D, Vision3 500T, Portra 800 +2, Kodachrome 64, Velvia 100, Ektachrome E100, Fujicolor C200, UltraMax 400, Provia 100F, Portra 160, Portra 800, Portra 800 +1, Vision3 50D, Vision3 200T, and Verita 200D derive from LUTs of [spektrafilm](https://github.com/andreavolpato/spektrafilm) 0.3.4 by Andrea Volpato.

These effects are licensed under the [Creative Commons Attribution-ShareAlike 4.0 International License](https://creativecommons.org/licenses/by-sa/4.0/) (CC BY-SA 4.0). The upstream notice is at <https://github.com/andreavolpato/spektrafilm/blob/main/SPEKTRAFILM_LICENSE.txt>. The effects are provided as is, without warranty. Section 5 of the license gives the disclaimer.

### Spectral Film LUT

Tri-X 400, Tri-X 400 Red, Aerocolor IV, Eterna 500T, Instax, and Double-X 5222 derive from LUTs of [Spectral Film LUT](https://github.com/JanLohse/spectral_film_lut) by Jan Lohse.

These effects are licensed under the MIT License. The copyright and permission notice is in "Spectral Film LUT license" below.

### t3mujinpack

HP5 Plus 400 derives from a HaldCLUT of [t3mujinpack](https://github.com/t3mujin/t3mujinpack) by João Almeida, a set of darktable film styles.

This effect is licensed under the MIT License. The copyright and permission notice is in "t3mujinpack license" below.

### Film LUTs Collection (G'MIC)

Neopan Acros, T-Max 400, Delta 100, XP2 Super, Astia 100F, Precisa 100, Portra 160 VC, Fuji 160C, and Vista 200 derive from cubes of the [Film LUTs Collection](https://github.com/YahiaAngelo/Film-Luts) by Yahia Angelo (G'MIC film emulations).

These effects are licensed under the MIT License. The copyright and permission notice is in "Film LUTs Collection license" below. Film, camera, and brand names in the collection remain trademarks of their owners.

### Names

Effect names and film, paper, and filter names identify the simulated materials. Some of these names are trademarks of their owners. GRKit is not affiliated with or endorsed by RICOH IMAGING COMPANY, LTD., Eastman Kodak Company, Kodak Alaris, Fujifilm, HARMAN technology Limited (Ilford Photo), or CineStill Film. The simulations are models of published data or hand-made styles, not measured equivalents of the products.

## Film LUTs Collection license

```
MIT License

Copyright (c) 2024 Yahia

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
```
