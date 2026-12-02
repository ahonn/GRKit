# /// script
# requires-python = ">=3.11"
# dependencies = ["fonttools", "uharfbuzz"]
# ///
"""Builds the GRKit logo and app icons from Roboto Condensed Black outlines.

The name is one line, "GRKit", with GR and Kit in the same color and size, over a red
underline as wide as the word. The logo and the app icons put it on black (the iOS Light
icon on white); at 32 px and smaller the logo shows "GRK" instead, because "GRKit" cannot
be read there. The iOS icon is the Icon Composer bundle app/ios/AppIcon.icon. Every letter
is an outline, so no file needs the font. The font is the one the camera artwork uses
(crates/grkit-core/assets, SIL Open Font License 1.1).

Run from the repository root, with resvg on the PATH:

    uv run resources/brand/build.py
"""

import json
import os
import shutil
import subprocess

import uharfbuzz as hb
from fontTools.pens.boundsPen import BoundsPen
from fontTools.pens.svgPathPen import SVGPathPen
from fontTools.pens.transformPen import TransformPen
from fontTools.ttLib import TTFont

FONT = "crates/grkit-core/assets/RobotoCondensed-Black.ttf"
OUT = "resources/brand"
RED, INK, WHITE, BLACK = "#cf142b", "#0b0b0b", "#ffffff", "#000000"

font = TTFont(FONT)
glyphs = font.getGlyphSet()
CAP = font["OS/2"].sCapHeight
HB_FONT = hb.Font(hb.Face(hb.Blob.from_file_path(FONT)))


def fmt(v):
    return f"{v:.2f}".rstrip("0").rstrip(".")


class Run:
    """A line of text shaped with kerning, with its outline and ink bounds at baseline 0."""

    def __init__(self, text):
        buf = hb.Buffer()
        buf.add_str(text)
        buf.guess_segment_properties()
        hb.shape(HB_FONT, buf, {"kern": True})
        self.glyphs, x = [], 0
        for info, pos in zip(buf.glyph_infos, buf.glyph_positions):
            self.glyphs.append((font.getGlyphName(info.codepoint), x + pos.x_offset))
            x += pos.x_advance
        bounds = BoundsPen(glyphs)
        for name, gx in self.glyphs:
            glyphs[name].draw(TransformPen(bounds, (1, 0, 0, 1, gx, 0)))
        self.x0, _, self.x1, self.y1 = bounds.bounds
        self.w = self.x1 - self.x0
        # The dot of the i rises above the capitals; the top of the ink is the higher one.
        self.top = max(CAP, self.y1)

    def path(self, left, baseline, scale=1):
        """SVG path data with the ink's left edge at `left` and the baseline at `baseline`."""
        pen = SVGPathPen(glyphs, ntos=fmt)
        for name, gx in self.glyphs:
            t = (scale, 0, 0, -scale, left + (gx - self.x0) * scale, baseline)
            glyphs[name].draw(TransformPen(pen, t))
        return pen.getCommands()


NAME, SHORT = Run("GRKit"), Run("GRK")


def svg(w, h, body, bg=None):
    back = f'<rect width="{fmt(w)}" height="{fmt(h)}" fill="{bg}"/>' if bg else ""
    return (
        f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {fmt(w)} {fmt(h)}" role="img">'
        f"<title>GRKit</title>{back}{body}</svg>\n"
    )


def rect(x, y, w, h):
    return f"M{fmt(x)} {fmt(y)}h{fmt(w)}v{fmt(h)}h{fmt(-w)}Z"


class Mark:
    """A word over its underline, centered on a square canvas. Sizes are fractions of `area`:
    the capitals are `cap` tall unless the word would then be wider than `width`; the underline
    is `line` tall, `gap` below the baseline, and as wide as the word."""

    def __init__(self, run, area, cap, width, gap, line):
        self.run, self.area = run, area
        self.s = min(cap * area / CAP, width * area / run.w)
        self.gap, self.line = gap * area, line * area

    def paths(self, canvas):
        """(word, underline) path data, centered on a canvas `canvas` wide."""
        s, run = self.s, self.run
        w, top = run.w * s, run.top * s
        y = (canvas - top - self.gap - self.line) / 2
        left = (canvas - w) / 2
        base = y + top
        return run.path(left, base, s), rect(left, base + self.gap, w, self.line)


ICON = 1024
# The app icon and the logo: the word is 74 % of the icon wide; the underline is 7 % tall, 5 % below.
FULL = Mark(NAME, ICON, cap=0.25, width=0.74, gap=0.05, line=0.07)
# 32 px and smaller: GRK, larger, so it can still be read.
SMALL = Mark(SHORT, ICON, cap=0.38, width=0.80, gap=0.08, line=0.09)


def square(mark, canvas, word, line, bg=None):
    word_d, line_d = mark.paths(canvas)
    return svg(canvas, canvas, f'<path fill="{word}" d="{word_d}"/><path fill="{line}" d="{line_d}"/>', bg)


def wordmark(color):
    """GRKit over the underline, at the font's size; the underline is 28 % of the capitals
    tall, 20 % of them below the baseline."""
    gap, line = 0.20 * CAP, 0.28 * CAP
    base = NAME.top
    body = f'<path fill="{color}" d="{NAME.path(0, base)}"/>'
    body += f'<path fill="{RED}" d="{rect(0, base + gap, NAME.w, line)}"/>'
    return svg(NAME.w, base + gap + line, body)


