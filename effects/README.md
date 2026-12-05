# Film Look effects

Each directory with an `effect.json` defines one effect. The site and the release packages publish every effect in this directory. [NOTICE.md](NOTICE.md) gives the source and the license of each effect.

## Effect IDs

The directory name is the stable effect ID. The camera keeps the selected effect and its Fn adjustments by this ID. A refit keeps the ID. Give an effect a new ID only when its look changes so much that it is no longer the same effect. Its saved settings then reset.

## Processing

Effects run in the camera's processing, not on the JPEG. The matrix acts before the Standard base gamma. The curves and `post_matrix` act after it. Effects add no grain or glow.

Each matrix row sums to 8192, so the matrix keeps a neutral gray. A monochrome effect has three equal matrix rows and three equal curves, and it renders gray.

## Definitions

`crates/grkit-core/src/effects.rs` defines the fields of `effect.json` and checks them. The modules that it names define the optional parts. `crates/grkit-core/src/cover/` defines the icon forms. The compiler stops with an error when a definition or an icon text is not valid.

Attribution rules:

- A motion picture film label shows the film number in place of the series name. For example, Vision3 500T shows `5219` above `500T`. The `target` of `attribution` must give that number.
- Stock codes, papers, and process details go in the `target` of `attribution`, not in the icon.

## Golden files and history

`golden.json` pins the compiled files and icons. Change it only for an intentional change of a definition or of the artwork.

`history.json` lists, for each effect ID, the body hash of each version that a release shipped. The body hash (`grkit_core::effects::body_hash`) covers the file without its name and icon. Only add to `history.json`. The service on the camera replaces an official Look of an earlier release with the current one only when the list has its body. The test `history_lists_the_body_of_each_effect` fails and prints the missing entry when a definition changes the body.

## Sources

Each published effect is a fit of one film simulation LUT. `sources/` holds the scripts that bake the LUTs, the upstream notices, and `manifest.json`, which pins each LUT by SHA-256. The LUTs are not in the repository.

To refit an effect:

1. Bake its LUT with the script and the generator revision in `sources/manifest.json`. For a HaldCLUT, download the file at its `upstream` path.
2. Compare the SHA-256 with the manifest. Floating-point results can differ on another platform.
3. Run `grkit effects import` with the `input` and `exposure` of the old `attribution`.
4. Restore `icon`, `film`, and the `license`, `target`, and `generator` of `attribution`.
5. Update `golden.json`.
6. Add the new body hash to the list of the effect in `history.json`. The test `history_lists_the_body_of_each_effect` prints it.

## Import a LUT

`grkit effects import` fits a `.cube` LUT, a HaldCLUT image (PNG or TIFF), or a Lightroom or Camera Raw `.xmp` preset to the effect model. It writes `OUT/ID/effect.json`. The fit needs the Standard base gamma, which the command reads from your copy of the official GR III firmware. The repository contains no firmware data.

```sh
grkit effects import --lut look.cube --firmware fwdc239b.bin --input standard \
  --id my-look-v1 --name "My Look" --label FV --shape film --out effects
```

`grkit effects import --help` lists every option.

Before you use an imported effect, check its grade and its warnings. Then add the license of the LUT to `attribution`. The site runs the same fit in the browser ([LUT import](../web/README.md#lut-import)).

The fit follows [gr3-film-mods](https://github.com/idontknownihil/gr3-film-mods) ([MIT](../crates/grkit-core/GR3_FILM_MODS_LICENSE.txt)). `crates/grkit-core/src/fit/` describes the model.
