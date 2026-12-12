# Built-in icon guidelines

These guidelines give the design intent of the GRKit built-in icons. The
[generator](../crates/grkit-core/examples/module-icons.rs) and the
[core artwork](../crates/grkit-core/src/artwork.rs) hold the exact geometry,
sizes, and colors. If this page and the code disagree, the code is correct.

## Principles

- Look like the camera. Use the grayscale, high-contrast style of the native
  GR interface. Review GRKit icons next to native icons.
- Give each element one job. The symbol identifies the module or the effect.
  A caption, a strength wedge, or a label gives the value.
- Keep the structure stable across variants. Change only the part that
  carries the value, so the user can compare variants at a glance.
- Do not show example values, such as a date or a time, that can look like
  live camera data. Show what the setting means.
- Judge the icon at its original size. Use an enlargement only to find raster
  defects.
- Balance by eye. A dense symbol looks larger than a light symbol of the same
  size.

## Roles and layouts

Select the role and the layout before you draw.

| Role | Use | Style |
| --- | --- | --- |
| List tile | Module entries, their options, and the core entries. A module's root entry is a list tile, also inside ADJ. | The native list frame and fill |
| Toolbar tile | The GRKit entry in the native ADJ toolbar | The native toolbar frame |
| Film cover | Film Looks | Its own bands and typography |
| Viewfinder status | Indicators in the live-view status row | No frame, no fill |

| Layout | Use |
| --- | --- |
| Centered symbol | Root entries |
| Symbol with caption | Options that a short name identifies, such as a ratio or a guide |
| Symbol with strength wedge | Options that set a strength |
| Text | Entries that only a word identifies, such as OFF and VER, the Date formats, and the values of later settings rows |

Each symbol keeps its own proportions. Do not force one bounding box on all
symbols.

## Captions and text

- Use one font, one size, and one baseline for all captions of a family.
- Center the symbol and its caption as one block in the frame.
- Make secondary text smaller than primary text.
- Draw thin diagrams with gray lines, not white lines, so that they do not
  look heavier than the caption.

## Strength

Show a strength with the native strength wedge: a ramp along the bottom that
rises to the right, with one segment for each level.

- Keep the symbol the same at each level. Do not express a strength through
  stroke width, brightness, particle count, or size.
- In list tiles, draw only the segments up to the current level, as the native
  icons do.
- In the viewfinder, draw all segments and dim the segments above the current
  level. The user can then read the level without a second icon.

## Off

Draw Off as the native Off icons do: dim the symbol and strike it with the
native line from corner to corner.

- A root row keeps its module icon while the module is Off. The detail text
  says Off.
- A setting with strength steps shows its symbol centered, without steps,
  and struck, as its Off value.
- A value list of other settings shows the OFF text tile for Off.
- The viewfinder hides an indicator that is Off. It needs no Off icon.

## Values of later settings rows

The GRKit list of a RAW development shows only icons. A later settings row
of a module page, such as the Grain size or the Border color, gives each of
its values a tile (`row_icons` in `module.toml`).

- Use a text tile: the gray list frame with a letter or a short
  abbreviation, as a Date format without the time.
- Keep the text to one line: A, S, M, and L for the Grain sizes; SYS, PRT,
  and SLD for the Grain styles; R, O, G, W, and S for the Halation colors;
  W and B for the Border colors; C, 1s, and II for the Date looks; F and U
  for the Date positions.
- The subtitle of the list names the setting and its value in full. The
  tile only tells the values apart.
- Add each value to `ROW_TILES` in the generator. List the files in `tiles`
  of `module.toml` one after another in the order of the values:
  `row_icons` names the tile of value 0.
- The generator writes these files. Run it, as in the workflow below, after
  a change to `ROW_TILES` or to `text_tile`.

## Viewfinder status

- Draw white marks with a black outline on a transparent background, like the
  unframed native status icons. A framed tile covers the picture and looks
  like a button.
- Keep a transparent margin at the tile edges, so the outline stays inside
  the tile.
- Show a word or a ratio as a core live-view label in the native live-view
  typeface, not as a tile. A ratio does not fit a tile at that type size.
- Keep the row clear of the native information on the right and of the load
  cue. If an indicator does not fit, do not show it.

## Workflow

1. Select the role and the layout.
2. Put the geometry in the generator as parameters. Derive the variants of a
   family from the same parameters.
3. Use the shared frame, palette, and typography helpers.
4. Render directly at the final size.
5. Compare the result at original size with native icons and with the other
   GRKit icons of the family.
6. Run the generator and the tests from the repository root:

   ```sh
   cargo run --locked -p grkit-core --example module-icons
   cargo test --locked -p grkit-core --test effects --test framing_tiles --test row_tiles
   ```

7. Check the icons on the camera.

A second run of the generator must not change the files. Module PNGs that the
generator does not draw are their own source artwork.
