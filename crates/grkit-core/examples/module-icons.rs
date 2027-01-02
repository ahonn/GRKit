//! Reproduce the Glow, Grain, Dust & Scratches, Date, Framing, Crop, Guides, and Border icons and the viewfinder status icons.
//! Run from the repository root with `cargo run -p grkit-core --example module-icons`.
use ab_glyph::{point, Font, FontRef, PxScale, ScaleFont};
use anyhow::{ensure, Context, Result};
use grkit_core::{artwork, png};
use std::{f64::consts::TAU, fs, path::Path};

const SIZE: usize = 40;
const BACKGROUND: u8 = 51;
// Glow strength symbols sit above the strength steps, like the Grain dots.
const GLOW_CENTER: (f64, f64) = (20.0, 15.0);
const OUTER_RADIUS: f64 = 8.5;
const INNER_RADIUS: f64 = 5.5;
const RING_WIDTH: f64 = 2.0;
// The center light: small inside Bloom's two rings, larger inside Halation's one.
const BLOOM_LIGHT: f64 = 1.5;
const HALATION_LIGHT: f64 = 3.0;
// The part of the light of Softness that does not fade.
const SOFTNESS_CORE: f64 = 2.0;
const SAMPLES: usize = 16;

// Preserve the shared list frame and clear its text to obtain a drawing surface.
fn list_tile() -> Vec<u8> {
    let mut pixels = artwork::off_pixels();
    for y in 3..37 {
        for x in 2..38 {
            let offset = (y * SIZE + x) * 4;
            pixels[offset..offset + 4].copy_from_slice(&[BACKGROUND, BACKGROUND, BACKGROUND, 255]);
        }
    }
    pixels
}

// Bloom has two rings and Halation one, both around the same center light.
// The steps below carry the strength, so the symbol stays the same.
fn glow(bloom: bool) -> Vec<u8> {
    glow_at(bloom, GLOW_CENTER)
}

fn glow_at(bloom: bool, center: (f64, f64)) -> Vec<u8> {
    let mut pixels = list_tile();
    let radii: &[f64] = if bloom {
        &[OUTER_RADIUS, INNER_RADIUS]
    } else {
        &[OUTER_RADIUS]
    };
    let light = if bloom { BLOOM_LIGHT } else { HALATION_LIGHT };
    let top = (center.1 - OUTER_RADIUS - 3.0) as usize;
    for y in top..top + 22 {
        for x in 9..31 {
            let mut total = 0u32;
            for sy in 0..SAMPLES {
                for sx in 0..SAMPLES {
                    let dx = x as f64 + (sx as f64 + 0.5) / SAMPLES as f64 - center.0;
                    let dy = y as f64 + (sy as f64 + 0.5) / SAMPLES as f64 - center.1;
                    let radius = dx.hypot(dy);
                    let gray = if radius <= light {
                        255
                    } else if radii
                        .iter()
                        .any(|r| radius <= *r && radius >= r - RING_WIDTH)
                    {
                        240
                    } else {
                        BACKGROUND
                    };
                    total += u32::from(gray);
                }
            }
            let gray = ((total as f64 / (SAMPLES * SAMPLES) as f64).round()) as u8;
            let offset = (y * SIZE + x) * 4;
            pixels[offset..offset + 4].copy_from_slice(&[gray, gray, gray, 255]);
        }
    }
    pixels
}

// Off has no steps: the rings center in the frame, and the native Off line
// strikes them.
fn glow_off(bloom: bool) -> Vec<u8> {
    let mut pixels = glow_at(bloom, (GLOW_CENTER.0, 20.0));
    artwork::strike(&mut pixels);
    pixels
}

// Softness is one light whose edge fades away, without a ring.
fn softness_at(center: (f64, f64)) -> Vec<u8> {
    let mut pixels = list_tile();
    let top = (center.1 - OUTER_RADIUS - 3.0) as usize;
    for y in top..top + 22 {
        for x in 9..31 {
            let radius = (x as f64 + 0.5 - center.0).hypot(y as f64 + 0.5 - center.1);
            let fade = ((radius - SOFTNESS_CORE) / (OUTER_RADIUS - SOFTNESS_CORE)).clamp(0.0, 1.0);
            let light = 1.0 - fade * fade * (3.0 - 2.0 * fade);
            let gray = f64::from(BACKGROUND) + f64::from(255 - BACKGROUND) * light;
            let offset = (y * SIZE + x) * 4;
            pixels[offset..offset + 3].fill(gray.round() as u8);
        }
    }
    pixels
}

