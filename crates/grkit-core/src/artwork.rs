//! Deterministic 40 × 40 RGBA menu tiles.
//!
//! Tiles follow the camera's own menu icons: a dark square with a gray frame
//! and anti-aliased text. The native list icons have a 38 x 36 frame, and the
//! icons of the ADJ toolbar a 38 x 38 frame. Effect icons can instead be gray film covers
//! (`render_box`, `render_cine`) that span the tile width. Alpha is binary;
//! text edges blend in RGB.

use ab_glyph::{point, Font, FontRef, PxScale, Rect, ScaleFont};
use anyhow::{bail, ensure, Context, Result};

/// Roboto Condensed Bold, an instance of Roboto Condensed 3.008 at weight 700
/// with the ASCII characters only, SIL Open Font License 1.1
/// (`assets/RobotoCondensed-LICENSE.txt`). The native toolbar icons, such as
/// "Focus", have bold condensed text.
const FONT: &[u8] = include_bytes!("../assets/RobotoCondensed-Bold.ttf");
/// Effect icon labels use capitals and digits, as the native text tiles do.
const LABEL_CHARACTERS: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789";
/// The largest label size. Its capitals are about 10 pixels high, close to the
/// 11 pixels of the native toolbar text, such as "Focus". A label that does
/// not fit `LABEL_WIDTH` at this size shrinks.
const LABEL_SIZE: f32 = 18.0;
/// Text keeps at least 4 pixels from each side of the 36-pixel frame inside.
const LABEL_WIDTH: f32 = 28.0;

fn dot(rgba: &mut [u8], x: usize, y: usize, shade: u8) {
    let offset = (y * 40 + x) * 4;
    rgba[offset..offset + 4].copy_from_slice(&[shade, shade, shade, 255]);
}

/// A dark square with a gray frame on columns `left..=right` and rows
/// `top..=bottom`. The rest of the tile stays transparent.
fn frame(left: usize, top: usize, right: usize, bottom: usize) -> Vec<u8> {
    let mut rgba = vec![0; 40 * 40 * 4];
    for y in top..=bottom {
        for x in left..=right {
            let edge = x == left || x == right || y == top || y == bottom;
            dot(&mut rgba, x, y, if edge { 128 } else { 51 });
        }
    }
    rgba
}

/// The frame of a list row, as the native list icons have it.
fn background() -> Vec<u8> {
    frame(1, 2, 38, 37)
}

/// The frame of the ADJ toolbar, as the native toolbar icons have it.
fn toolbar_background() -> Vec<u8> {
    frame(1, 1, 38, 38)
}

/// An opaque RGB color.
type Rgb = [u8; 3];

/// Blend `ink` over an opaque tile pixel by glyph coverage.
fn blend(rgba: &mut [u8], x: i32, y: i32, ink: Rgb, coverage: f32) {
    if !(0..40).contains(&x) || !(0..40).contains(&y) {
        return;
    }
    let offset = (y as usize * 40 + x as usize) * 4;
    if rgba[offset + 3] != 255 {
        return;
    }
    let coverage = coverage.clamp(0.0, 1.0);
    for (channel, target) in rgba[offset..offset + 3].iter_mut().zip(ink) {
        let old = f32::from(*channel);
        *channel = (old + (f32::from(target) - old) * coverage).round() as u8;
    }
}

fn gray(shade: u8) -> Rgb {
    [shade, shade, shade]
}

/// Draw `label` centered horizontally, with its capitals centered on `middle`.
/// The size shrinks from `size` until the label fits within `width` pixels.
fn text(rgba: &mut [u8], label: &str, size: f32, width: f32, middle: f32, ink: u8) {
    tall_text(rgba, label, size, width, middle, ink, 1.0);
}

/// `text` with glyphs that are `tall` times as high at the same width.
fn tall_text(rgba: &mut [u8], label: &str, size: f32, width: f32, middle: f32, ink: u8, tall: f32) {
    let ink = gray(ink);
    let font = FontRef::try_from_slice(FONT).expect("embedded font is valid");
    let mut scale = size;
    loop {
        let pixels = PxScale {
            x: scale,
            y: scale * tall,
        };
        let scaled = font.as_scaled(pixels);
        let mut caret = 0.0;
        let mut previous = None;
        let mut glyphs = Vec::new();
        for character in label.chars() {
            let id = scaled.glyph_id(character);
            if let Some(previous) = previous {
                caret += scaled.kern(previous, id);
            }
            glyphs.push(id.with_scale_and_position(pixels, point(caret, 0.0)));
            caret += scaled.h_advance(id);
            previous = Some(id);
        }
        let outlines: Vec<_> = glyphs
            .into_iter()
            .filter_map(|glyph| font.outline_glyph(glyph))
            .collect();
        let bounds = outlines
            .iter()
            .map(|outline| outline.px_bounds())
            .reduce(|a, b| Rect {
                min: point(a.min.x.min(b.min.x), a.min.y.min(b.min.y)),
                max: point(a.max.x.max(b.max.x), a.max.y.max(b.max.y)),
            });
        let Some(bounds) = bounds else { return };
        if bounds.width() > width && scale > 6.0 {
            scale -= 0.5;
            continue;
        }
        let capital = font
            .outline_glyph(scaled.glyph_id('H').with_scale(pixels))
            .map_or(pixels.y * 0.73, |outline| outline.px_bounds().height());
        // Whole-pixel offsets keep vertical and horizontal stems sharp.
        let dx = (20.0 - (bounds.min.x + bounds.max.x) / 2.0).round() as i32;
        let dy = (middle + capital / 2.0).round() as i32;
        for outline in outlines {
            let origin = outline.px_bounds().min;
            outline.draw(|x, y, coverage| {
                blend(
                    rgba,
                    origin.x as i32 + x as i32 + dx,
                    origin.y as i32 + y as i32 + dy,
                    ink,
                    coverage,
                )
            });
        }
        return;
    }
}

pub fn render_tile(label: &str, shape: &str) -> Result<Vec<u8>> {
    ensure!(
        (1..=4).contains(&label.len()) && label.bytes().all(|c| LABEL_CHARACTERS.contains(&c)),
        "Expected one to four supported label characters"
    );
    let mut rgba = background();
    let ink = match shape {
        "filter" => {
            // A white disc of radius 13.5, anti-aliased with 4 x 4 samples.
            for y in 5..35 {
                for x in 5..35 {
                    let inside = (0..16)
                        .filter(|sample| {
                            let sx = x as f32 + (sample % 4) as f32 / 4.0 + 0.125 - 20.0;
                            let sy = y as f32 + (sample / 4) as f32 / 4.0 + 0.125 - 20.0;
                            sx * sx + sy * sy <= 13.5 * 13.5
                        })
                        .count();
                    blend(&mut rgba, x, y, gray(255), inside as f32 / 16.0);
                }
            }
            30
        }
        "film" => {
            for top in [6, 31] {
                for left in [6, 12, 18, 24, 30] {
                    for y in top..top + 3 {
                        for x in left..left + 3 {
                            dot(&mut rgba, x, y, 230);
                        }
                    }
                }
            }
            255
        }
        "plain" => 255,
        _ => bail!("Expected film, filter, or plain tile shape"),
    };
    // Text inside the disc keeps clear of its curved edge.
    let (size, width) = if shape == "filter" {
        (17.0, 19.0)
    } else {
        (LABEL_SIZE, LABEL_WIDTH)
    };
    text(&mut rgba, label, size, width, 20.0, ink);
    Ok(rgba)
}

/// Roboto Condensed Black, the weight 900 instance of the same release, with
/// the same characters and license as `FONT`. Only the cover icons use it.
const COVER_FONT: &[u8] = include_bytes!("../assets/RobotoCondensed-Black.ttf");
/// Cover fill colors. The website (or any author) chooses RGB; this crate does not name palettes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Palette {
    pub band: Rgb,
    pub brand: Rgb,
    pub body: Rgb,
    pub text: Rgb,
    pub accent: Rgb,
}

/// The classic gray cover, used when `colors` is omitted from an icon definition.
pub const NEUTRAL_PALETTE: Palette = Palette {
    band: [214, 214, 214],
    brand: [40, 40, 40],
    body: [51, 51, 51],
    text: [255, 255, 255],
    accent: [214, 214, 214],
};

/// Reads one `[r, g, b]` triple (0–255) from a JSON object.
pub fn read_rgb(value: &serde_json::Value, key: &str) -> Result<Rgb> {
    let channels = value
        .get(key)
        .and_then(|v| v.as_array())
        .with_context(|| format!("Expected cover colors.{key} as [r, g, b]"))?;
    ensure!(
        channels.len() == 3,
        "Expected cover colors.{key} as [r, g, b] with three channels"
    );
    let mut rgb = [0u8; 3];
    for (i, channel) in channels.iter().enumerate() {
        let n = channel
            .as_u64()
            .with_context(|| format!("Expected cover colors.{key}[{i}] as an integer 0–255"))?;
        ensure!(
            n <= 255,
            "Expected cover colors.{key}[{i}] as an integer 0–255, not {n}"
        );
        rgb[i] = n as u8;
    }
    Ok(rgb)
}

