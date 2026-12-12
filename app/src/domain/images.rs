//! Images for image views: a module's pixel icon as SVG, and `data:` URIs.

/// A module's pixel icon (a PNG) as SVG markup of its pixels, one
/// rectangle per run of a color in a row, so that it stays sharp at any
/// size: image views smooth a scaled bitmap. Transparent pixels are left
/// out. The icon is the camera's ADJ tile, a one-pixel frame around a fill
/// with the glyph on it: the frame and the fill are left out too, and the
/// view box is the inside of the frame, so that the app's own tile is the
/// glyph's background. An icon without a frame keeps all its pixels.
/// `None` for bytes that are not a PNG, and for an icon with nothing left
/// to draw.
pub fn pixel_icon_svg(bytes: &[u8]) -> Option<String> {
    use std::fmt::Write as _;
    let (width, height, rgba) = grkit_core::png::decode_rgba8(bytes).ok()?;
    let pixel = |x: usize, y: usize| {
        let at = (y * width + x) * 4;
        rgba.get(at..at + 4)
            .filter(|p| p[3] != 0)
            .map(|p| [p[0], p[1], p[2], p[3]])
    };
    let (
        Area {
            left,
            top,
            right,
            bottom,
        },
        fill,
    ) = match frame(width, height, &pixel) {
        Some((inside, fill)) => (inside, Some(fill)),
        None if width > 0 && height > 0 => (
            Area {
                left: 0,
                top: 0,
                right: width - 1,
                bottom: height - 1,
            },
            None,
        ),
        None => return None,
    };
    let ink = |x: usize, y: usize| pixel(x, y).filter(|color| Some(*color) != fill);
    let (view_width, view_height) = (right + 1 - left, bottom + 1 - top);
    let mut svg = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="{left} {top} {view_width} {view_height}" width="{view_width}" height="{view_height}" shape-rendering="crispEdges">"#
    );
    let mut drawn = false;
    for y in top..=bottom {
        let mut x = left;
        while x <= right {
            let Some(color) = ink(x, y) else {
                x += 1;
                continue;
            };
            let start = x;
            while x <= right && ink(x, y) == Some(color) {
                x += 1;
            }
            let [r, g, b, a] = color;
            let _ = write!(
                svg,
                r##"<rect x="{start}" y="{y}" width="{}" height="1" fill="#{r:02x}{g:02x}{b:02x}""##,
                x - start
            );
            if a != 255 {
                let _ = write!(svg, r#" fill-opacity="{:.3}""#, f32::from(a) / 255.0);
            }
            svg.push_str("/>");
            drawn = true;
        }
    }
    svg.push_str("</svg>");
    drawn.then_some(svg)
}

/// A box of pixels, its edges inclusive.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Area {
    left: usize,
    top: usize,
    right: usize,
    bottom: usize,
}

/// The inside of an icon's frame and the color that fills it: the edge of
/// the icon's opaque pixels is a frame when it is one color all round, and
/// the most common color inside it is the fill (a glyph may touch any
/// corner). `None` for an icon without one, as for an outline that holds
/// nothing.
fn frame(
    width: usize,
    height: usize,
    pixel: &impl Fn(usize, usize) -> Option<[u8; 4]>,
) -> Option<(Area, [u8; 4])> {
    let opaque = (0..height).flat_map(|y| (0..width).map(move |x| (x, y)));
    let mut bounds: Option<Area> = None;
    for (x, y) in opaque.filter(|&(x, y)| pixel(x, y).is_some()) {
        bounds = Some(match bounds {
            None => Area {
                left: x,
                top: y,
                right: x,
                bottom: y,
            },
            Some(a) => Area {
                left: a.left.min(x),
                top: a.top.min(y),
                right: a.right.max(x),
                bottom: a.bottom.max(y),
            },
        });
    }
    let Area {
        left,
        top,
        right,
        bottom,
    } = bounds?;
    if right < left + 2 || bottom < top + 2 {
        return None;
    }
    let color = pixel(left, top)?;
    let mut edge = (left..=right)
        .flat_map(|x| [(x, top), (x, bottom)])
        .chain((top..=bottom).flat_map(|y| [(left, y), (right, y)]));
    if !edge.all(|(x, y)| pixel(x, y) == Some(color)) {
        return None;
    }
    let inside = Area {
        left: left + 1,
        top: top + 1,
        right: right - 1,
        bottom: bottom - 1,
    };
    let mut counts = std::collections::HashMap::<[u8; 4], usize>::new();
    for y in inside.top..=inside.bottom {
        for x in inside.left..=inside.right {
            if let Some(color) = pixel(x, y) {
                *counts.entry(color).or_default() += 1;
            }
        }
    }
    let fill = counts
        .into_iter()
        .max_by_key(|&(color, count)| (count, color))?
        .0;
    Some((inside, fill))
}

/// A JPEG as a `data:` URI for an image view. `None` for other bytes.
pub fn jpeg_data_uri(bytes: &[u8]) -> Option<String> {
    bytes
        .starts_with(&[0xFF, 0xD8])
        .then(|| data_uri("image/jpeg", bytes))
}

/// `bytes` of the media type `mime` as a `data:` URI for an image view.
pub fn data_uri(mime: &str, bytes: &[u8]) -> String {
    const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut uri = String::with_capacity(mime.len() + 13 + bytes.len().div_ceil(3) * 4);
    uri.push_str("data:");
    uri.push_str(mime);
    uri.push_str(";base64,");
    for chunk in bytes.chunks(3) {
        let at = |i: usize| chunk.get(i).copied().unwrap_or(0) as u32;
        let word = at(0) << 16 | at(1) << 8 | at(2);
        for index in 0..4 {
            if index <= chunk.len() {
                uri.push(ALPHABET[(word >> (18 - index * 6) & 63) as usize] as char);
            } else {
                uri.push('=');
            }
        }
    }
    uri
}