// Dust & Scratches: one hair, hooked at one end, and three specks of different
// sizes, in a box of 22 x 14 around `center`. A straight line between two
// specks reads as a percent sign, and two specks above a bow as a face. The
// hair runs across the Off line, not along it. The line is thicker in the viewfinder.
fn on_dust((x, y): (f64, f64), center: (f64, f64), scale: f64, line: f64) -> bool {
    const HAIR: [[(f64, f64); 4]; 2] = [
        [(-11.0, 3.0), (-11.0, 9.0), (-4.0, 9.0), (-4.0, 3.0)],
        [(-4.0, 3.0), (-4.0, -5.0), (4.0, -6.0), (11.0, -2.0)],
    ];
    const STEPS: u32 = 16;
    let (x, y) = ((x - center.0) / scale, (y - center.1) / scale);
    let hair = HAIR.iter().any(|curve| {
        (0..STEPS).any(|step| {
            let at = |step: u32| curve_point(curve, f64::from(step) / f64::from(STEPS));
            segment_distance((x, y), at(step), at(step + 1)) * scale <= line / 2.0
        })
    });
    let speck = |sx: f64, sy: f64, r: f64| ((x - sx).hypot(y - sy)) * scale <= r * line;
    hair || speck(2.5, 3.0, 1.0) || speck(-8.0, -5.0, 0.85) || speck(9.0, 6.5, 0.65)
}

// The point at `t` of a cubic Bezier curve.
fn curve_point(curve: &[(f64, f64); 4], t: f64) -> (f64, f64) {
    let u = 1.0 - t;
    let weights = [u * u * u, 3.0 * u * u * t, 3.0 * u * t * t, t * t * t];
    curve
        .iter()
        .zip(weights)
        .fold((0.0, 0.0), |sum, (point, w)| {
            (sum.0 + point.0 * w, sum.1 + point.1 * w)
        })
}

fn dust_at(center: (f64, f64), scale: f64) -> Vec<u8> {
    let mut pixels = list_tile();
    paint(&mut pixels, [3, 4, 37, 36], 240, |x, y| {
        on_dust((x, y), center, scale, 1.6)
    });
    pixels
}

// Move the drawing inside the list frame down by `rows`.
fn shift_down(pixels: &mut [u8], rows: usize) {
    for y in (3..37).rev() {
        for x in 2..38 {
            let offset = (y * SIZE + x) * 4;
            let value = if y >= 3 + rows {
                pixels[((y - rows) * SIZE + x) * 4]
            } else {
                BACKGROUND
            };
            pixels[offset..offset + 3].fill(value);
        }
    }
}

fn save(path: &Path, pixels: &[u8]) -> Result<()> {
    let encoded = png::encode_rgba8(SIZE, SIZE, pixels)?;
    // Do not rewrite unrelated PNG encodings when their pixels already match.
    if path.exists() && png::decode_rgba8(&fs::read(path)?)?.2 == pixels {
        return Ok(());
    }
    fs::write(path, encoded)?;
    println!("Updated {}", path.display());
    Ok(())
}

fn draw_text(
    pixels: &mut [u8],
    label: &str,
    size: f32,
    baseline: f32,
    top: f32,
    bottom: f32,
) -> Result<()> {
    let font = FontRef::try_from_slice(include_bytes!("../assets/RobotoCondensed-Bold.ttf"))?;
    let scaled = font.as_scaled(PxScale::from(size));
    let mut caret = 0.0;
    let mut previous = None;
    let mut outlines = Vec::new();
    for character in label.chars() {
        let id = scaled.glyph_id(character);
        if let Some(previous) = previous {
            caret += scaled.kern(previous, id);
        }
        if let Some(outline) =
            font.outline_glyph(id.with_scale_and_position(scaled.scale(), point(caret, baseline)))
        {
            outlines.push(outline);
        }
        caret += scaled.h_advance(id);
        previous = Some(id);
    }
    let left = outlines
        .iter()
        .map(|o| o.px_bounds().min.x)
        .reduce(f32::min)
        .context("Empty label")?;
    let right = outlines
        .iter()
        .map(|o| o.px_bounds().max.x)
        .reduce(f32::max)
        .context("Empty label")?;
    ensure!(right - left <= 30.0, "Label too wide: {label}");
    let dx = (20.0 - (left + right) / 2.0).round() as i32;
    for outline in outlines {
        let bounds = outline.px_bounds();
        ensure!(
            bounds.min.y >= top && bounds.max.y <= bottom,
            "Label outside safe rows: {label}, {bounds:?}"
        );
        outline.draw(|x, y, coverage| {
            let x = bounds.min.x as i32 + x as i32 + dx;
            let y = bounds.min.y as usize + y as usize;
            let offset = (y * SIZE + x as usize) * 4;
            let gray =
                (f32::from(BACKGROUND) + (255.0 - f32::from(BACKGROUND)) * coverage).round() as u8;
            pixels[offset..offset + 3].fill(gray);
        });
    }
    Ok(())
}