/// Reads `band`, `brand`, `body`, `text`, and `accent` RGB triples from a `colors` object.
pub fn parse_colors(value: &serde_json::Value) -> Result<Palette> {
    Ok(Palette {
        band: read_rgb(value, "band")?,
        brand: read_rgb(value, "brand")?,
        body: read_rgb(value, "body")?,
        text: read_rgb(value, "text")?,
        accent: read_rgb(value, "accent")?,
    })
}
/// The cover rows, with a 3-pixel transparent margin above and below. The cover spans the full tile width, so that a name
/// such as KODACHROME fits on one line.
const COVER: i32 = 3;
const COVER_END: i32 = 37;
const COVER_WIDTH: i32 = 40;
/// A cover text may compress to this horizontal scale before it is rejected.
const MIN_COMPRESSION: f32 = 0.75;

fn fill(rgba: &mut [u8], top: i32, bottom: i32, color: Rgb) {
    for y in top..bottom {
        for x in 0..COVER_WIDTH {
            let offset = (y as usize * 40 + x as usize) * 4;
            rgba[offset..offset + 4].copy_from_slice(&[color[0], color[1], color[2], 255]);
        }
    }
}

/// Draw `label` in Roboto Condensed Black, centered on x = 20, with `capital` pixels of
/// capital height on the `baseline` row. The text compresses horizontally to
/// fit `width` pixels. Returns `None`, and draws nothing, if the text would
/// need a horizontal scale below `min_compression`.
#[allow(clippy::too_many_arguments)]
fn cover_text(
    rgba: &mut [u8],
    label: &str,
    capital: f32,
    baseline: i32,
    tracking: f32,
    width: f32,
    min_compression: f32,
    ink: Rgb,
) -> Option<()> {
    let font = FontRef::try_from_slice(COVER_FONT).expect("embedded font is valid");
    let unit = PxScale::from(100.0);
    let size = 100.0 * capital
        / font
            .outline_glyph(font.glyph_id('H').with_scale(unit))
            .expect("the font has H")
            .px_bounds()
            .height();
    let mut compression = 1.0f32;
    loop {
        let scale = PxScale {
            x: size * compression,
            y: size,
        };
        let scaled = font.as_scaled(scale);
        let mut caret = 0.0;
        let outlines: Vec<_> = label
            .chars()
            .filter_map(|character| {
                let id = scaled.glyph_id(character);
                let glyph = id.with_scale_and_position(scale, point(caret, 0.0));
                caret += scaled.h_advance(id) + tracking * size * compression;
                font.outline_glyph(glyph)
            })
            .collect();
        let left = outlines
            .iter()
            .map(|o| o.px_bounds().min.x)
            .reduce(f32::min)?;
        let right = outlines
            .iter()
            .map(|o| o.px_bounds().max.x)
            .reduce(f32::max)?;
        let actual = right - left;
        if actual > width {
            compression *= width / actual * 0.999;
            if compression < min_compression {
                return None;
            }
            continue;
        }
        // Whole-pixel offsets keep the stems sharp, as in `text`.
        let dx = (20.0 - actual / 2.0 - left).round() as i32;
        for outline in outlines {
            let origin = outline.px_bounds().min;
            outline.draw(|x, y, coverage| {
                blend(
                    rgba,
                    origin.x as i32 + x as i32 + dx,
                    origin.y as i32 + y as i32 + baseline,
                    ink,
                    coverage,
                )
            });
        }
        return Some(());
    }
}

/// Five-pixel capitals for cover text too small for an outline font.
/// Each string is one row, and `#` is ink.
fn pixel_glyph(character: char) -> Option<[&'static str; 5]> {
    Some(match character {
        'A' => [".#.", "#.#", "###", "#.#", "#.#"],
        'B' => ["##.", "#.#", "##.", "#.#", "##."],
        'C' => [".##", "#..", "#..", "#..", ".##"],
        'D' => ["##.", "#.#", "#.#", "#.#", "##."],
        'E' => ["###", "#..", "##.", "#..", "###"],
        'F' => ["###", "#..", "##.", "#..", "#.."],
        'G' => [".##", "#..", "#.#", "#.#", ".##"],
        'H' => ["#.#", "#.#", "###", "#.#", "#.#"],
        'I' => ["#", "#", "#", "#", "#"],
        'J' => ["..#", "..#", "..#", "#.#", ".#."],
        'K' => ["#.#", "#.#", "##.", "#.#", "#.#"],
        'L' => ["#..", "#..", "#..", "#..", "###"],
        'M' => ["#...#", "##.##", "#.#.#", "#...#", "#...#"],
        'N' => ["#..#", "##.#", "#.##", "#..#", "#..#"],
        'O' => [".#.", "#.#", "#.#", "#.#", ".#."],
        'P' => ["##.", "#.#", "##.", "#..", "#.."],
        'Q' => [".#.", "#.#", "#.#", "##.", ".##"],
        'R' => ["##.", "#.#", "##.", "#.#", "#.#"],
        'S' => [".##", "#..", ".#.", "..#", "##."],
        'T' => ["###", ".#.", ".#.", ".#.", ".#."],
        'U' => ["#.#", "#.#", "#.#", "#.#", "###"],
        'V' => ["#.#", "#.#", "#.#", "#.#", ".#."],
        'W' => ["#...#", "#...#", "#.#.#", "##.##", "#...#"],
        'X' => ["#.#", "#.#", ".#.", "#.#", "#.#"],
        'Y' => ["#.#", "#.#", ".#.", ".#.", ".#."],
        'Z' => ["###", "..#", ".#.", "#..", "###"],
        '0' => ["###", "#.#", "#.#", "#.#", "###"],
        '1' => [".#", "##", ".#", ".#", ".#"],
        '2' => ["##.", "..#", ".#.", "#..", "###"],
        '3' => ["##.", "..#", ".#.", "..#", "##."],
        '4' => ["#.#", "#.#", "###", "..#", "..#"],
        '5' => ["###", "#..", "##.", "..#", "##."],
        '6' => [".##", "#..", "###", "#.#", "###"],
        '7' => ["###", "..#", ".#.", ".#.", ".#."],
        '8' => ["###", "#.#", "###", "#.#", "###"],
        '9' => ["###", "#.#", "###", "..#", "##."],
        '-' => ["..", "..", "##", "..", ".."],
        '+' => ["...", ".#.", "###", ".#.", "..."],
        ' ' => [".", ".", ".", ".", "."],
        _ => return None,
    })
}

/// Draw `label` in the pixel font, centered on x = 20, with its top row at `top`.
/// Narrow forms of the five-pixel `M` and `W`, for a text that does not fit
/// with the regular forms. They read less clearly, so only such a text uses them.
fn narrow_glyph(character: char) -> Option<[&'static str; 5]> {
    match character {
        'M' => Some(["#.#", "###", "###", "#.#", "#.#"]),
        'W' => Some(["#.#", "#.#", "###", "###", "#.#"]),
        other => pixel_glyph(other),
    }
}

/// The width of glyphs with one blank column between them.
fn pixel_width(glyphs: &[[&str; 5]]) -> i32 {
    glyphs
        .iter()
        .map(|rows| rows[0].len() as i32 + 1)
        .sum::<i32>()
        - 1
}

fn pixel_text(rgba: &mut [u8], label: &str, top: i32, ink: Rgb) -> Result<()> {
    let glyphs_of = |glyph: fn(char) -> Option<[&'static str; 5]>| {
        label
            .chars()
            .map(glyph)
            .collect::<Option<Vec<_>>>()
            .context("Expected capitals, digits, spaces, '-', or '+' in the cover text")
    };
    let mut glyphs = glyphs_of(pixel_glyph)?;
    if pixel_width(&glyphs) > COVER_WIDTH {
        glyphs = glyphs_of(narrow_glyph)?;
    }
    let width = pixel_width(&glyphs);
    ensure!(
        width <= COVER_WIDTH,
        "Cover text {label:?} is {width} pixels wide, more than {COVER_WIDTH}"
    );
    let mut x = 20 - (width + 1) / 2;
    for rows in glyphs {
        for (dy, row) in rows.iter().enumerate() {
            for (dx, bit) in row.bytes().enumerate() {
                if bit == b'#' {
                    blend(rgba, x + dx as i32, top + dy as i32, ink, 1.0);
                }
            }
        }
        x += rows[0].len() as i32 + 1;
    }
    Ok(())
}

