#!/usr/bin/env python3
"""
Convert AI-generated pixel-art sprites on a flat solid chroma background
(magenta #FF00FF, pink, green, etc.) into crisp, native-resolution,
transparent RGBA PNGs for THE CUBE (`assets/sprites/`).

Pipeline:
1. Auto-sample background color from image corners + flood-fill chroma key
2. Strip flat ground-shadow tint beneath feet if it shares the bg hue
3. 2-pass silhouette de-fringe for clean 1px outlines
4. Tight bounding-box crop
5. Pixel-cluster-preserving downsample (no muddy box-blur averaging)
6. Hard 1-bit alpha + FASTOCTREE limited-palette snap (no dithering)
"""

import sys
from collections import deque
from pathlib import Path
from PIL import Image


def color_dist(c1: tuple[int, int, int], c2: tuple[int, int, int]) -> int:
    return abs(c1[0] - c2[0]) + abs(c1[1] - c2[1]) + abs(c1[2] - c2[2])


def sample_bg_color(img: Image.Image) -> tuple[int, int, int]:
    rgb = img.convert("RGB")
    w, h = rgb.size
    corners = [
        rgb.getpixel((2, 2)),
        rgb.getpixel((w - 3, 2)),
        rgb.getpixel((2, h - 3)),
        rgb.getpixel((w - 3, h - 3)),
    ]
    # Median of 4 corners
    r = sorted(c[0] for c in corners)[1]
    g = sorted(c[1] for c in corners)[1]
    b = sorted(c[2] for c in corners)[1]
    return (r, g, b)


def is_bg_pixel(r: int, g: int, b: int, bg: tuple[int, int, int], tol: int = 72) -> bool:
    if color_dist((r, g, b), bg) <= tol:
        return True
    # Also match magenta-ish JPEG artifacts when bg is magenta/pink
    if bg[0] > 160 and bg[2] > 100 and bg[1] < 100:
        if (r + b) - 2 * g > 140 and r > 120 and b > 90:
            return True
    return False


def remove_solid_bg(img: Image.Image) -> Image.Image:
    bg = sample_bg_color(img)
    rgba = img.convert("RGBA")
    w, h = rgba.size
    px = rgba.load()

    visited = [[False] * w for _ in range(h)]
    q = deque()

    for x in range(w):
        for y in (0, h - 1):
            r, g, b, _ = px[x, y]
            if is_bg_pixel(r, g, b, bg):
                visited[y][x] = True
                q.append((x, y))
    for y in range(h):
        for x in (0, w - 1):
            if not visited[y][x]:
                r, g, b, _ = px[x, y]
                if is_bg_pixel(r, g, b, bg):
                    visited[y][x] = True
                    q.append((x, y))

    while q:
        x, y = q.popleft()
        px[x, y] = (0, 0, 0, 0)
        for nx, ny in ((x - 1, y), (x + 1, y), (x, y - 1), (x, y + 1)):
            if 0 <= nx < w and 0 <= ny < h and not visited[ny][nx]:
                r, g, b, _ = px[nx, ny]
                if is_bg_pixel(r, g, b, bg):
                    visited[ny][nx] = True
                    q.append((nx, ny))

    # Clear enclosed pockets matching the exact bg color closely
    for y in range(h):
        for x in range(w):
            r, g, b, a = px[x, y]
            if a > 0 and color_dist((r, g, b), bg) <= 45:
                px[x, y] = (0, 0, 0, 0)

    # Clear flat shadow under feet (darker pink/magenta cast shadow in bottom 20% of image)
    if bg[0] > 160 and bg[2] > 100 and bg[1] < 100:
        for y in range(int(h * 0.78), h):
            for x in range(w):
                r, g, b, a = px[x, y]
                if a > 0 and r > 110 and b > 70 and g < 75 and (r - g) > 55 and (b - g) > 25:
                    # Only remove if it's not vivid scarlet scarf red (where r >> b)
                    if (r - b) < 75:
                        px[x, y] = (0, 0, 0, 0)

    # 2-pass de-fringe for chroma bleed on silhouette edges
    for _ in range(2):
        to_clear = []
        for y in range(h):
            for x in range(w):
                r, g, b, a = px[x, y]
                if a == 0:
                    continue
                adj_bg = False
                for nx, ny in ((x - 1, y), (x + 1, y), (x, y - 1), (x, y + 1)):
                    if 0 <= nx < w and 0 <= ny < h and px[nx, ny][3] == 0:
                        adj_bg = True
                        break
                if adj_bg and color_dist((r, g, b), bg) <= 105:
                    to_clear.append((x, y))
        for x, y in to_clear:
            px[x, y] = (0, 0, 0, 0)

    return rgba