// Antialias onto the opaque list fill. Alpha remains binary at the frame edge.
fn paint(pixels: &mut [u8], bounds: [usize; 4], ink: u8, inside: impl Fn(f64, f64) -> bool) {
    let [left, top, right, bottom] = bounds;
    for y in top..bottom {
        for x in left..right {
            let mut count = 0;
            for sy in 0..SAMPLES {
                for sx in 0..SAMPLES {
                    if inside(
                        x as f64 + (sx as f64 + 0.5) / SAMPLES as f64,
                        y as f64 + (sy as f64 + 0.5) / SAMPLES as f64,
                    ) {
                        count += 1;
                    }
                }
            }
            let offset = (y * SIZE + x) * 4;
            let old = f64::from(pixels[offset]);
            let gray = (old + (f64::from(ink) - old) * count as f64 / (SAMPLES * SAMPLES) as f64)
                .round() as u8;
            pixels[offset..offset + 3].fill(gray);
        }
    }
}

// Every level uses a prefix of one deterministic, evenly dispersed point set.
// Keep particle size fixed: Grain Size is a separate camera setting.
fn grain(height: usize, count: usize) -> Vec<u8> {
    let mut pixels = list_tile();
    let low = 6.8;
    let high_x = 33.2;
    let high_y = 6.0 + height as f64 - 0.8;
    let mut points = vec![
        (low, low + 3.5),
        (high_x, high_y - 3.5),
        (14.5, low),
        (25.5, high_y),
    ];
    let mut state = 0x47524149u32;
    let mut random = || {
        state ^= state << 13;
        state ^= state >> 17;
        state ^= state << 5;
        f64::from(state) / f64::from(u32::MAX)
    };
    while points.len() < count {
        let mut best = (low, low);
        let mut distance = -1.0;
        for _ in 0..128 {
            let candidate = (
                low + random() * (high_x - low),
                low + random() * (high_y - low),
            );
            let nearest = points
                .iter()
                .map(|&(x, y)| (candidate.0 - x).powi(2) + (candidate.1 - y).powi(2))
                .fold(f64::INFINITY, f64::min);
            if nearest > distance {
                best = candidate;
                distance = nearest;
            }
        }
        points.push(best);
    }
    for (x, y) in points {
        let radius: f64 = 0.75;
        paint(
            &mut pixels,
            [
                (x - radius).floor() as usize,
                (y - radius).floor() as usize,
                (x + radius).ceil() as usize,
                (y + radius).ceil() as usize,
            ],
            240,
            |sx, sy| (sx - x).powi(2) + (sy - y).powi(2) <= radius.powi(2),
        );
    }
    pixels
}

// List tiles: strength steps below a symbol, and diagrams with a caption.
// Diagrams keep 1-pixel lines; captions are larger than the earlier 12.
const CAPTION_SIZE: f32 = 14.0;
const CAPTION_BASELINE: f32 = 33.0;
const DIAGRAM_FILL: u8 = 17;
// Gray lines read thinner than white ones at 1 pixel.
const DIAGRAM_FRAME: u8 = 210;
const DIAGRAM_LINE: u8 = 160;

// The native strength wedge (ISO NR, Shading): one ramp along the bottom,
// rising to the right and split into `count` segments with 3-pixel gaps.
// Only the first `level` segments are drawn. Coverage is per sample.
fn wedge(level: usize, count: usize) -> impl Fn(f64, f64) -> bool {
    wedge_from(level, count, 4.0, 12.0)
}

// The wedge with heights from `low` at the left to `high` at the right.
fn wedge_from(level: usize, count: usize, low: f64, high: f64) -> impl Fn(f64, f64) -> bool {
    const LEFT: f64 = 2.0;
    const RIGHT: f64 = 37.0;
    const BOTTOM: f64 = 37.0;
    const GAP: f64 = 3.0;
    let segment = (RIGHT - LEFT - GAP * (count - 1) as f64) / count as f64;
    move |x, y| {
        let offset = x - LEFT;
        if !(0.0..RIGHT - LEFT).contains(&offset) {
            return false;
        }
        let index = (offset / (segment + GAP)) as usize;
        let inside = offset - index as f64 * (segment + GAP) < segment;
        let height = low + (high - low) * offset / (RIGHT - LEFT);
        index < level && inside && y >= BOTTOM - height && y < BOTTOM
    }
}

fn list_steps(pixels: &mut [u8], level: usize, count: usize) {
    paint(pixels, [2, 24, 37, 37], 255, wedge(level, count));
}

fn fill_rect(pixels: &mut [u8], [left, top, right, bottom]: [usize; 4], gray: u8) {
    for y in top..bottom {
        for x in left..right {
            pixels[(y * SIZE + x) * 4..(y * SIZE + x) * 4 + 3].fill(gray);
        }
    }
}

// A dark area with a 1-pixel light border: `[left, top, right, bottom)`.
fn frame(pixels: &mut [u8], [left, top, right, bottom]: [usize; 4]) {
    fill_rect(pixels, [left, top, right, bottom], DIAGRAM_FRAME);
    fill_rect(
        pixels,
        [left + 1, top + 1, right - 1, bottom - 1],
        DIAGRAM_FILL,
    );
}