fn check_cover_label(label: &str, what: &str) -> Result<()> {
    ensure!(
        (1..=12).contains(&label.len()) && label.bytes().all(|c| c.is_ascii_graphic() || c == b' '),
        "Expected 1 to 12 printable ASCII characters in the cover {what}"
    );
    Ok(())
}

/// The bottom of a cover.
#[derive(Clone, Copy)]
enum Bottom {
    /// The dark body continues to the bottom row.
    None,
    /// A light band, as on professional film boxes.
    Band,
    /// Three light stripes, as on motion picture film labels.
    Stripes,
}

/// The capital heights, in pixels, that a cover tries for a large name, largest first.
const LARGE_NAME: [f32; 5] = [9.0, 8.0, 7.0, 6.0, 5.0];
/// The capital heights of a name that is too wide for the pixel font, largest first.
const SMALL_NAME: [f32; 2] = [5.0, 4.0];
/// Capital heights of a cover number, the full size first.
const NUMBER_CAPITALS: [f32; 3] = [11.0, 10.0, 9.0];
/// A name may compress to this horizontal scale before a smaller size is tried.
const NAME_COMPRESSION: f32 = 0.6;
/// The width of a name in Roboto Condensed Black: the tile width less one pixel on each side.
const NAME_WIDTH: f32 = 38.0;

/// Draws `name` in Roboto Condensed Black at the largest capital height in `capitals` that fits,
/// centered vertically on `center`. Returns false, and draws nothing, if no size fits.
fn fitted_name(rgba: &mut [u8], name: &str, capitals: &[f32], center: f32, ink: Rgb) -> bool {
    capitals.iter().any(|&capital| {
        let baseline = (center + capital / 2.0).round() as i32;
        cover_text(
            rgba,
            name,
            capital,
            baseline,
            -0.02,
            NAME_WIDTH,
            NAME_COMPRESSION,
            ink,
        )
        .is_some()
    })
}

/// A film cover: brand band, then body with the film name and optional number.
/// An empty `number` means no number: the name then uses Roboto Condensed Black, as large
/// as fits, centered on the body. `header_end` is the first body row (12 for box/cine, 16 for stack).
fn cover(
    brand: &str,
    name: &str,
    number: &str,
    bottom: Bottom,
    palette: Palette,
    header_end: i32,
) -> Result<Vec<u8>> {
    check_cover_label(brand, "brand")?;
    check_cover_label(name, "name")?;
    if !number.is_empty() {
        check_cover_label(number, "number")?;
    }
    let mut rgba = vec![0; 40 * 40 * 4];
    fill(&mut rgba, COVER, COVER_END, palette.body);
    fill(&mut rgba, COVER, header_end, palette.band);
    let brand_baseline = if header_end > 12 { 13 } else { 10 };
    let brand_pixel_top = if header_end > 12 { 8 } else { 5 };
    if cover_text(
        &mut rgba,
        brand,
        6.0,
        brand_baseline,
        -0.04,
        28.0,
        1.0,
        palette.brand,
    )
    .is_none()
    {
        pixel_text(&mut rgba, brand, brand_pixel_top, palette.brand)?;
    }
    // The number sits one row lower without a bottom band, and one row
    // higher above the stripes. `body_end` is the first row below the body.
    let (name_top, baseline, body_end) = match bottom {
        Bottom::None => (if header_end > 12 { 18 } else { 15 }, 33, COVER_END),
        Bottom::Band => {
            fill(&mut rgba, 34, COVER_END, palette.accent);
            (14, 32, 34)
        }
        Bottom::Stripes => {
            for row in [32, 34, 36] {
                fill(&mut rgba, row, row + 1, palette.accent);
            }
            (14, 31, 32)
        }
    };
    if number.is_empty() {
        let center = (header_end + body_end) as f32 / 2.0;
        if !fitted_name(&mut rgba, name, &LARGE_NAME, center, palette.text) {
            let pixel = pixel_text(
                &mut rgba,
                name,
                header_end + (body_end - header_end - 5) / 2,
                palette.text,
            );
            if pixel.is_err() && !fitted_name(&mut rgba, name, &SMALL_NAME, center, palette.text) {
                pixel.with_context(|| format!("Cover name {name:?} does not fit"))?;
            }
        }
        return Ok(rgba);
    }
    let pixel = pixel_text(&mut rgba, name, name_top, palette.text);
    if pixel.is_err()
        && !fitted_name(
            &mut rgba,
            name,
            &SMALL_NAME,
            name_top as f32 + 2.5,
            palette.text,
        )
    {
        pixel.with_context(|| format!("Cover name {name:?} does not fit"))?;
    }
    NUMBER_CAPITALS
        .iter()
        .find_map(|&capital| {
            let baseline = baseline - ((NUMBER_CAPITALS[0] - capital) / 2.0).round() as i32;
            cover_text(
                &mut rgba,
                number,
                capital,
                baseline,
                -0.04,
                34.0,
                MIN_COMPRESSION,
                palette.text,
            )
        })
        .with_context(|| format!("Cover number {number:?} does not fit"))?;
    Ok(rgba)
}

/// A still film box. Professional films have a light band at the bottom.
/// An empty `number` gives a large name and no number.
pub fn render_box(
    brand: &str,
    name: &str,
    number: &str,
    band: bool,
    colors: Palette,
) -> Result<Vec<u8>> {
    cover(
        brand,
        name,
        number,
        if band { Bottom::Band } else { Bottom::None },
        colors,
        12,
    )
}

/// A motion picture film label, with three light stripes at the bottom.
/// An empty `number` gives a large name and no number.
pub fn render_cine(brand: &str, name: &str, number: &str, colors: Palette) -> Result<Vec<u8>> {
    cover(brand, name, number, Bottom::Stripes, colors, 12)
}

/// A film cover with the brand band at the bottom (inverted box).
/// An empty `number` gives a large name in the upper body.
pub fn render_stack(brand: &str, name: &str, number: &str, colors: Palette) -> Result<Vec<u8>> {
    check_cover_label(brand, "brand")?;
    check_cover_label(name, "name")?;
    if !number.is_empty() {
        check_cover_label(number, "number")?;
    }
    // First row of the bottom brand band.
    const FOOTER: i32 = 28;
    let mut rgba = vec![0; 40 * 40 * 4];
    fill(&mut rgba, COVER, COVER_END, colors.body);
    fill(&mut rgba, FOOTER, COVER_END, colors.band);
    if cover_text(&mut rgba, brand, 6.0, 35, -0.04, 28.0, 1.0, colors.brand).is_none() {
        pixel_text(&mut rgba, brand, 31, colors.brand)?;
    }
    if number.is_empty() {
        let center = (COVER + FOOTER) as f32 / 2.0;
        if !fitted_name(&mut rgba, name, &LARGE_NAME, center, colors.text) {
            let pixel = pixel_text(
                &mut rgba,
                name,
                COVER + (FOOTER - COVER - 5) / 2,
                colors.text,
            );
            if pixel.is_err() && !fitted_name(&mut rgba, name, &SMALL_NAME, center, colors.text) {
                pixel.with_context(|| format!("Cover name {name:?} does not fit"))?;
            }
        }
        return Ok(rgba);
    }
    let name_top = 8;
    let pixel = pixel_text(&mut rgba, name, name_top, colors.text);
    if pixel.is_err()
        && !fitted_name(
            &mut rgba,
            name,
            &SMALL_NAME,
            name_top as f32 + 2.5,
            colors.text,
        )
    {
        pixel.with_context(|| format!("Cover name {name:?} does not fit"))?;
    }
    NUMBER_CAPITALS
        .iter()
        .find_map(|&capital| {
            let baseline = 26 - ((NUMBER_CAPITALS[0] - capital) / 2.0).round() as i32;
            cover_text(
                &mut rgba,
                number,
                capital,
                baseline,
                -0.04,
                34.0,
                MIN_COMPRESSION,
                colors.text,
            )
        })
        .with_context(|| format!("Cover number {number:?} does not fit"))?;
    Ok(rgba)
}

pub fn off_pixels() -> Vec<u8> {
    render_tile("OFF", "plain").expect("constant tile is valid")
}

/// The GRKit entry of the ADJ toolbar.
pub fn grkit_pixels() -> Vec<u8> {
    let mut rgba = toolbar_background();
    text(&mut rgba, "GRK", LABEL_SIZE, LABEL_WIDTH, 20.0, 255);
    rgba
}

/// The About row, which gives the version. Its own tile keeps a second GRK
/// tile out of the GRKit root.
pub fn version_pixels() -> Vec<u8> {
    let mut rgba = background();
    text(&mut rgba, "VER", LABEL_SIZE, LABEL_WIDTH, 20.0, 255);
    rgba
}