# Android keeps the content inside the 66 dp safe circle of a 108 dp layer, here at 4x. The
# visible part is 72 dp; in it the word is 65 % wide.
ANDROID = 432
ANDROID_MARK = Mark(NAME, 72 * 4, cap=0.25, width=0.65, gap=0.05, line=0.07)

# (file, svg, png size)
FILES = [
    ("logo/mark.svg", square(FULL, ICON, WHITE, RED, bg=INK), None),
    ("logo/mark-small.svg", square(SMALL, ICON, WHITE, RED, bg=INK), None),
    ("logo/wordmark.svg", wordmark(INK), None),
    ("logo/wordmark-inverse.svg", wordmark(WHITE), None),
    # Light and dark launcher layers, as the iOS icon has; the app build puts the dark ones in
    # the night resources.
    ("app/android/light/foreground.svg", square(ANDROID_MARK, ANDROID, INK, RED), ANDROID),
    ("app/android/light/background.svg", svg(ANDROID, ANDROID, "", bg=WHITE), ANDROID),
    ("app/android/dark/foreground.svg", square(ANDROID_MARK, ANDROID, WHITE, RED), ANDROID),
    ("app/android/dark/background.svg", svg(ANDROID, ANDROID, "", bg=INK), ANDROID),
    ("app/android/monochrome.svg", square(ANDROID_MARK, ANDROID, BLACK, BLACK), ANDROID),
    # Google Play masks the listing icon itself.
    ("app/android/play-store.svg", square(Mark(NAME, 512, 0.25, 0.74, 0.05, 0.07), 512, WHITE, RED, bg=INK), 512),
    # The site shows the icon as the App Store does by default: the iOS Light icon, on white.
    ("app/web-icon.svg", square(Mark(NAME, 512, 0.25, 0.74, 0.05, 0.07), 512, INK, RED, bg=WHITE), None),
]

resvg = shutil.which("resvg")
if resvg is None:
    raise SystemExit("resvg is not on the PATH")
for rel, text, size in FILES:
    path = os.path.join(OUT, rel)
    os.makedirs(os.path.dirname(path), exist_ok=True)
    with open(path, "w") as fh:
        fh.write(text)
    if size:
        subprocess.run(
            [resvg, "-w", str(size), "-h", str(size), path, path[: -len(".svg")] + ".png"],
            check=True,
        )
# Browsers show the favicon at 16 to 32 px, so the site uses the small logo.
shutil.copyfile(os.path.join(OUT, "logo/mark-small.svg"), "web/public/favicon.svg")
shutil.copyfile(os.path.join(OUT, "logo/wordmark.svg"), "web/public/wordmark.svg")
# The app page of the site shows the icon of the app.
shutil.copyfile(os.path.join(OUT, "app/web-icon.svg"), "web/public/app-icon.svg")


def srgb(hex_color):
    r, g, b = (int(hex_color[i : i + 2], 16) / 255 for i in (1, 3, 5))
    return {"solid": f"srgb:{r:.5f},{g:.5f},{b:.5f},1.00000"}


def gray(level):
    return {"solid": f"extended-gray:{level:.5f},1.00000"}


def fills(light, dark, tinted):
    return [
        {"value": light},
        {"appearance": "dark", "value": dark},
        {"appearance": "tinted", "value": tinted},
    ]


def write_ios_icon():
    """The iOS app icon as an Icon Composer bundle: one 1024-point SVG per layer.

    Icon Composer adds the corner mask, the Liquid Glass effects, and the dark and tinted
    appearances from the fills in icon.json. Light is black on white, Dark white on black.
    """
    bundle = os.path.join(OUT, "app/ios/AppIcon.icon")
    shutil.rmtree(bundle, ignore_errors=True)
    os.makedirs(os.path.join(bundle, "Assets"))
    word_d, line_d = FULL.paths(ICON)
    for name, d, color in (("word", word_d, INK), ("underline", line_d, RED)):
        with open(os.path.join(bundle, "Assets", f"{name}.svg"), "w") as fh:
            fh.write(svg(ICON, ICON, f'<path fill="{color}" d="{d}"/>'))

    def layer(name, light, dark, tinted):
        return {
            "fill-specializations": fills(light, dark, tinted),
            "image-name": f"{name}.svg",
            "name": name,
        }

    icon = {
        "fill-specializations": [
            {"value": srgb(WHITE)},
            {"appearance": "dark", "value": srgb(INK)},
        ],
        # The first layer of a group is in front.
        "groups": [
            {
                "shadow": {"kind": "neutral", "opacity": 0.5},
                "translucency": {"enabled": False, "value": 0},
                "name": "GRKit",
                "layers": [
                    layer("word", srgb(INK), srgb(WHITE), gray(1)),
                    layer("underline", srgb(RED), srgb(RED), gray(0.5)),
                ],
            },
        ],
        "supported-platforms": {"squares": "shared"},
    }
    with open(os.path.join(bundle, "icon.json"), "w") as fh:
        json.dump(icon, fh, indent=2)
        fh.write("\n")


write_ios_icon()