// A photo of `ratio` (width / height), centered in the 30 x 16 area above the
// caption. The diagram and the caption together are centered on the tile.
pub fn ratio_tile(ratio: f64, label: &str) -> Result<Vec<u8>> {
    let mut pixels = list_tile();
    let (width, height) = if ratio >= 30.0 / 16.0 {
        (30, (30.0 / ratio).round() as usize)
    } else {
        ((16.0 * ratio).round() as usize, 16)
    };
    let left = 20 - width / 2;
    let top = 5 + (16 - height) / 2;
    frame(&mut pixels, [left, top, left + width, top + height]);
    draw_text(
        &mut pixels,
        label,
        CAPTION_SIZE,
        CAPTION_BASELINE,
        21.0,
        36.0,
    )?;
    Ok(pixels)
}

// The module tile is the crop symbol: two right angles that cross, each 2
// pixels wide and turned by a half turn against the other. It is not the
// word "Crop" of the native ADJ icon, so the GRKit root reads as its own.
// A value names its focal length: the number, then "mm" smaller below it, as
// the native two-line icons such as "File Format". GR IIIx has its own value
// tiles, as the focal lengths of its 40 mm lens differ.
const CROP_NUMBER_SIZE: f32 = 19.0;
const CROP_NUMBER_BASELINE: f32 = 21.0;
const CROP_UNIT_BASELINE: f32 = 32.0;
const CROP_SYMBOL: u8 = 230;

fn crop_symbol_tile() -> Vec<u8> {
    let mut pixels = list_tile();
    for [left, top, right, bottom] in [[12, 6, 14, 28], [12, 26, 32, 28]] {
        fill_rect(&mut pixels, [left, top, right, bottom], CROP_SYMBOL);
        fill_rect(
            &mut pixels,
            [40 - right, 40 - bottom, 40 - left, 40 - top],
            CROP_SYMBOL,
        );
    }
    pixels
}

fn crop_tile(focal: &str) -> Result<Vec<u8>> {
    let mut pixels = list_tile();
    draw_text(
        &mut pixels,
        focal,
        CROP_NUMBER_SIZE,
        CROP_NUMBER_BASELINE,
        4.0,
        22.0,
    )?;
    draw_text(
        &mut pixels,
        "mm",
        CAPTION_SIZE,
        CROP_UNIT_BASELINE,
        23.0,
        36.0,
    )?;
    Ok(pixels)
}

#[derive(Clone, Copy)]
enum Guide {
    Thirds,
    Center,
    Golden,
    Diagonals,
    ThirdsCenter,
    Spiral,
    Symmetry,
}

// The distance from (x, y) to the segment from a to b.
fn segment_distance((x, y): (f64, f64), a: (f64, f64), b: (f64, f64)) -> f64 {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let t = (((x - a.0) * dx + (y - a.1) * dy) / (dx * dx + dy * dy)).clamp(0.0, 1.0);
    (x - a.0 - t * dx).hypot(y - a.1 - t * dy)
}

// The golden spiral of guides.c, stretched to the frame `[x, y, w, h]`
// without a flip: it ends near the bottom-right corner. Returns the curve and
// the division lines.
type Point = (f64, f64);

fn spiral_points([x, y, w, h]: [f64; 4]) -> (Vec<Point>, Vec<[Point; 2]>) {
    const CUT: f64 = 0.618_034;
    let (mut l, mut t, mut r, mut b) = (x, y, x + w, y + h);
    let (mut points, mut divisions) = (Vec::new(), Vec::new());
    for k in 0..6 {
        divisions.push(match k % 4 {
            0 => {
                let c = l + (r - l) * CUT;
                [(c, t), (c, b)]
            }
            1 => {
                let c = t + (b - t) * CUT;
                [(l, c), (r, c)]
            }
            2 => {
                let c = r - (r - l) * CUT;
                [(c, t), (c, b)]
            }
            _ => {
                let c = b - (b - t) * CUT;
                [(l, c), (r, c)]
            }
        });
        let (cx, cy, rx, ry, start) = match k % 4 {
            0 => {
                let c = l + (r - l) * CUT;
                let arc = (c, b, c - l, b - t, 0.5);
                l = c;
                arc
            }
            1 => {
                let c = t + (b - t) * CUT;
                let arc = (l, c, r - l, c - t, 1.0);
                t = c;
                arc
            }
            2 => {
                let c = r - (r - l) * CUT;
                let arc = (c, t, r - c, b - t, 1.5);
                r = c;
                arc
            }
            _ => {
                let c = b - (b - t) * CUT;
                let arc = (r, c, r - l, b - c, 0.0);
                b = c;
                arc
            }
        };
        // A quarter turn from the angle `start` (in half turns), clockwise on screen.
        for i in 0..=16 {
            let angle = std::f64::consts::PI * (start + 0.5 + i as f64 / 32.0);
            points.push((cx + rx * angle.cos(), cy + ry * angle.sin()));
        }
    }
    (points, divisions)
}

