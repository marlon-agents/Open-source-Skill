#!/usr/bin/env python3
"""
Generate Tauri 2.0 desktop icons for OpenSkill Store from web/assets/icons/openskill-mark.svg.

Outputs into src-tauri/icons/:
  - icon.png        (512x512 RGBA)
  - 32x32.png       (32x32 RGBA)
  - 128x128.png     (128x128 RGBA)
  - 128x128@2x.png  (256x256 RGBA)
  - icon.ico        (multi-size Windows ICO: 16, 24, 32, 48, 64, 128, 256)

Uses cairosvg when available, with a zero-dependency Pillow 4x supersampled
vector renderer fallback so it runs reliably on Windows/macOS/Linux with Python 3.10+.
"""

from __future__ import annotations

import io
import math
import re
import sys
import xml.etree.ElementTree as ET
from pathlib import Path

from PIL import Image, ImageDraw

ROOT = Path(__file__).resolve().parent.parent
SVG_PATH = ROOT / "web" / "assets" / "icons" / "openskill-mark.svg"
OUT_DIR = ROOT / "src-tauri" / "icons"


def parse_hex_color(hex_str: str, opacity: float = 1.0) -> tuple[int, int, int, int]:
    h = hex_str.strip().lstrip("#")
    if len(h) == 3:
        h = "".join(c * 2 for c in h)
    r = int(h[0:2], 16)
    g = int(h[2:4], 16)
    b = int(h[4:6], 16)
    a = max(0, min(255, int(round(opacity * 255))))
    return (r, g, b, a)


def draw_rounded_polyline(
    draw: ImageDraw.ImageDraw,
    pts: list[tuple[float, float]],
    width: float,
    color: tuple[int, int, int, int],
) -> None:
    """Draw a thick polyline with round caps and round joins."""
    r = width / 2.0
    for i in range(len(pts) - 1):
        x0, y0 = pts[i]
        x1, y1 = pts[i + 1]
        dx = x1 - x0
        dy = y1 - y0
        length = math.hypot(dx, dy)
        if length == 0:
            continue
        nx = -dy / length * r
        ny = dx / length * r
        poly = [
            (x0 + nx, y0 + ny),
            (x1 + nx, y1 + ny),
            (x1 - nx, y1 - ny),
            (x0 - nx, y0 - ny),
        ]
        draw.polygon(poly, fill=color)
    for x, y in pts:
        draw.ellipse((x - r, y - r, x + r, y + r), fill=color)


def render_with_cairosvg(svg_path: Path, size: int) -> Image.Image | None:
    try:
        import cairosvg  # type: ignore

        png_bytes = cairosvg.svg2png(
            url=str(svg_path),
            output_width=size,
            output_height=size,
        )
        fg = Image.open(io.BytesIO(png_bytes)).convert("RGBA")
        # Composite onto Organic Dark app-icon squircle backdrop
        bg = render_backdrop(size)
        bg.alpha_composite(fg)
        return bg
    except Exception:
        return None


def render_backdrop(size: int) -> Image.Image:
    scale = 4
    s = size * scale
    img = Image.new("RGBA", (s, s), (0, 0, 0, 0))
    draw = ImageDraw.Draw(img, "RGBA")
    pad = int(round(s * 0.035))
    radius = int(round(s * 0.22))
    # Subtle dark squircle with crisp border matching #0a0d0b / #243322
    draw.rounded_rectangle(
        (pad, pad, s - pad, s - pad),
        radius=radius,
        fill=(10, 13, 11, 255),
        outline=(42, 62, 34, 255),
        width=max(2, int(round(s * 0.014))),
    )
    return img.resize((size, size), Image.Resampling.LANCZOS)