/// The Modules row, which lists the modules.
pub fn modules_pixels() -> Vec<u8> {
    let mut rgba = background();
    text(&mut rgba, "MOD", LABEL_SIZE, LABEL_WIDTH, 20.0, 255);
    rgba
}

/// The Modules tile with a line through it: the root row of Enable GRKit
/// while it is Off.
pub fn modules_off_pixels() -> Vec<u8> {
    let mut rgba = modules_pixels();
    strike(&mut rgba);
    rgba
}

/// The Modules tile with a red dot in its corner: the root row of Enable
/// GRKit while an update waits for its confirmation.
pub fn modules_update_pixels() -> Vec<u8> {
    const CENTER: (f32, f32) = (32.0, 8.5);
    const RADIUS: f32 = 3.5;
    let mut rgba = modules_pixels();
    for y in 3..15 {
        for x in 26..38 {
            let dx = x as f32 + 0.5 - CENTER.0;
            let dy = y as f32 + 0.5 - CENTER.1;
            let coverage = RADIUS + 0.5 - dx.hypot(dy);
            blend(&mut rgba, x, y, [230, 48, 48], coverage);
        }
    }
    rgba
}

/// The icon of the GRKit tab of MENU: "GRK" cut out of a solid block, as the
/// triangle of the native Playback icon. The block has the shades of the native
/// tab icons, gray, white for the current tab, and black on the yellow mark of
/// the focus. Only its pixels are opaque.
pub fn tab_pixels(state: TabIcon) -> Vec<u8> {
    // The columns and rows of the block.
    const COLUMNS: std::ops::Range<i32> = 2..38;
    const ROWS: std::ops::Range<i32> = 7..33;
    const SIZE: f32 = 23.0;
    const WIDTH: f32 = 31.0;
    const TALL: f32 = 1.2;
    let (ground, ink) = match state {
        TabIcon::Current => ([0, 0, 0], 255),
        TabIcon::Focused => ([255, 225, 0], 0),
        TabIcon::Other => ([0, 0, 0], 80),
    };
    let mut letters = [0, 0, 0, 255].repeat(40 * 40);
    tall_text(&mut letters, "GRK", SIZE, WIDTH, 20.0, 255, TALL);
    let ground = [ground[0], ground[1], ground[2], 255];
    let mut rgba = ground.repeat(40 * 40);
    for y in ROWS {
        for x in COLUMNS {
            let side = (x == COLUMNS.start || x == COLUMNS.end - 1) as u8;
            let edge = (y == ROWS.start || y == ROWS.end - 1) as u8;
            // Round corners, as the native block has them.
            let block = if side + edge == 2 { 0.25 } else { 1.0 };
            let letter = f32::from(letters[(y as usize * 40 + x as usize) * 4]) / 255.0;
            blend(&mut rgba, x, y, gray(ink), block * (1.0 - letter));
        }
    }
    for pixel in rgba.as_chunks_mut::<4>().0 {
        if *pixel == ground {
            pixel.fill(0);
        }
    }
    rgba
}

/// The states of the icon of the GRKit tab, in the order of their slots.
#[derive(Clone, Copy)]
pub enum TabIcon {
    Current,
    Focused,
    Other,
}

/// The Update row of the MOD page: an arrow down into a tray, as a new
/// version comes to the camera.
pub fn update_pixels() -> Vec<u8> {
    const SAMPLES: i32 = 8;
    let inside = |x: f32, y: f32| {
        let shaft = (x - 20.0).abs() <= 1.75 && (9.0..=20.0).contains(&y);
        let head = (17.0..=25.5).contains(&y) && (x - 20.0).abs() <= 25.5 - y;
        let tray = (9.5..=30.5).contains(&x) && (28.0..=30.5).contains(&y);
        let sides =
            ((x - 10.75).abs() <= 1.25 || (x - 29.25).abs() <= 1.25) && (24.0..=30.5).contains(&y);
        shaft || head || tray || sides
    };
    let mut rgba = background();
    for y in 3..37 {
        for x in 2..38 {
            let mut covered = 0;
            for b in 0..SAMPLES {
                for a in 0..SAMPLES {
                    let sx = x as f32 + (a as f32 + 0.5) / SAMPLES as f32;
                    let sy = y as f32 + (b as f32 + 0.5) / SAMPLES as f32;
                    covered += i32::from(inside(sx, sy));
                }
            }
            blend(
                &mut rgba,
                x,
                y,
                gray(255),
                covered as f32 / (SAMPLES * SAMPLES) as f32,
            );
        }
    }
    rgba
}

/// The width and the height of a label of the manual focus distance scale.
pub const SCALE_LABEL_WIDTH: usize = 30;
pub const SCALE_LABEL_HEIGHT: usize = 20;

/// The scale labels are pixel art in the style of the native ones: white
/// strokes three pixels wide in a one-pixel black edge, on a transparent
/// label. A digit fills rows 1 to 18. These are the white pixels.
const SCALE_ONE: [&str; 18] = [
    "..###", ".####", "#####", "#####", "..###", "..###", "..###", "..###", "..###", "..###",
    "..###", "..###", "..###", "..###", "..###", "..###", "..###", "..###",
];
const SCALE_SIX: [&str; 18] = [
    "...#####...",
    "..########.",
    ".####...###",
    ".###.......",
    "###........",
    "###........",
    "###.#####..",
    "##########.",
    "####...####",
    "###.....###",
    "###.....###",
    "###.....###",
    "###.....###",
    "###.....###",
    "####...####",
    ".#########.",
    "..#######..",
    "...#####...",
];
/// "ft", the unit, centered as the native unit "m": its x-height from
/// row 3, its baseline at row 16, and the ascenders from row 1.
const SCALE_FEET: [&str; 16] = [
    "...#####.........",
    "..######..###....",
    "..###.....###....",
    "..###.....###....",
    "########.#######.",
    "########.#######.",
    "..###.....###....",
    "..###.....###....",
    "..###.....###....",
    "..###.....###....",
    "..###.....###....",
    "..###.....###....",
    "..###.....###....",
    "..###.....###....",
    "..###.....######.",
    "..###......#####.",
];

/// A scale label of `glyphs`, each the white pixels from (column, row).
fn scale_label(glyphs: &[(&[&str], usize, usize)]) -> Vec<u8> {
    let (width, height) = (SCALE_LABEL_WIDTH, SCALE_LABEL_HEIGHT);
    let mut white = vec![false; width * height];
    for &(rows, column, top) in glyphs {
        for (y, row) in rows.iter().enumerate() {
            for (x, pixel) in row.bytes().enumerate() {
                if pixel == b'#' {
                    white[(top + y) * width + column + x] = true;
                }
            }
        }
    }
    let mut rgba = vec![0; width * height * 4];
    for y in 0..height {
        for x in 0..width {
            let near = (y.saturating_sub(1)..=(y + 1).min(height - 1)).any(|ny| {
                (x.saturating_sub(1)..=(x + 1).min(width - 1)).any(|nx| white[ny * width + nx])
            });
            if near {
                let shade = if white[y * width + x] { 255 } else { 0 };
                rgba[(y * width + x) * 4..][..4].copy_from_slice(&[shade, shade, shade, 255]);
            }
        }
    }
    rgba
}

/// "16" of the scale in feet, where the native scale in meters has 5. Its
/// digits take the places of those of the native "10" of the camera: the 1
/// from column `one`, the second digit ten columns later.
pub fn scale_sixteen_pixels(one: usize) -> Vec<u8> {
    scale_label(&[(&SCALE_ONE, one, 1), (&SCALE_SIX, one + 10, 1)])
}

/// "ft", the unit of the scale in feet, where the native scale has "m".
pub fn scale_feet_pixels() -> Vec<u8> {
    scale_label(&[(&SCALE_FEET, 7, 1)])
}