def crisp_cell_downsample(cropped: Image.Image, target_w: int, target_h: int) -> Image.Image:
    cw, ch = cropped.size
    src = cropped.load()
    out = Image.new("RGBA", (target_w, target_h), (0, 0, 0, 0))
    dst = out.load()

    for ty in range(target_h):
        y0 = int(ty * ch / target_h)
        y1 = max(y0 + 1, int((ty + 1) * ch / target_h))
        yc = (y0 + y1 - 1) // 2
        for tx in range(target_w):
            x0 = int(tx * cw / target_w)
            x1 = max(x0 + 1, int((tx + 1) * cw / target_w))
            xc = (x0 + x1 - 1) // 2

            opaque = []
            total = 0
            for y in range(y0, y1):
                for x in range(x0, x1):
                    total += 1
                    r, g, b, a = src[x, y]
                    if a >= 128:
                        opaque.append((r, g, b))

            if len(opaque) * 100 < total * 42:
                continue

            cr, cg, cb, ca = src[xc, yc]
            if ca >= 128:
                dst[tx, ty] = (cr, cg, cb, 255)
            else:
                opaque.sort(key=lambda c: c[0] * 3 + c[1] * 6 + c[2])
                r, g, b = opaque[len(opaque) // 2]
                dst[tx, ty] = (r, g, b, 255)

    return out


def quantize_opaque(img: Image.Image, max_colors: int = 16) -> Image.Image:
    w, h = img.size
    px = img.load()
    opaque_coords = [(x, y) for y in range(h) for x in range(w) if px[x, y][3] >= 128]
    if not opaque_coords:
        return img

    strip = Image.new("RGB", (len(opaque_coords), 1))
    spx = strip.load()
    for i, (x, y) in enumerate(opaque_coords):
        r, g, b, _ = px[x, y]
        spx[i, 0] = (r, g, b)

    qstrip = strip.quantize(colors=max_colors, method=Image.Quantize.FASTOCTREE, dither=Image.Dither.NONE).convert("RGB")
    qpx = qstrip.load()

    out = Image.new("RGBA", (w, h), (0, 0, 0, 0))
    opx = out.load()
    for i, (x, y) in enumerate(opaque_coords):
        r, g, b = qpx[i, 0]
        opx[x, y] = (r, g, b, 255)
    return out


def process_sprite(src: Path, dst: Path, target_h: int, max_colors: int = 16) -> Image.Image:
    img = Image.open(src)
    clean = remove_solid_bg(img)

    bbox = clean.getbbox()
    if not bbox:
        raise RuntimeError(f"Empty sprite after chroma key: {src}")
    cropped = clean.crop(bbox)

    cw, ch = cropped.size
    target_w = max(1, round(cw * (target_h / ch)))

    small = crisp_cell_downsample(cropped, target_w, target_h)
    small = quantize_opaque(small, max_colors=max_colors)

    dst.parent.mkdir(parents=True, exist_ok=True)
    small.save(dst, "PNG")
    print(f"Saved {dst} ({target_w}x{target_h}, {max_colors} colors) from {src.name} ({cw}x{ch} cropped)")
    return small


def process_strip(
    src: Path,
    dst: Path,
    frames: int,
    target_h: int,
    max_colors: int = 16,
    anchor_right: bool = True,
) -> Image.Image:
    """
    Slice a horizontal N-frame sprite sheet on a solid chroma background into
    an aligned, shared-palette `(frame_w * frames) x target_h` RGBA PNG strip.
    """
    img = Image.open(src)
    clean = remove_solid_bg(img)
    w, h = clean.size
    px = clean.load()

    # Project opaque pixels onto X axis to find the N frame spans cleanly
    col_has = [any(px[x, y][3] >= 128 for y in range(h)) for x in range(w)]
    spans: list[tuple[int, int]] = []
    in_span = False
    x0 = 0
    for x, has in enumerate(col_has):
        if has and not in_span:
            x0 = x
            in_span = True
        elif not has and in_span:
            if x - x0 >= 8:
                spans.append((x0, x))
            in_span = False
    if in_span and w - x0 >= 8:
        spans.append((x0, w))

    # Fallback to equal slicing if connected-component projection doesn't find exact `frames`
    if len(spans) != frames:
        fw = w // frames
        spans = [(i * fw, (i + 1) * fw) for i in range(frames)]

    raw_frames: list[Image.Image] = []
    for sx0, sx1 in spans:
        sub = clean.crop((sx0, 0, sx1, h))
        bb = sub.getbbox()
        if not bb:
            raise RuntimeError(f"Empty frame in strip {src}")
        raw_frames.append(sub.crop(bb))

    # Normalize all frames to a single scale based on max frame height so character size never breathes/drifts
    max_raw_h = max(f.height for f in raw_frames)
    scale = target_h / max_raw_h

    down_frames: list[Image.Image] = []
    for f in raw_frames:
        tw = max(1, round(f.width * scale))
        th = max(1, round(f.height * scale))
        df = crisp_cell_downsample(f, tw, th)
        # Sweep any stray interior magenta pixels
        dpx = df.load()
        for y in range(th):
            for x in range(tw):
                r, g, b, a = dpx[x, y]
                if a > 0 and r > 120 and b > 90 and g < 60 and (r + b) - 2 * g > 140 and (r - b) < 70:
                    dpx[x, y] = (0, 0, 0, 0)
        down_frames.append(df)

    cell_w = max(f.width for f in down_frames)
    cell_h = max(f.height for f in down_frames)

    strip = Image.new("RGBA", (cell_w * frames, cell_h), (0, 0, 0, 0))
    for i, df in enumerate(down_frames):
        ox = (cell_w - df.width) if anchor_right else (cell_w - df.width) // 2
        oy = cell_h - df.height
        strip.alpha_composite(df, (i * cell_w + ox, oy))

    # Quantize all frames together so the palette is 100% locked across frames
    strip = quantize_opaque(strip, max_colors=max_colors)
    dst.parent.mkdir(parents=True, exist_ok=True)
    strip.save(dst, "PNG")
    print(f"Saved strip {dst} ({strip.width}x{strip.height} = {frames}x {cell_w}x{cell_h}, {max_colors} colors)")
    return strip


if __name__ == "__main__":
    if len(sys.argv) < 4:
        print("Usage: process_sprite.py <src> <dst> <target_height> [max_colors]")
        sys.exit(1)
    mc = int(sys.argv[4]) if len(sys.argv) >= 5 else 16
    process_sprite(Path(sys.argv[1]), Path(sys.argv[2]), int(sys.argv[3]), mc)