// A guide style in the frame `[left, top, right, bottom)`: 1-pixel gray
// lines inside a 1-pixel border.
fn guides(pixels: &mut [u8], [left, top, right, bottom]: [usize; 4], guide: Guide) {
    frame(pixels, [left, top, right, bottom]);
    let (inner_left, inner_top) = (left + 1, top + 1);
    let (width, height) = (right - left - 2, bottom - top - 2);
    let lines = |pixels: &mut [u8], fractions: &[f64]| {
        for &f in fractions {
            let x = inner_left + (width as f64 * f).round() as usize;
            let y = inner_top + (height as f64 * f).round() as usize;
            fill_rect(
                pixels,
                [x, inner_top, x + 1, inner_top + height],
                DIAGRAM_LINE,
            );
            fill_rect(
                pixels,
                [inner_left, y, inner_left + width, y + 1],
                DIAGRAM_LINE,
            );
        }
    };
    let cross = |pixels: &mut [u8], arm: usize, thick: usize| {
        let (cx, cy) = (inner_left + width / 2, inner_top + height / 2);
        fill_rect(
            pixels,
            [cx - arm, cy - thick / 2, cx + arm, cy - thick / 2 + thick],
            DIAGRAM_LINE,
        );
        fill_rect(
            pixels,
            [cx - thick / 2, cy - arm, cx - thick / 2 + thick, cy + arm],
            DIAGRAM_LINE,
        );
    };
    match guide {
        Guide::Thirds => lines(pixels, &[1.0 / 3.0, 2.0 / 3.0]),
        Guide::Golden => lines(pixels, &[0.382, 0.618]),
        Guide::Center => cross(pixels, 4, 1),
        Guide::ThirdsCenter => {
            lines(pixels, &[1.0 / 3.0, 2.0 / 3.0]);
            cross(pixels, 2, 1);
        }
        Guide::Spiral => {
            let frame = [
                inner_left as f64,
                inner_top as f64,
                width as f64,
                height as f64,
            ];
            let (points, divisions) = spiral_points(frame);
            paint(
                pixels,
                [
                    inner_left,
                    inner_top,
                    inner_left + width,
                    inner_top + height,
                ],
                DIAGRAM_LINE,
                |x, y| {
                    points
                        .windows(2)
                        .chain(divisions.iter().map(|d| &d[..]))
                        .any(|p| segment_distance((x, y), p[0], p[1]) <= 0.5)
                },
            );
        }
        Guide::Symmetry => {
            // The diagonals and the reciprocals of dynamic symmetry, as guides.c.
            let (x0, y0, w, h) = (
                inner_left as f64,
                inner_top as f64,
                width as f64,
                height as f64,
            );
            let across = h * h / w;
            let segments = [
                ((x0, y0), (x0 + w, y0 + h)),
                ((x0 + w, y0), (x0, y0 + h)),
                ((x0, y0), (x0 + across, y0 + h)),
                ((x0 + w, y0), (x0 + w - across, y0 + h)),
                ((x0, y0 + h), (x0 + across, y0)),
                ((x0 + w, y0 + h), (x0 + w - across, y0)),
            ];
            paint(
                pixels,
                [
                    inner_left,
                    inner_top,
                    inner_left + width,
                    inner_top + height,
                ],
                DIAGRAM_LINE,
                |x, y| {
                    segments
                        .iter()
                        .any(|&(a, b)| segment_distance((x, y), a, b) <= 0.5)
                },
            );
        }
        Guide::Diagonals => {
            let (x0, y0) = (inner_left as f64, inner_top as f64);
            let (w, h) = (width as f64, height as f64);
            paint(
                pixels,
                [
                    inner_left,
                    inner_top,
                    inner_left + width,
                    inner_top + height,
                ],
                DIAGRAM_LINE,
                |x, y| {
                    let u = (x - x0) / w;
                    let v = (y - y0) / h;
                    ((u - v).abs() * h).min((u + v - 1.0).abs() * h) <= 0.6
                },
            );
        }
    }
}

fn guides_tile(guide: Guide, label: &str) -> Result<Vec<u8>> {
    let mut pixels = list_tile();
    guides(&mut pixels, [6, 5, 34, 21], guide);
    draw_text(
        &mut pixels,
        label,
        CAPTION_SIZE,
        CAPTION_BASELINE,
        21.0,
        36.0,
    )?;
    Ok(pixels)
}

// Viewfinder status icons: white marks with a one-pixel black outline on a
// transparent background, like the native status-row icons. Marks use binary
// coverage, so the outline stays crisp over the live view.
const VIEWFINDER_SYMBOL: (f64, f64) = (20.0, 13.5);

fn marks() -> Vec<u8> {
    vec![0; SIZE * SIZE]
}