/// The Fn hint of a row where Fn turns a setting to its next value: a
/// clockwise open circle arrow, white with a black edge on a transparent
/// tile, as the native settings icon of the Fn hint has it. The arrow has a
/// gap at the top right and its head at the top, pointing right.
pub fn rotate_pixels() -> Vec<u8> {
    // 4 x 4 samples in each pixel. The black edge is the white shape grown
    // by EDGE samples.
    const SAMPLES: usize = 4;
    const SIDE: usize = 40 * SAMPLES;
    const EDGE: i32 = 5;
    const CENTER: (f32, f32) = (20.0, 21.0);
    const RADIUS: f32 = 11.0;
    const HALF_WIDTH: f32 = 2.0;
    // The arc runs clockwise (y down) from START to END degrees.
    const START: f32 = -15.0;
    const END: f32 = 268.0;
    const HEAD: f32 = 6.5;
    let end = END.to_radians();
    let tip = (CENTER.0 + RADIUS * end.cos(), CENTER.1 + RADIUS * end.sin());
    let (along, across) = ((-end.sin(), end.cos()), (end.cos(), end.sin()));
    let head = [
        (tip.0 + along.0 * HEAD, tip.1 + along.1 * HEAD),
        (
            tip.0 + across.0 * HEAD - along.0 * 0.5,
            tip.1 + across.1 * HEAD - along.1 * 0.5,
        ),
        (
            tip.0 - across.0 * HEAD - along.0 * 0.5,
            tip.1 - across.1 * HEAD - along.1 * 0.5,
        ),
    ];
    let in_head = |x: f32, y: f32| {
        let side = |(x1, y1): (f32, f32), (x2, y2): (f32, f32)| {
            (x2 - x1) * (y - y1) - (y2 - y1) * (x - x1)
        };
        let s = [
            side(head[0], head[1]),
            side(head[1], head[2]),
            side(head[2], head[0]),
        ];
        s.iter().all(|v| *v >= 0.0) || s.iter().all(|v| *v <= 0.0)
    };
    let mut white = vec![false; SIDE * SIDE];
    for j in 0..SIDE {
        for i in 0..SIDE {
            let (x, y) = (
                (i as f32 + 0.5) / SAMPLES as f32,
                (j as f32 + 0.5) / SAMPLES as f32,
            );
            let (dx, dy) = (x - CENTER.0, y - CENTER.1);
            let mut angle = dy.atan2(dx).to_degrees();
            while angle < START {
                angle += 360.0;
            }
            let on_arc = ((dx * dx + dy * dy).sqrt() - RADIUS).abs() <= HALF_WIDTH && angle <= END;
            white[j * SIDE + i] = on_arc || in_head(x, y);
        }
    }
    let mut edge = vec![false; SIDE * SIDE];
    for j in 0..SIDE as i32 {
        for i in 0..SIDE as i32 {
            if !white[j as usize * SIDE + i as usize] {
                continue;
            }
            for dy in -EDGE..=EDGE {
                for dx in -EDGE..=EDGE {
                    let (x, y) = (i + dx, j + dy);
                    if dx * dx + dy * dy <= EDGE * EDGE
                        && (0..SIDE as i32).contains(&x)
                        && (0..SIDE as i32).contains(&y)
                    {
                        edge[y as usize * SIDE + x as usize] = true;
                    }
                }
            }
        }
    }
    // Alpha is binary: a pixel that the edge covers at least half is opaque,
    // and its shade is the white share of the covered samples.
    let mut rgba = vec![0; 40 * 40 * 4];
    for y in 0..40 {
        for x in 0..40 {
            let (mut w, mut e) = (0, 0);
            for b in 0..SAMPLES {
                for a in 0..SAMPLES {
                    let at = (y * SAMPLES + b) * SIDE + x * SAMPLES + a;
                    w += usize::from(white[at]);
                    e += usize::from(edge[at]);
                }
            }
            if 2 * e >= SAMPLES * SAMPLES {
                dot(&mut rgba, x, y, ((255 * w + e / 2) / e) as u8);
            }
        }
    }
    rgba
}

/// Mark a list tile as Off, as the native Off icons do: dim the drawing
/// halfway to the body shade, then draw a white line with a black edge on
/// the diagonal x = y, from the top left to the bottom right of the frame.
/// Both have square ends, and the black edge passes the white ends. The
/// widths and the 16 x 16 samples of each pixel reproduce the shades of the
/// native Off icons. The line stops 1.5 pixels shorter at each end than the
/// native one, clear of the frame corners.
pub fn strike(rgba: &mut [u8]) {
    // Half widths across the line, and the ends along it, as (x + y) / 2.
    const WHITE: (f32, f32, f32) = (1.55, 5.25, 34.75);
    const BLACK: (f32, f32, f32) = (2.83, 4.2, 35.8);
    /// Body fill of the gray list tile (`background`).
    const TILE_BODY: u8 = 51;
    let inside = |(half, start, end): (f32, f32, f32), x: f32, y: f32| {
        (x - y).abs() / std::f32::consts::SQRT_2 <= half && (start..=end).contains(&((x + y) / 2.0))
    };
    for y in 3..37 {
        for x in 2..38 {
            let at = (y * 40 + x) * 4;
            for channel in &mut rgba[at..at + 3] {
                if *channel > TILE_BODY {
                    *channel = TILE_BODY + (*channel - TILE_BODY) / 2;
                }
            }
            let (mut white, mut black) = (0u32, 0u32);
            for sample in 0..256 {
                let sx = x as f32 + ((sample % 16) as f32 + 0.5) / 16.0;
                let sy = y as f32 + ((sample / 16) as f32 + 0.5) / 16.0;
                white += u32::from(inside(WHITE, sx, sy));
                black += u32::from(inside(BLACK, sx, sy));
            }
            if black == 0 {
                continue;
            }
            let (white, black) = (white as f32 / 256.0, black as f32 / 256.0);
            for channel in &mut rgba[at..at + 3] {
                *channel = (f32::from(*channel) * (1.0 - black) + 255.0 * white).round() as u8;
            }
        }
    }
}

/// The live-view labels in label order. The list only grows: a module names
/// a label by its index, so a released label keeps it
/// (`tests/effects.rs: released_labels_keep_their_index`). The load cue, then
/// the Framing ratios of 1.6.0 in value order (capture area n has label n),
/// then the sign of Date Imprint (LABEL_DATE in runtime/sdk/grkit.h), then
/// its formats in Date Imprint STYLE order (label LABEL_DATE + STYLE): the
/// order of year, month, and day, and HM when the time prints. Then the crop
/// badges (`crop_badge`): 40 and 70 mm of a 28 mm lens, then 57 and 100 mm of
/// the 40 mm lens of GR IIIx (runtime/crop.h: LABEL_CROP). Then the labels
/// that came later, such as a later Framing ratio, and the crop badges of
/// the crops that the camera has too (`CAMERA_CROP_BADGES`). The label of
/// each ratio is `aspect::label_index` (FRAMING_RATIO_LABELS).
/// The last two are the other texts of the load cue (runtime/core.h:
/// LABEL_UPDATE_READY, LABEL_UPDATE_RESTART).
pub const OVERLAY_LABELS: [&str; 24] = [
    "GRKit Loaded",
    "XPan",
    "16:9",
    "4:3",
    "2.35",
    "1:1",
    "5:4",
    "7:6",
    "DATE",
    "YMD",
    "YMD HM",
    "MDY",
    "DMY",
    "DMY HM",
    "40mm",
    "70mm",
    "57mm",
    "100mm",
    "3:4",
    "35mm",
    "50mm",
    "71mm",
    "GRKit Update Ready",
    "Restart Camera",
];
/// The badges of the crops that the camera has too, so that each crop shows
/// the same badge: 35 and 50 mm of a 28 mm lens, and 50 and 71 mm of GR IIIx
/// (runtime/crop.h: LABEL_CROP_CAMERA).
pub const CAMERA_CROP_BADGES: [&str; 3] = ["35mm", "50mm", "71mm"];
/// The index of the first of them.
pub fn camera_crop_badges() -> usize {
    OVERLAY_LABELS
        .windows(CAMERA_CROP_BADGES.len())
        .position(|labels| labels == CAMERA_CROP_BADGES)
        .expect("the labels hold the crop badges of the camera's crops")
}
/// The labels that a module can name by index: the live-view text before
/// the crop badges, which only the core draws. A module names a later
/// Framing ratio through its value (`label = "ratio"`).
pub const MODULE_LABELS: usize = 14;
/// The crop badges follow the labels that a module can name.
pub const CROP_BADGES: usize = 4;
const _: () = assert!(OVERLAY_LABELS.len() >= MODULE_LABELS + CROP_BADGES);
/// The width of the black outline around the text. The native live-view text
/// has one black pixel around the gray edge of each stroke, and keeps the
/// gaps between characters transparent.
pub const OVERLAY_OUTLINE: usize = 1;
/// The capital height of the native live-view text, such as the focus
/// distance "2.5m".
pub const OVERLAY_CAPITAL: usize = 24;
/// Rows above the capitals for ascenders and round overshoot, such as the d
/// and the G of "GRKit Loaded", and rows below the baseline for overshoot.
const OVERLAY_ABOVE: usize = 2;
const OVERLAY_BELOW: usize = 1;
/// The height of each label: the capitals, the rows above and below them,
/// and the outline.
pub const OVERLAY_LABEL_HEIGHT: usize =
    OVERLAY_ABOVE + OVERLAY_CAPITAL + OVERLAY_BELOW + 2 * OVERLAY_OUTLINE;