def render_openskill_pillow(svg_path: Path, size: int) -> Image.Image:
    """Render openskill-mark.svg accurately using 4x supersampled Pillow drawing."""
    if not svg_path.exists():
        raise FileNotFoundError(f"SVG source not found: {svg_path}")

    # Verify SVG is valid XML
    tree = ET.parse(svg_path)
    root = tree.getroot()
    vb = root.attrib.get("viewBox", "0 0 512 512").split()
    vb_w = float(vb[2]) if len(vb) == 4 else 512.0
    vb_h = float(vb[3]) if len(vb) == 4 else 512.0

    scale = 4
    s = size * scale
    sx = s / vb_w
    sy = s / vb_h

    canvas = Image.new("RGBA", (s, s), (0, 0, 0, 0))
    draw = ImageDraw.Draw(canvas, "RGBA")

    # Organic Dark app icon squircle backdrop
    pad = s * 0.035
    draw.rounded_rectangle(
        (pad, pad, s - pad, s - pad),
        radius=s * 0.22,
        fill=(10, 13, 11, 255),
        outline=(42, 62, 34, 255),
        width=max(2, int(round(s * 0.014))),
    )

    # Render SVG primitives in document order (handles <rect> and known <path> shapes)
    for elem in root:
        tag = elem.tag.split("}")[-1]
        if tag == "rect":
            x = float(elem.attrib.get("x", "0")) * sx
            y = float(elem.attrib.get("y", "0")) * sy
            w = float(elem.attrib.get("width", "0")) * sx
            h = float(elem.attrib.get("height", "0")) * sy
            rx = float(elem.attrib.get("rx", "0")) * sx
            fill_hex = elem.attrib.get("fill", "#a3e635")
            opacity = float(elem.attrib.get("opacity", "1.0"))
            color = parse_hex_color(fill_hex, opacity)

            if opacity < 1.0:
                overlay = Image.new("RGBA", (s, s), (0, 0, 0, 0))
                odraw = ImageDraw.Draw(overlay, "RGBA")
                odraw.rounded_rectangle((x, y, x + w, y + h), radius=rx, fill=color)
                canvas.alpha_composite(overlay)
                draw = ImageDraw.Draw(canvas, "RGBA")
            else:
                draw.rounded_rectangle((x, y, x + w, y + h), radius=rx, fill=color)

        elif tag == "path":
            d = elem.attrib.get("d", "").strip()
            fill = elem.attrib.get("fill", "none")
            stroke = elem.attrib.get("stroke", "none")
            stroke_w = float(elem.attrib.get("stroke-width", "1")) * sx

            # Parse simple M/L/Z paths from openskill-mark.svg
            tokens = re.findall(r"[MLZz]|-?\d+(?:\.\d+)?", d)
            pts: list[tuple[float, float]] = []
            i = 0
            while i < len(tokens):
                tok = tokens[i]
                if tok in ("M", "L"):
                    px = float(tokens[i + 1]) * sx
                    py = float(tokens[i + 2]) * sy
                    pts.append((px, py))
                    i += 3
                elif tok in ("Z", "z"):
                    i += 1
                else:
                    px = float(tok) * sx
                    py = float(tokens[i + 1]) * sy
                    pts.append((px, py))
                    i += 2

            if fill != "none" and len(pts) >= 3:
                draw.polygon(pts, fill=parse_hex_color(fill))
            if stroke != "none" and len(pts) >= 2:
                draw_rounded_polyline(draw, pts, stroke_w, parse_hex_color(stroke))

    return canvas.resize((size, size), Image.Resampling.LANCZOS)


def render_icon(svg_path: Path, size: int) -> Image.Image:
    img = render_with_cairosvg(svg_path, size)
    if img is not None:
        return img
    return render_openskill_pillow(svg_path, size)


def main() -> int:
    OUT_DIR.mkdir(parents=True, exist_ok=True)

    master = render_icon(SVG_PATH, 512)

    png_targets = {
        "icon.png": 512,
        "32x32.png": 32,
        "128x128.png": 128,
        "128x128@2x.png": 256,
    }

    for filename, dim in png_targets.items():
        out_path = OUT_DIR / filename
        img = master if dim == 512 else master.resize((dim, dim), Image.Resampling.LANCZOS)
        img.save(out_path, format="PNG", optimize=True)
        print(f"Generated {out_path.relative_to(ROOT)} ({dim}x{dim}, {out_path.stat().st_size} bytes)")

    ico_path = OUT_DIR / "icon.ico"
    ico_sizes = [(16, 16), (24, 24), (32, 32), (48, 48), (64, 64), (128, 128), (256, 256)]
    master.save(ico_path, format="ICO", sizes=ico_sizes)
    print(f"Generated {ico_path.relative_to(ROOT)} (multi-size ICO, {ico_path.stat().st_size} bytes)")

    return 0


if __name__ == "__main__":
    sys.exit(main())