fn mark(marks: &mut [u8], ink: u8, inside: impl Fn(f64, f64) -> bool) {
    for y in 2..38 {
        for x in 2..38 {
            let mut count = 0;
            for sy in 0..SAMPLES {
                for sx in 0..SAMPLES {
                    if inside(
                        x as f64 + (sx as f64 + 0.5) / SAMPLES as f64,
                        y as f64 + (sy as f64 + 0.5) / SAMPLES as f64,
                    ) {
                        count += 1;
                    }
                }
            }
            if count * 2 >= SAMPLES * SAMPLES {
                marks[y * SIZE + x] = ink;
            }
        }
    }
}

// In the viewfinder every segment shows: gray up to the full scale, then
// white up to the current level, so the strength reads at a glance.
const INACTIVE_STEP: u8 = 128;

// A lower wedge than in the list leaves room for a symbol of the size of the
// native status icons.
fn mark_steps(marks: &mut [u8], level: usize, count: usize) {
    mark(marks, INACTIVE_STEP, wedge_from(count, count, 3.0, 10.0));
    mark(marks, 255, wedge_from(level, count, 3.0, 10.0));
}

fn mark_rings(marks: &mut [u8], radii: &[f64], light: f64) {
    mark(marks, 255, |x, y| {
        let radius = (x - VIEWFINDER_SYMBOL.0).hypot(y - VIEWFINDER_SYMBOL.1);
        radius <= light || radii.iter().any(|r| radius <= *r && radius >= r - 2.0)
    });
}

// The light of Softness fades to a gray that stays visible inside the outline.
fn mark_softness(marks: &mut [u8]) {
    const RADIUS: f64 = 10.5;
    const EDGE: f64 = 88.0;
    for y in 2..38 {
        for x in 2..38 {
            let radius =
                (x as f64 + 0.5 - VIEWFINDER_SYMBOL.0).hypot(y as f64 + 0.5 - VIEWFINDER_SYMBOL.1);
            if radius <= RADIUS {
                let fade = ((radius - SOFTNESS_CORE) / (RADIUS - SOFTNESS_CORE)).clamp(0.0, 1.0);
                let light = 1.0 - fade * fade * (3.0 - 2.0 * fade);
                marks[y * SIZE + x] = (EDGE + (255.0 - EDGE) * light).round() as u8;
            }
        }
    }
}

// Sparse 2 x 2 grains whose outlines stay separate.
fn mark_grain(marks: &mut [u8]) {
    for (x, y) in [
        (8, 4),
        (16, 3),
        (25, 5),
        (32, 3),
        (12, 9),
        (21, 10),
        (29, 9),
        (7, 14),
        (16, 15),
        (25, 14),
        (32, 16),
        (11, 20),
        (20, 21),
        (28, 20),
    ] {
        for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
            marks[(y + dy) * SIZE + x + dx] = 255;
        }
    }
}

fn outlined(marks: &[u8]) -> Vec<u8> {
    let mut pixels = vec![0; SIZE * SIZE * 4];
    for y in 1..SIZE - 1 {
        for x in 1..SIZE - 1 {
            let ink = marks[y * SIZE + x];
            let offset = (y * SIZE + x) * 4;
            if ink != 0 {
                pixels[offset..offset + 4].copy_from_slice(&[ink, ink, ink, 255]);
            } else if (y - 1..=y + 1).any(|ny| (x - 1..=x + 1).any(|nx| marks[ny * SIZE + nx] != 0))
            {
                pixels[offset..offset + 4].copy_from_slice(&[0, 0, 0, 255]);
            }
        }
    }
    pixels
}

// Date Imprint formats: the order of year, month, and day, with HM below for
// the formats that print the time. The text block centers on the list frame.
// Capitals occupy rows 15..24 for one line, or 10..29 for two lines.
fn date(order: &str, with_time: bool) -> Result<Vec<u8>> {
    let mut pixels = list_tile();
    if with_time {
        draw_text(&mut pixels, order, 16.0, 20.0, 8.0, 20.0)?;
        draw_text(&mut pixels, "HM", 12.0, 30.0, 22.0, 30.0)?;
    } else {
        draw_text(&mut pixels, order, 16.0, 25.0, 13.0, 25.0)?;
    }
    Ok(pixels)
}

// Border: a print, the photo inside its border. The diagram is the print in
// white inside a light outline, around the photo in gray. Each band is wider
// than the share of the style, so that the styles differ at this size.
const BORDER_FILL: u8 = 110;

fn border_diagram(pixels: &mut [u8], [left, top, right, bottom]: [usize; 4], bands: [usize; 4]) {
    fill_rect(pixels, [left, top, right, bottom], DIAGRAM_FRAME);
    fill_rect(pixels, [left + 1, top + 1, right - 1, bottom - 1], 255);
    fill_rect(
        pixels,
        [
            left + 1 + bands[0],
            top + 1 + bands[1],
            right - 1 - bands[2],
            bottom - 1 - bands[3],
        ],
        BORDER_FILL,
    );
}

