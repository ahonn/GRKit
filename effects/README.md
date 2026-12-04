# Film Look effects

Each directory with an `effect.json` defines one effect. The directory name is the stable effect ID. The camera keeps the selected effect and its Fn adjustments by this ID. A refit keeps the ID. Give an effect a new ID only when its look changes so much that it is no longer the same effect. Its saved settings then reset. The site and the release packages publish every effect in this directory. [NOTICE.md](NOTICE.md) gives the source and the license of each effect.

Effects run in the camera's processing, not on the JPEG: the matrix acts before the Standard base gamma, and the curves and `post_matrix` act after it. Effects add no grain or glow.

The compiler writes self-contained GRFX0001 files with a 40 x 40 icon. `golden.json` pins the compiled files and icons. Change it only for an intentional change of a definition or of the artwork.

`history.json` lists, for each effect ID, the body hash (`grkit_core::effects::body_hash`: the file without its name and icon) of each version that a release shipped, the current one last. Only add to it. The service on the camera replaces an official Look of an earlier release with the current one only when the list has its body. A test fails and prints the missing entry when a definition changes the body.

## Definition fields

| Field | Required | Value |
|---|---|---|
| `schema` | Yes | `grkit-effect-v1` |
| `effect_id` | Yes | The stable ID, the same as the directory name |
| `name` | Yes | 1 to 16 printable ASCII characters |
| `flags` | Yes | 0, or 1 for monochrome |
| `matrix` | Yes | Nine signed Q13 coefficients, row-major. Each row sums to 8192. |
| `curves` or `curve_knots` | Yes | Three 256-sample curves of 0 to 16383, or knots for each channel |
| `icon` | Yes | A label tile, a film box, or a motion picture film label. See [Icons](#icons). |
| `attribution` | Yes | The origin, source, and license |
| `post_matrix` | No | Nine signed Q13 coefficients, row-major, after the tone curves |
| `selective_color` | No | Keeps the chroma of one hue range. `crates/grkit-core/src/selective.rs` defines the fields. |
| `hue_sectors` | No | The camera's hue-sector stage. `crates/grkit-core/src/hue.rs` defines the fields. |
| `highlights` | No | `knee` (curve point, 2 to 254) and `white` (code, up to 16383): the compiler keeps the curves up to `knee` and lets their mean rise on to `white` at the last point, each curve by the same amount. `crates/grkit-core/src/shoulder.rs` describes the steps. |
| `native_look` | No | The hue-sector set and tone offsets of a look from camera firmware. It excludes `hue_sectors`. `crates/grkit-core/src/native_look.rs` defines the fields. |
| `film` | No | The film stock that the look simulates: `type` (`negative` or `positive`), `use` (`still` or `cine`), `antihalation` (`strong` or `weak`), and `iso`, its exposure index (1 to 12800). `crates/grkit-core/src/film.rs` defines the fields. |

A monochrome effect cannot have `post_matrix`, `selective_color`, `hue_sectors`, `native_look`, or `film`.

## Icons

| Form | Fields |
|---|---|
| Label tile | `label` (1 to 4 capitals or digits) and `shape` (`film`, `filter`, or `plain`) |
| Film box | `template: "box"`, `brand`, `name`, an optional `number`, and `band` (website: Film box / Film box 2) |
| Motion picture film label | `template: "cine"`, `brand`, `name`, and an optional `number` |
| Bottom brand band | `template: "stack"`, `brand`, `name`, and an optional `number` |

- Optional `colors`: `{ "band", "brand", "body", "text", "accent" }`, each an `[r, g, b]` triple (0–255). The compiler accepts any RGB. On the website, covers pick RGB from a curated ink list (`COVER_INKS`) via named looks; stock packaging and the import editor share that list. Without `colors`, the cover stays the classic gray.
- The icon shows the words of the effect name and the brand, in capitals. A cover without `number` shows the name large.
- A motion picture film label shows the film number in place of the series name: Vision3 500T shows `5219` above `500T`. The target description must give that number.
- Stock codes, papers, and process details go in the target description.
- If a text does not fit, the compiler stops with an error.

## Sources

Each published effect is a fit of one film simulation LUT. `sources/` holds the scripts that bake the LUTs, the upstream notices, and `manifest.json`, which pins each LUT by SHA-256. The LUTs are not in the repository.

To refit an effect:

1. Bake its LUT with the script and the generator revision in `sources/manifest.json`. For a HaldCLUT, download the file at its `upstream` path.
2. Compare the SHA-256 with the manifest. Floating-point results can differ on another platform.
3. Run `grkit effects import` with the `input` and `exposure` of the old `attribution`.
4. Restore `icon`, `film`, and the `license`, `target`, and `generator` of `attribution`. Then update `golden.json`.
5. Add the new body hash to the list of the effect in `history.json`. The test `history_lists_the_body_of_each_effect` prints it.

## Import a LUT

`grkit effects import` fits a `.cube` LUT or a HaldCLUT image (PNG or TIFF) to the effect model and writes `OUT/ID/effect.json`. The fit needs the Standard base gamma, which the command reads from your copy of the official GR III 2.10 firmware. The repository contains no firmware data.

```sh
grkit effects import --lut look.cube --firmware fwdc239b.bin --input standard \
  --id my-look-v1 --name "My Look" --label FV --shape film --out effects
```

`--input` selects the encoding of the LUT input: `standard` (a GR JPEG in Standard), `srgb`, `linear`, `vlog`, `flog`, `flog2`, or `flog2c`. The default, `auto`, guesses Standard or a log from the data. `--exposure` shifts the scene light before the LUT. `grkit effects import --help` lists every option.

Check the grade and the warnings before you use an imported effect, then add the license of the LUT to `attribution`. The site runs the same fit in the browser. See [LUT import](../web/README.md#lut-import).

The fit follows [gr3-film-mods](https://github.com/idontknownihil/gr3-film-mods) ([MIT](../crates/grkit-core/GR3_FILM_MODS_LICENSE.txt)). `crates/grkit-core/src/fit/` describes the model.