/// The size of the picture under a cover without a photo, 3:2 as a cell.
const BACKDROP: (usize, usize) = (48, 32);

/// How far the blur of that picture reaches, in its pixels.
const BACKDROP_RADIUS: usize = 4;

/// `pixels`, a 40 x 40 RGBA cover (`Cover::pixels`), enlarged to fill a
/// 3:2 frame and blurred, as a PNG `data:` URI: the picture under a cell
/// without a photo. The blur is made here, from the cover's own pixels,
/// so it is the same on each platform and at each size.
pub fn cover_backdrop_uri(pixels: &[u8]) -> Option<String> {
    const SIDE: usize = 40;
    if pixels.len() != SIDE * SIDE * 4 {
        return None;
    }
    // A clear pixel takes the mean of the others, so the blur does not
    // pull the edge toward the page behind it.
    let (mut sum, mut count) = ([0u64; 3], 0u64);
    for px in pixels.chunks(4).filter(|px| px[3] > 0) {
        (0..3).for_each(|c| sum[c] += u64::from(px[c]));
        count += 1;
    }
    let mean = sum.map(|s| (s / count.max(1)) as f32);
    let at = |x: usize, y: usize| -> [f32; 3] {
        let px = &pixels[(y * SIDE + x) * 4..][..4];
        let a = f32::from(px[3]) / 255.0;
        std::array::from_fn(|c| f32::from(px[c]) * a + mean[c] * (1.0 - a))
    };
    // The middle of the cover at the cell's width: as tall as 3:2 allows.
    let (w, h) = BACKDROP;
    let scale = SIDE as f32 / w as f32;
    let top = (SIDE as f32 - h as f32 * scale) / 2.0;
    let mut image: Vec<[f32; 3]> = Vec::with_capacity(w * h);
    for y in 0..h {
        for x in 0..w {
            let sx = ((x as f32 + 0.5) * scale - 0.5).clamp(0.0, (SIDE - 1) as f32);
            let sy = (top + (y as f32 + 0.5) * scale - 0.5).clamp(0.0, (SIDE - 1) as f32);
            let (x0, y0) = (sx as usize, sy as usize);
            let (x1, y1) = ((x0 + 1).min(SIDE - 1), (y0 + 1).min(SIDE - 1));
            let (fx, fy) = (sx - x0 as f32, sy - y0 as f32);
            let (a, b, c, d) = (at(x0, y0), at(x1, y0), at(x0, y1), at(x1, y1));
            image.push(std::array::from_fn(|i| {
                (a[i] * (1.0 - fx) + b[i] * fx) * (1.0 - fy) + (c[i] * (1.0 - fx) + d[i] * fx) * fy
            }));
        }
    }
    // Three box blurs come close to a Gaussian.
    for _ in 0..3 {
        box_blur(&mut image, w, h, BACKDROP_RADIUS, 1, w);
        box_blur(&mut image, h, w, BACKDROP_RADIUS, w, 1);
    }
    let rgba: Vec<u8> = image
        .iter()
        .flat_map(|p| {
            [p[0], p[1], p[2]]
                .map(|v| v.round().clamp(0.0, 255.0) as u8)
                .into_iter()
                .chain([255])
        })
        .collect();
    let png = grkit_core::png::encode_rgba8(w, h, &rgba).ok()?;
    Some(data_uri("image/png", &png))
}

/// A box blur of `radius` along `len` pixels `step` apart, for each of
/// `lines` lines `stride` apart, with the edge pixels repeated.
fn box_blur(
    image: &mut [[f32; 3]],
    len: usize,
    lines: usize,
    radius: usize,
    step: usize,
    stride: usize,
) {
    let mut line = vec![[0f32; 3]; len];
    for l in 0..lines {
        let base = l * stride;
        for (i, px) in line.iter_mut().enumerate() {
            *px = image[base + i * step];
        }
        let span = (2 * radius + 1) as f32;
        for i in 0..len {
            let mut sum = [0f32; 3];
            for k in 0..=2 * radius {
                let j = (i + k).saturating_sub(radius).min(len - 1);
                (0..3).for_each(|c| sum[c] += line[j][c]);
            }
            image[base + i * step] = sum.map(|s| s / span);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_module_icon_keeps_its_glyph_inside_its_frame() {
        // Grain's camera tile: a frame from (1, 2) to (38, 37) around a fill
        // of #333333.
        let png = include_bytes!("../../../modules/grain/tiles/0-module.png");
        let (width, _, rgba) = grkit_core::png::decode_rgba8(png).unwrap();
        let svg = pixel_icon_svg(png).unwrap();
        assert!(svg.contains(r#"viewBox="2 3 36 34""#));
        assert!(svg.contains(r#"shape-rendering="crispEdges""#));
        assert!(!svg.contains(r##"fill="#333333""##));
        // Each pixel of the glyph is drawn once.
        let drawn: usize = svg
            .split(r#" width=""#)
            .skip(2)
            .map(|rest| rest[..rest.find('"').unwrap()].parse::<usize>().unwrap())
            .sum();
        let glyph = (3..=36)
            .flat_map(|y| (2..=37).map(move |x| (y * width + x) * 4))
            .filter(|&at| rgba[at + 3] != 0 && rgba[at..at + 3] != [0x33, 0x33, 0x33])
            .count();
        assert_eq!(drawn, glyph);
        assert_eq!(pixel_icon_svg(b"not a png"), None);
    }
}