fn border_tile(bands: [usize; 4]) -> Vec<u8> {
    let mut pixels = list_tile();
    border_diagram(&mut pixels, [6, 7, 34, 33], bands);
    pixels
}

fn main() -> Result<()> {
    let modules = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../modules");
    // Four steps, as Grain has: Extra Weak, Weak, Medium, and Strong.
    for (bloom, files) in [
        (
            true,
            [
                "bloom-extra-weak.png",
                "1-bloom-weak.png",
                "1-bloom.png",
                "3-bloom-strong.png",
            ],
        ),
        (
            false,
            [
                "halation-extra-weak.png",
                "4-halation-weak.png",
                "2-halation.png",
                "6-halation-strong.png",
            ],
        ),
    ] {
        for (level, file) in files.into_iter().enumerate() {
            let mut pixels = glow(bloom);
            // Check the rasterized outer ring, not just the nominal ink. Sample
            // every five degrees and find the brightest pixel near the ring.
            for angle in 0..72 {
                let angle = angle as f64 * TAU / 72.0;
                let peak = (0..=16)
                    .map(|step| {
                        let radius = OUTER_RADIUS - RING_WIDTH - 0.5 + step as f64 / 8.0;
                        let x = (GLOW_CENTER.0 - 0.5 + radius * angle.cos()).round() as usize;
                        let y = (GLOW_CENTER.1 - 0.5 + radius * angle.sin()).round() as usize;
                        pixels[(y * SIZE + x) * 4]
                    })
                    .max()
                    .unwrap();
                ensure!(peak >= 176, "Dim contour in {file}: {peak}, angle {angle}");
            }
            list_steps(&mut pixels, level + 1, 4);
            save(&modules.join("glow/tiles").join(file), &pixels).context(file)?;
        }
    }
    save(&modules.join("glow/tiles/off-bloom.png"), &glow_off(true))?;
    save(
        &modules.join("glow/tiles/off-halation.png"),
        &glow_off(false),
    )?;
    for (level, name) in ["weak", "medium", "strong"].into_iter().enumerate() {
        let mut pixels = softness_at(GLOW_CENTER);
        list_steps(&mut pixels, level + 1, 3);
        let file = format!("glow/tiles/softness-{name}.png");
        save(&modules.join(file), &pixels)?;
    }
    let mut pixels = softness_at((GLOW_CENTER.0, 20.0));
    artwork::strike(&mut pixels);
    save(&modules.join("glow/tiles/off-softness.png"), &pixels)?;
    save(&modules.join("grain/tiles/0-module.png"), &grain(28, 70))?;
    // One density for every level: the steps give the strength.
    for (level, file) in ["1-weak.png", "2-medium.png", "3-strong.png", "4-extra.png"]
        .into_iter()
        .enumerate()
    {
        let mut pixels = grain(16, 32);
        list_steps(&mut pixels, level + 1, 4);
        save(&modules.join("grain/tiles").join(file), &pixels)?;
    }
    // Off has no steps: the dots center in the frame, as the Glow rings do.
    let mut off = grain(16, 32);
    shift_down(&mut off, 6);
    artwork::strike(&mut off);
    save(&modules.join("grain/tiles/off.png"), &off)?;
    save(
        &modules.join("dust/tiles/0-module.png"),
        &dust_at((20.0, 20.0), 1.2),
    )?;
    for (level, name) in ["light", "medium", "heavy"].into_iter().enumerate() {
        let mut pixels = dust_at(GLOW_CENTER, 1.0);
        list_steps(&mut pixels, level + 1, 3);
        let file = format!("dust/tiles/{}-{name}.png", level + 1);
        save(&modules.join(file), &pixels)?;
        let mut m = marks();
        mark(&mut m, 255, |x, y| {
            on_dust((x, y), VIEWFINDER_SYMBOL, 1.2, 2.2)
        });
        mark_steps(&mut m, level + 1, 3);
        let file = format!("dust/tiles/vf-{}-{name}.png", level + 1);
        save(&modules.join(file), &outlined(&m))?;
    }
    let mut off = dust_at((20.0, 20.0), 1.0);
    artwork::strike(&mut off);
    save(&modules.join("dust/tiles/off.png"), &off)?;
    for (file, order, with_time) in [
        ("1-yy-m-d.png", "YMD", false),
        ("2-yy-m-d-time.png", "YMD", true),
        ("3-m-d-yy.png", "MDY", false),
        ("4-d-m-yy.png", "DMY", false),
        ("5-d-m-yy-time.png", "DMY", true),
    ] {
        save(
            &modules.join("date/tiles").join(file),
            &date(order, with_time)?,
        )?;
    }
    let mut root = list_tile();
    frame(&mut root, [7, 11, 33, 29]);
    save(&modules.join("framing/tiles/0-module.png"), &root)?;
    // Tile n shows Framing ratio n (grkit_core::aspect::RATIOS) with its
    // live-view label.
    for ratio in &grkit_core::aspect::RATIOS[1..] {
        let (width, height) = ratio.aspect;
        save(
            &modules.join("framing/tiles").join(ratio.tile),
            &ratio_tile(f64::from(width) / f64::from(height), ratio.label)?,
        )?;
    }
    save(
        &modules.join("crop/tiles/0-module.png"),
        &crop_symbol_tile(),
    )?;
    for (file, focal) in [
        ("1-35.png", "35"),
        ("2-40.png", "40"),
        ("3-50.png", "50"),
        ("4-70.png", "70"),
        ("5-gr3x-50.png", "50"),
        ("6-gr3x-57.png", "57"),
        ("7-gr3x-71.png", "71"),
        ("8-gr3x-100.png", "100"),
    ] {
        save(&modules.join("crop/tiles").join(file), &crop_tile(focal)?)?;
    }
    let mut root = list_tile();
    guides(&mut root, [5, 8, 35, 32], Guide::Thirds);
    save(&modules.join("guides/tiles/0-module.png"), &root)?;
    for (file, guide, label) in [
        ("1-thirds.png", Guide::Thirds, "3x3"),
        ("2-center.png", Guide::Center, "Ctr"),
        ("3-golden.png", Guide::Golden, "Phi"),
        ("4-diagonals.png", Guide::Diagonals, "Diag"),
        ("5-thirds-center.png", Guide::ThirdsCenter, "3x3+"),
        ("6-spiral.png", Guide::Spiral, "Fib"),
        ("7-symmetry.png", Guide::Symmetry, "Dyn"),
    ] {
        save(
            &modules.join("guides/tiles").join(file),
            &guides_tile(guide, label)?,
        )?;
    }
    let mut root = list_tile();
    border_diagram(&mut root, [7, 11, 33, 29], [2, 2, 2, 2]);
    save(&modules.join("border/tiles/0-module.png"), &root)?;
    for (file, bands) in [
        ("1-thin.png", [1, 1, 1, 1]),
        ("2-wide.png", [4, 4, 4, 4]),
        ("3-instant.png", [2, 2, 2, 7]),
    ] {
        save(
            &modules.join("border/tiles").join(file),
            &border_tile(bands),
        )?;
    }
    // Viewfinder status icons (module.toml `[[indicators]]`).
    for (level, file) in [
        "vf-1-weak.png",
        "vf-2-medium.png",
        "vf-3-strong.png",
        "vf-4-extra.png",
    ]
    .into_iter()
    .enumerate()
    {
        let mut m = marks();
        mark_grain(&mut m);
        mark_steps(&mut m, level + 1, 4);
        save(&modules.join("grain/tiles").join(file), &outlined(&m))?;
    }
    for (prefix, radii, light) in [
        ("vf-bloom", &[10.5, 6.0][..], BLOOM_LIGHT),
        ("vf-halation", &[10.5][..], HALATION_LIGHT),
    ] {
        for (level, strength) in ["extra-weak", "weak", "medium", "strong"]
            .into_iter()
            .enumerate()
        {
            let mut m = marks();
            mark_rings(&mut m, radii, light);
            mark_steps(&mut m, level + 1, 4);
            save(
                &modules
                    .join("glow/tiles")
                    .join(format!("{prefix}-{strength}.png")),
                &outlined(&m),
            )?;
        }
    }
    for (level, strength) in ["weak", "medium", "strong"].into_iter().enumerate() {
        let mut m = marks();
        mark_softness(&mut m);
        mark_steps(&mut m, level + 1, 3);
        let file = format!("glow/tiles/vf-softness-{strength}.png");
        save(&modules.join(file), &outlined(&m))?;
    }
    // Border: the print as a frame with the bands of the style: [left, top,
    // right, bottom]. The bands are wider than the share of the style, as in
    // the list tiles, so that the styles differ at this size. The frame has
    // no strength wedge, so it is centered on the tile, on the same middle
    // line as the symbol and wedge of the other status icons.
    for (file, bands) in [
        ("vf-thin.png", [2.0, 2.0, 2.0, 2.0]),
        ("vf-wide.png", [5.0, 4.0, 5.0, 4.0]),
        ("vf-instant.png", [2.0, 2.0, 2.0, 7.0]),
    ] {
        let mut m = marks();
        mark(&mut m, 255, |x, y| {
            let (left, top, right, bottom) = (7.0, 10.0, 33.0, 30.0);
            let inside = x >= left && x < right && y >= top && y < bottom;
            let inner = x >= left + bands[0]
                && x < right - bands[2]
                && y >= top + bands[1]
                && y < bottom - bands[3];
            inside && !inner
        });
        save(&modules.join("border/tiles").join(file), &outlined(&m))?;
    }
    Ok(())
}