/// Roboto Condensed Light, an instance of Roboto Condensed 3.008 at weight 300
/// with the ASCII characters only, SIL Open Font License 1.1
/// (`assets/RobotoCondensed-LICENSE.txt`). Its shapes and weight are close
/// to those of the native live-view text.
const OVERLAY_FONT: &[u8] = include_bytes!("../assets/RobotoCondensed-Light.ttf");
/// The native text is narrower than Roboto Condensed: its digits are about 13
/// pixels wide.
const OVERLAY_CONDENSE: f32 = 0.87;
/// The native text has more space between its characters.
const OVERLAY_TRACKING: f32 = 3.0;

/// The capital heights of a Date Imprint format that prints the time: the
/// date on the first line, HM on a smaller second line. The two lines,
/// with their outline, are as high as the marks of a status-row icon, such
/// as Grain or Bloom: 36 rows. A format without the time is one line of the
/// ratio size, as high as XPan.
const OVERLAY_DATE_CAPITAL: usize = 17;
const OVERLAY_TIME_CAPITAL: usize = 13;
/// Rows between the date line and the time line. Fewer rows let the
/// outlines of the two lines touch.
const OVERLAY_LINE_GAP: usize = 4;
/// The height of a two-line label: the marks of a status-row icon, 36 rows
/// with the outline, and the rows above and below the capitals.
pub const OVERLAY_TWO_LINE_HEIGHT: usize = OVERLAY_ABOVE + 36 + OVERLAY_BELOW;
const _: () = assert!(
    OVERLAY_DATE_CAPITAL + OVERLAY_LINE_GAP + OVERLAY_TIME_CAPITAL + 2 * OVERLAY_OUTLINE == 36
);
/// The tracking of the time line. Tracking that scales with its small
/// capitals merges the outlines of H and M.
const OVERLAY_TIME_TRACKING: f32 = 3.0;

/// The lines of label `index` with their capital heights and tracking. The
/// tracking of the date line scales with its capitals.
fn overlay_lines(index: usize) -> Vec<(&'static str, usize, f32)> {
    let label = OVERLAY_LABELS[index];
    let date = OVERLAY_LABELS
        .iter()
        .position(|candidate| *candidate == "DATE")
        .expect("the labels have DATE");
    match label.split_once(' ') {
        Some((date_line, time)) if index > date && time == "HM" => vec![
            (
                date_line,
                OVERLAY_DATE_CAPITAL,
                OVERLAY_TRACKING * OVERLAY_DATE_CAPITAL as f32 / OVERLAY_CAPITAL as f32,
            ),
            (time, OVERLAY_TIME_CAPITAL, OVERLAY_TIME_TRACKING),
        ],
        _ => vec![(label, OVERLAY_CAPITAL, OVERLAY_TRACKING)],
    }
}

/// The text coverage of label `index`: its width, its height, then one
/// coverage value for each pixel, row by row. Each line is centered, its
/// capitals start below the outline and `OVERLAY_ABOVE` rows, and its tracking
/// comes from `overlay_lines`. A one-line label is `OVERLAY_LABEL_HEIGHT`
/// high, and a two-line label `OVERLAY_TWO_LINE_HEIGHT`.
fn overlay_coverage(index: usize) -> (usize, usize, Vec<f32>) {
    let font = FontRef::try_from_slice(OVERLAY_FONT).expect("embedded font is valid");
    let unit = font
        .outline_glyph(font.glyph_id('H').with_scale(100.0))
        .expect("the font has H")
        .px_bounds()
        .height()
        / 100.0;
    let mut lines = Vec::new();
    for (text, capital, tracking) in overlay_lines(index) {
        let size = capital as f32 / unit;
        let scale = PxScale {
            x: size * OVERLAY_CONDENSE,
            y: size,
        };
        let scaled = font.as_scaled(scale);
        let mut caret = 0.0;
        let mut previous = None;
        let mut outlines = Vec::new();
        for character in text.chars() {
            let id = scaled.glyph_id(character);
            if let Some(previous) = previous {
                caret += scaled.kern(previous, id);
            }
            outlines
                .extend(font.outline_glyph(id.with_scale_and_position(scale, point(caret, 0.0))));
            caret += scaled.h_advance(id) + tracking;
            previous = Some(id);
        }
        let bounds = outlines
            .iter()
            .map(|outline| outline.px_bounds())
            .reduce(|a, b| Rect {
                min: point(a.min.x.min(b.min.x), a.min.y.min(b.min.y)),
                max: point(a.max.x.max(b.max.x), a.max.y.max(b.max.y)),
            })
            .expect("a label has outlines");
        lines.push((outlines, bounds, capital));
    }
    let text_width = |bounds: &Rect| bounds.width().ceil() as usize;
    let width = lines
        .iter()
        .map(|(_, bounds, _)| text_width(bounds))
        .max()
        .unwrap()
        + 2 * OVERLAY_OUTLINE;
    // A text with a descender, such as the p of "GRKit Update Ready", has rows
    // below the baseline for it. The other labels keep their height.
    let descender = OVERLAY_LABELS[index].contains(['g', 'j', 'p', 'q', 'y']);
    let below = if descender {
        let (_, bounds, _) = lines.last().expect("a label has a line");
        OVERLAY_BELOW + bounds.max.y.max(0.0).ceil() as usize
    } else {
        OVERLAY_BELOW
    };
    let height = 2 * OVERLAY_OUTLINE
        + OVERLAY_ABOVE
        + lines.iter().map(|(_, _, capital)| capital).sum::<usize>()
        + OVERLAY_LINE_GAP * (lines.len() - 1)
        + below;
    let mut coverage = vec![0f32; width * height];
    let mut top = OVERLAY_OUTLINE + OVERLAY_ABOVE;
    for (outlines, bounds, capital) in lines {
        // Whole-pixel offsets keep vertical and horizontal stems sharp. The
        // baseline is the row after the capitals.
        let center = (width - 2 * OVERLAY_OUTLINE - text_width(&bounds)) / 2;
        let dx = (OVERLAY_OUTLINE + center) as i32 - bounds.min.x.floor() as i32;
        let dy = (top + capital) as i32;
        for outline in outlines {
            let origin = outline.px_bounds().min;
            outline.draw(|x, y, value| {
                let (x, y) = (
                    origin.x as i32 + x as i32 + dx,
                    origin.y as i32 + y as i32 + dy,
                );
                if (0..width as i32).contains(&x) && (0..height as i32).contains(&y) {
                    let cell = &mut coverage[y as usize * width + x as usize];
                    *cell = (*cell + value).min(1.0);
                }
            });
        }
        top += capital + OVERLAY_LINE_GAP;
    }
    (width, height, coverage)
}

/// The width, the height, and the pixels of label `index`: 0 where the label is
/// transparent, else the gray of
/// an opaque pixel, 1 for the black outline and up to 255 for white text.
/// Text edges blend toward the outline.
fn overlay_label(index: usize) -> (usize, usize, Vec<u8>) {
    let (width, height, coverage) = overlay_coverage(index);
    (width, height, outlined_text(width, height, coverage))
}

/// The pixels of text coverage with the outline of the live-view text: 0
/// where the text is transparent, 1 for the black outline, and up to 255 for
/// white text.
fn outlined_text(width: usize, height: usize, coverage: Vec<f32>) -> Vec<u8> {
    // The rasterizer leaves tiny coverage between overlapping contours, so
    // only coverage that rounds to a gray counts as text.
    let coverage: Vec<f32> = coverage
        .into_iter()
        .map(|value| if value * 255.0 < 0.5 { 0.0 } else { value })
        .collect();
    let radius = OVERLAY_OUTLINE as i32;
    let inked = |x: i32, y: i32| {
        (0..width as i32).contains(&x)
            && (0..height as i32).contains(&y)
            && coverage[y as usize * width + x as usize] > 0.0
    };
    let mut pixels = vec![0u8; width * height];
    for y in 0..height as i32 {
        for x in 0..width as i32 {
            let value = coverage[y as usize * width + x as usize];
            // A round outline: each pixel within the radius of the text.
            let outlined = (-radius..=radius).any(|oy| {
                (-radius..=radius)
                    .any(|ox| ox * ox + oy * oy <= radius * radius + 1 && inked(x + ox, y + oy))
            });
            pixels[y as usize * width + x as usize] = if value > 0.0 {
                ((value * 255.0).round() as u8).max(1)
            } else if outlined {
                1
            } else {
                0
            };
        }
    }
    pixels
}

/// The characters of the glyph table after the labels: printable ASCII,
/// from the space to the tilde. The live view writes text of any of these
/// with the glyphs, such as the settings of a recipe in ADJ.
pub const OVERLAY_GLYPHS: std::ops::RangeInclusive<char> = ' '..='~';
/// The number of glyphs.
pub const OVERLAY_GLYPH_COUNT: usize = 95;
const _: () = assert!(OVERLAY_GLYPH_COUNT == '~' as usize - ' ' as usize + 1);
/// The capital height of a glyph: one size smaller than the labels, as the
/// date line of a Date Imprint format with the time.
pub const OVERLAY_GLYPH_CAPITAL: usize = OVERLAY_DATE_CAPITAL;
/// Rows above the capitals for the marks that rise higher, such as those of
/// $ and |, and below the baseline for the descenders, such as those of g, y,
/// and the parentheses.
pub const OVERLAY_GLYPH_ABOVE: usize = 3;
const OVERLAY_GLYPH_BELOW: usize = 6;
/// The height of each glyph: the outline, the rows above the capitals, the
/// capitals, the descenders, and the outline. Each glyph has its baseline
/// on the same row, so a line of glyphs needs no other alignment.
pub const OVERLAY_GLYPH_HEIGHT: usize =
    2 * OVERLAY_OUTLINE + OVERLAY_GLYPH_ABOVE + OVERLAY_GLYPH_CAPITAL + OVERLAY_GLYPH_BELOW;

/// The small glyphs after the glyphs: printable ASCII again, with a capital
/// height of `OVERLAY_SMALL_CAPITAL`, for the names of the settings above
/// their values on the View page of a recipe.
pub const OVERLAY_SMALL_CAPITAL: usize = 12;
const OVERLAY_SMALL_ABOVE: usize = 2;
const OVERLAY_SMALL_BELOW: usize = 4;
/// The height of each small glyph, as `OVERLAY_GLYPH_HEIGHT` of the glyphs.
pub const OVERLAY_SMALL_HEIGHT: usize =
    2 * OVERLAY_OUTLINE + OVERLAY_SMALL_ABOVE + OVERLAY_SMALL_CAPITAL + OVERLAY_SMALL_BELOW;

/// The width, the height, and the pixels of the glyph of `character`, as
/// `overlay_label` gives them, with the capitals `capital` pixels high and
/// `above` and `below` rows around them. The width is the advance of the
/// character with the tracking of its size, and the outline on each side:
/// text puts the next glyph `width - 2 * OVERLAY_OUTLINE` pixels to the
/// right, so the outlines of two glyphs share their columns.
fn overlay_glyph(
    character: char,
    capital: usize,
    above: usize,
    below: usize,
) -> (usize, usize, Vec<u8>) {
    let font = FontRef::try_from_slice(OVERLAY_FONT).expect("embedded font is valid");
    let unit = font
        .outline_glyph(font.glyph_id('H').with_scale(100.0))
        .expect("the font has H")
        .px_bounds()
        .height()
        / 100.0;
    let size = capital as f32 / unit;
    let scale = PxScale {
        x: size * OVERLAY_CONDENSE,
        y: size,
    };
    let tracking = OVERLAY_TRACKING * capital as f32 / OVERLAY_CAPITAL as f32;
    let scaled = font.as_scaled(scale);
    let id = scaled.glyph_id(character);
    let advance = (scaled.h_advance(id) + tracking).round() as usize;
    let width = advance + 2 * OVERLAY_OUTLINE;
    let height = 2 * OVERLAY_OUTLINE + above + capital + below;
    let baseline = (OVERLAY_OUTLINE + above + capital) as f32;
    let mut coverage = vec![0f32; width * height];
    // Half of the tracking on each side keeps the glyph centered in its advance.
    let left = (OVERLAY_OUTLINE as f32 + tracking / 2.0).round();
    if let Some(outline) =
        font.outline_glyph(id.with_scale_and_position(scale, point(left, baseline)))
    {
        let origin = outline.px_bounds().min;
        outline.draw(|x, y, value| {
            let (x, y) = (origin.x as i32 + x as i32, origin.y as i32 + y as i32);
            if (0..width as i32).contains(&x) && (0..height as i32).contains(&y) {
                let cell = &mut coverage[y as usize * width + x as usize];
                *cell = (*cell + value).min(1.0);
            }
        });
    }
    (width, height, outlined_text(width, height, coverage))
}

/// The caption glyphs after the small glyphs: the characters of a recipe
/// tile caption (`CAPTION_CHARACTERS`), in the bold text of the list tile
/// captions. Each pixel is the coverage of the text, 0 to 255, with no
/// outline: the tile blends its caption gray over its fill by it.
pub const CAPTION_CHARACTERS: &[u8] = b"0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ";
/// The size of the caption text, as the list tiles with a caption have it.
const CAPTION_SIZE: f32 = 14.0;
/// The height of each caption glyph, and the row of its baseline: a caption
/// writes its glyphs with their top row at the baseline of the tile caption
/// minus `CAPTION_GLYPH_BASELINE`.
pub const CAPTION_GLYPH_HEIGHT: usize = 13;
pub const CAPTION_GLYPH_BASELINE: usize = 11;
/// The baseline of the caption on a list tile.
pub const CAPTION_BASELINE: usize = 33;
/// The caption gray and the fill of a list tile (`background`).
pub const CAPTION_INK: u8 = 255;
pub const TILE_FILL: u8 = 51;

fn caption_glyph(character: u8) -> (usize, usize, Vec<u8>) {
    let font = FontRef::try_from_slice(FONT).expect("embedded font is valid");
    let scaled = font.as_scaled(PxScale::from(CAPTION_SIZE));
    let id = scaled.glyph_id(char::from(character));
    let width = scaled.h_advance(id).round() as usize;
    let height = CAPTION_GLYPH_HEIGHT;
    let mut coverage = vec![0u8; width * height];
    if let Some(outline) = font.outline_glyph(
        id.with_scale_and_position(scaled.scale(), point(0.0, CAPTION_GLYPH_BASELINE as f32)),
    ) {
        let origin = outline.px_bounds().min;
        outline.draw(|x, y, value| {
            let (x, y) = (origin.x as i32 + x as i32, origin.y as i32 + y as i32);
            if (0..width as i32).contains(&x) && (0..height as i32).contains(&y) {
                let cell = &mut coverage[y as usize * width + x as usize];
                *cell = cell.saturating_add((value * 255.0).round() as u8);
            }
        });
    }
    (width, height, coverage)
}

/// The digits of Battery Percentage after the caption glyphs, in the bold text
/// with the outline of the live-view text (`runtime/battery_percent.h`).
pub const BATTERY_DIGITS: usize = 10;
/// Its capitals are about 18 pixels high: as high as the inside of the icon.
const BATTERY_DIGIT_SIZE: f32 = 25.0;
/// The height of each digit, and the row of its baseline.
pub const BATTERY_DIGIT_HEIGHT: usize = 20;
const BATTERY_DIGIT_BASELINE: usize = 19;

fn battery_digit(digit: u8) -> (usize, usize, Vec<u8>) {
    let font = FontRef::try_from_slice(FONT).expect("embedded font is valid");
    let scaled = font.as_scaled(PxScale::from(BATTERY_DIGIT_SIZE));
    let id = scaled.glyph_id(char::from(b'0' + digit));
    let width = scaled.h_advance(id).round() as usize + 2 * OVERLAY_OUTLINE;
    let height = BATTERY_DIGIT_HEIGHT;
    let mut coverage = vec![0f32; width * height];
    if let Some(outline) = font.outline_glyph(id.with_scale_and_position(
        scaled.scale(),
        point(OVERLAY_OUTLINE as f32, BATTERY_DIGIT_BASELINE as f32),
    )) {
        let origin = outline.px_bounds().min;
        outline.draw(|x, y, value| {
            let (x, y) = (origin.x as i32 + x as i32, origin.y as i32 + y as i32);
            if (0..width as i32).contains(&x) && (0..height as i32).contains(&y) {
                let cell = &mut coverage[y as usize * width + x as usize];
                *cell = (*cell + value).min(1.0);
            }
        });
    }
    (width, height, outlined_text(width, height, coverage))
}

/// The tile of a recipe in the lists of ADJ, before its caption: the list
/// frame and the stacked cards of the Recipes module, small, above the place
/// of the caption. The core writes the abbreviation of the name of the
/// recipe below the cards (runtime/recipe_card.h).
pub fn recipe_card_pixels() -> Vec<u8> {
    let mut rgba = background();
    // Three cards, each a gray frame around a dark fill, the front one low
    // and left: the symbol with caption of the list tiles keeps rows 5 to
    // 20 for its symbol.
    for (left, top) in [(17usize, 5usize), (14, 7), (11, 9)] {
        for y in top..top + 11 {
            for x in left..left + 13 {
                let edge = x == left || x == left + 12 || y == top || y == top + 10;
                dot(&mut rgba, x, y, if edge { 210 } else { 17 });
            }
        }
    }
    rgba
}

/// A crop badge: the size and the grays of the camera's own crop badge,
/// which the live view shows at its right for a crop of the camera. The
/// core draws the badge of each crop, so that they have one look. A
/// 1-pixel border, a dark fill, the focal length in bold digits as high as
/// `BADGE_CAPITAL`, and "mm" with letters as high as `BADGE_X_HEIGHT` on the
/// same baseline, centered.
const BADGE_WIDTH: usize = 56;
const BADGE_HEIGHT: usize = 20;
const BADGE_BORDER: u8 = 128;
const BADGE_FILL: u8 = 53;
const BADGE_CAPITAL: f32 = 14.0;
const BADGE_X_HEIGHT: f32 = 8.0;
/// The row after the capitals.
const BADGE_BASELINE: f32 = 17.0;
/// The native badge letters are wider than Roboto Condensed Bold.
const BADGE_STRETCH: f32 = 1.2;
/// Pixels added between the digits, and between the digits and "mm".
const BADGE_TRACKING: f32 = 0.0;
const BADGE_GAP: f32 = 2.0;
/// The text stays inside the border with a margin of at least this.
const BADGE_MARGIN: usize = 3;

/// The pixels of crop badge `text`, such as "40mm" (`OVERLAY_LABELS`).
fn crop_badge(text: &str) -> (usize, usize, Vec<u8>) {
    let font = FontRef::try_from_slice(FONT).expect("embedded font is valid");
    let height_of = |character: char| {
        font.outline_glyph(font.glyph_id(character).with_scale(100.0))
            .expect("the font has the character")
            .px_bounds()
            .height()
            / 100.0
    };
    let digits = text.trim_end_matches("mm");
    // The parts: the digits at their capital height, then "mm" at its
    // x-height, each as glyphs with their advance from the start.
    let parts = [
        (digits, BADGE_CAPITAL / height_of('0')),
        ("mm", BADGE_X_HEIGHT / height_of('x')),
    ];
    let mut glyphs = Vec::new();
    let mut caret = 0.0;
    for (index, (part, size)) in parts.into_iter().enumerate() {
        if index > 0 {
            caret += BADGE_GAP;
        }
        let scaled = font.as_scaled(PxScale {
            x: size * BADGE_STRETCH,
            y: size,
        });
        for (n, character) in part.chars().enumerate() {
            let id = scaled.glyph_id(character);
            if n > 0 && index == 0 {
                caret += BADGE_TRACKING;
            }
            glyphs.push((id, size, caret));
            caret += scaled.h_advance(id);
        }
    }
    // Condense a text wider than the inside of the border.
    let room = (BADGE_WIDTH - 2 - 2 * BADGE_MARGIN) as f32;
    let condense = (room / caret).min(1.0);
    let width = caret * condense;
    let left = 1.0 + ((BADGE_WIDTH - 2) as f32 - width) / 2.0;
    let mut coverage = vec![0f32; BADGE_WIDTH * BADGE_HEIGHT];
    for (id, size, x) in glyphs {
        let scale = PxScale {
            x: size * BADGE_STRETCH * condense,
            y: size,
        };
        let position = point((left + x * condense).round(), BADGE_BASELINE);
        if let Some(outline) = font.outline_glyph(id.with_scale_and_position(scale, position)) {
            let origin = outline.px_bounds().min;
            outline.draw(|x, y, value| {
                let (x, y) = (origin.x as i32 + x as i32, origin.y as i32 + y as i32);
                if (1..BADGE_WIDTH as i32 - 1).contains(&x)
                    && (1..BADGE_HEIGHT as i32 - 1).contains(&y)
                {
                    let cell = &mut coverage[y as usize * BADGE_WIDTH + x as usize];
                    *cell = (*cell + value).min(1.0);
                }
            });
        }
    }
    let mut pixels = vec![BADGE_FILL; BADGE_WIDTH * BADGE_HEIGHT];
    for y in 0..BADGE_HEIGHT {
        for x in 0..BADGE_WIDTH {
            let at = y * BADGE_WIDTH + x;
            pixels[at] = if y == 0 || y == BADGE_HEIGHT - 1 || x == 0 || x == BADGE_WIDTH - 1 {
                BADGE_BORDER
            } else {
                (f32::from(BADGE_FILL) + coverage[at] * f32::from(255 - BADGE_FILL)).round() as u8
            };
        }
    }
    (BADGE_WIDTH, BADGE_HEIGHT, pixels)
}

/// The label table that the installer copies after the menu text
/// (`GRKIT_LABELS` in `runtime/abi.h`): the labels, then the glyphs of
/// `OVERLAY_GLYPHS`, the small glyphs of the same characters, the caption
/// glyphs of `CAPTION_CHARACTERS`, and the digits of Battery Percentage. For entry n, a u16 width, a u16 height, and the u32
/// offset of its rows at 8 n, then the rows of each entry (`overlay_label`,
/// `overlay_glyph`). Each row holds only its drawn pixels: a u8 span
/// count, then for each span a u16 first column, a u16 length, and its
/// pixels. A full redraw of the live view paints the labels, so it skips
/// the transparent pixels without a test for each. The live view draws them
/// as its own text: white with a black outline, without a background.
pub fn overlay_labels() -> Vec<u8> {
    let small = OVERLAY_LABELS.len() + OVERLAY_GLYPH_COUNT;
    let captions = small + OVERLAY_GLYPH_COUNT;
    let digits = captions + CAPTION_CHARACTERS.len();
    let entries = digits + BATTERY_DIGITS;
    let mut table = vec![0; entries * 8];
    for index in 0..entries {
        let (width, height, pixels) = if let Some(digit) = index.checked_sub(digits) {
            battery_digit(digit as u8)
        } else if let Some(caption) = index.checked_sub(captions) {
            caption_glyph(CAPTION_CHARACTERS[caption])
        } else if let Some(glyph) = index.checked_sub(small) {
            overlay_glyph(
                char::from(b' ' + glyph as u8),
                OVERLAY_SMALL_CAPITAL,
                OVERLAY_SMALL_ABOVE,
                OVERLAY_SMALL_BELOW,
            )
        } else if let Some(glyph) = index.checked_sub(OVERLAY_LABELS.len()) {
            overlay_glyph(
                char::from(b' ' + glyph as u8),
                OVERLAY_GLYPH_CAPITAL,
                OVERLAY_GLYPH_ABOVE,
                OVERLAY_GLYPH_BELOW,
            )
        } else if OVERLAY_LABELS[index].ends_with("mm") {
            crop_badge(OVERLAY_LABELS[index])
        } else {
            overlay_label(index)
        };
        let offset = table.len() as u32;
        table[index * 8..index * 8 + 2].copy_from_slice(&(width as u16).to_le_bytes());
        table[index * 8 + 2..index * 8 + 4].copy_from_slice(&(height as u16).to_le_bytes());
        table[index * 8 + 4..index * 8 + 8].copy_from_slice(&offset.to_le_bytes());
        for row in pixels.chunks(width) {
            let mut spans = Vec::new();
            let mut x = 0;
            while x < width {
                if row[x] == 0 {
                    x += 1;
                    continue;
                }
                let first = x;
                while x < width && row[x] != 0 {
                    x += 1;
                }
                spans.push((first, x - first));
            }
            table.push(u8::try_from(spans.len()).expect("a label row has at most 255 spans"));
            for (first, length) in spans {
                table.extend((first as u16).to_le_bytes());
                table.extend((length as u16).to_le_bytes());
                table.extend(&row[first..first + length]);
            }
        }
    }
    // Word alignment for the next copy.
    table.resize(table.len().next_multiple_of(4), 0);
    table
}

/// Label `index` of a label table (`overlay_labels`): its width, its height,
/// and each of its pixels, 0 where it is transparent.
pub fn overlay_label_pixels(table: &[u8], index: usize) -> (usize, usize, Vec<u8>) {
    let field = |at: usize, bytes: usize| {
        (0..bytes).fold(0usize, |value, i| {
            value | usize::from(table[at + i]) << (8 * i)
        })
    };
    let (width, height, mut at) = (
        field(index * 8, 2),
        field(index * 8 + 2, 2),
        field(index * 8 + 4, 4),
    );
    let mut pixels = vec![0; width * height];
    for y in 0..height {
        let spans = usize::from(table[at]);
        at += 1;
        for _ in 0..spans {
            let (first, length) = (field(at, 2), field(at + 2, 2));
            at += 4;
            pixels[y * width + first..y * width + first + length]
                .copy_from_slice(&table[at..at + length]);
            at += length;
        }
    }
    (width, height, pixels)
}
