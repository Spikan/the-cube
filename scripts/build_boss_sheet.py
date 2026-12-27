#!/usr/bin/env python3
"""
Build and verify the unified 6x4 (24-frame) master boss sprite sheet for
THE BELFRY KEEPER (`assets/sprites/kiln_warden_sheet.png`).

Rows (each 4 frames, uniform 96x64 cell -> 384x384 master sheet):
  Row 0: IDLE       (standing, cape billowing, furnace breathing)
  Row 1: WALK       (heavy armored 4-step march cycle)
  Row 2: TELEGRAPH  (crouch coil, halberd cocked, furnace blazing white-hot)
  Row 3: CLEAVE     (dash-lunge horizontal molten halberd slash + recovery)
  Row 4: LEAP       (takeoff -> overhead apex -> fiery plunge -> ground slam)
  Row 5: STAGGER    (recoil -> kneeling slump -> exhausted breathing loop)

Guarantees:
  - Consistent boss body scale across all 6 rows (locked to canonical 54px upright height)
  - Consistent center-X body anchor and bottom foot baseline across grounded frames
  - Global shared 24-color palette quantized across ALL 24 frames simultaneously
  - Emits a 3x zoomed visual audit contact sheet with grid & baseline guides
"""

from pathlib import Path
from PIL import Image, ImageDraw
import sys

sys.path.insert(0, str(Path(__file__).parent))
from process_sprite import remove_solid_bg, crisp_cell_downsample

CELL_W = 96
CELL_H = 64
COLS = 4
ROWS = 6


def extract_row_frames(src: Path, expected: int = 4) -> list[Image.Image]:
    img = Image.open(src)
    clean = remove_solid_bg(img)
    w, h = clean.size
    px = clean.load()

    col_has = [any(px[x, y][3] >= 128 for y in range(h)) for x in range(w)]
    spans: list[tuple[int, int]] = []
    in_span = False
    x0 = 0
    for x, has in enumerate(col_has):
        if has and not in_span:
            x0 = x
            in_span = True
        elif not has and in_span:
            if x - x0 >= 16:
                spans.append((x0, x))
            in_span = False
    if in_span and w - x0 >= 16:
        spans.append((x0, w))

    if len(spans) != expected:
        fw = w // expected
        spans = [(i * fw, (i + 1) * fw) for i in range(expected)]

    frames: list[Image.Image] = []
    for sx0, sx1 in spans:
        sub = clean.crop((sx0, 0, sx1, h))
        bb = sub.getbbox()
        if not bb:
            raise RuntimeError(f"Empty frame in {src}")
        frames.append(sub.crop(bb))
    return frames


def strip_tiny_islands(img: Image.Image, min_pixels: int = 12) -> Image.Image:
    """Remove tiny disconnected stray specks (e.g. a neighbor frame's 1px halberd tip)."""
    w, h = img.size
    px = img.load()
    visited = [[False] * w for _ in range(h)]
    for y in range(h):
        for x in range(w):
            if visited[y][x] or px[x, y][3] < 128:
                continue
            comp = []
            stack = [(x, y)]
            visited[y][x] = True
            while stack:
                cx, cy = stack.pop()
                comp.append((cx, cy))
                for nx, ny in ((cx - 1, cy), (cx + 1, cy), (cx, cy - 1), (cx, cy + 1)):
                    if 0 <= nx < w and 0 <= ny < h and not visited[ny][nx] and px[nx, ny][3] >= 128:
                        visited[ny][nx] = True
                        stack.append((nx, ny))
            if len(comp) < min_pixels:
                for cx, cy in comp:
                    px[cx, cy] = (0, 0, 0, 0)
    return img


def clean_stray_magenta(img: Image.Image) -> Image.Image:
    px = img.load()
    for y in range(img.height):
        for x in range(img.width):
            r, g, b, a = px[x, y]
            if a > 0 and r > 120 and b > 90 and g < 60 and (r + b) - 2 * g > 140 and (r - b) < 70:
                px[x, y] = (0, 0, 0, 0)
    return img


def body_center_x(img: Image.Image) -> float:
    """Estimate torso horizontal center using the dense dark-armor core (ignoring wide capes & halberd arcs)."""
    px = img.load()
    w, h = img.size
    # Sample middle vertical band (25%..80% height) weighted toward opaque pixels with armor/fire colors
    xs = []
    for y in range(int(h * 0.28), int(h * 0.82)):
        for x in range(w):
            r, g, b, a = px[x, y]
            if a < 128:
                continue
            # Exclude bright yellow/orange slash arcs far out and thin bright steel halberd tips
            is_slash = r > 220 and g > 160 and b < 110
            if not is_slash:
                xs.append(x)
    if not xs:
        return w * 0.5
    xs.sort()
    return float(xs[len(xs) // 2])


def quantize_global(sheet: Image.Image, max_colors: int = 24) -> Image.Image:
    w, h = sheet.size
    px = sheet.load()
    coords = [(x, y) for y in range(h) for x in range(w) if px[x, y][3] >= 128]
    if not coords:
        return sheet
    strip = Image.new("RGB", (len(coords), 1))
    spx = strip.load()
    for i, (x, y) in enumerate(coords):
        r, g, b, _ = px[x, y]
        spx[i, 0] = (r, g, b)
    qstrip = strip.quantize(colors=max_colors, method=Image.Quantize.FASTOCTREE, dither=Image.Dither.NONE).convert("RGB")
    qpx = qstrip.load()
    out = Image.new("RGBA", (w, h), (0, 0, 0, 0))
    opx = out.load()
    for i, (x, y) in enumerate(coords):
        r, g, b = qpx[i, 0]
        opx[x, y] = (r, g, b, 255)
    return out


def main() -> None:
    art = Path(r"C:\Users\thech\.gemini\antigravity\brain\3848f417-7ad8-4639-bdb0-bf2f4fe7c13c")
    out_dir = Path(r"g:\The Cube\assets\sprites")

    # (label, source_path, target_row_max_h, align_mode)
    # Row heights are calibrated so the Belfry Keeper's upright armor body stays ~42px tall
    # (54px including upright halberd) across all 6 rows!
    row_specs = [
        ("IDLE",      art / "belfry_keeper_idle_spritesheet_1798343321950.jpg",        54, "ground"),
        ("WALK",      art / "belfry_keeper_walk_cycle_sheet_v2_1798344664774.jpg",     54, "ground"),
        ("TELEGRAPH", art / "belfry_keeper_attack_windup_sheet_v2_1798344662683.jpg",  56, "ground"),
        ("CLEAVE",    art / "belfry_keeper_halberd_cleave_sheet_1798344643791.jpg",    54, "ground"),
        ("LEAP",      art / "belfry_keeper_leap_slam_sheet_v3_1798344681059.jpg",      62, "leap"),
        ("STAGGER",   art / "belfry_keeper_staggered_kneeling_sheet_v2_1798344705330.jpg", 54, "ground"),
    ]

    master = Image.new("RGBA", (CELL_W * COLS, CELL_H * ROWS), (0, 0, 0, 0))

    for r_idx, (label, src, target_max_h, mode) in enumerate(row_specs):
        raw_frames = extract_row_frames(src, COLS)
        max_raw_h = max(f.height for f in raw_frames)
        scale = target_max_h / max_raw_h

        sizes = []
        for c_idx, rf in enumerate(raw_frames):
            tw = min(CELL_W - 2, max(1, round(rf.width * scale)))
            th = min(CELL_H - 2, max(1, round(rf.height * scale)))
            df = strip_tiny_islands(clean_stray_magenta(crisp_cell_downsample(rf, tw, th)), min_pixels=14)
            # Re-crop tightly after stripping any stray floating speck
            bb = df.getbbox()
            if bb:
                df = df.crop(bb)
                tw, th = df.size
            sizes.append(f"{tw}x{th}")

            cx_body = body_center_x(df)
            ox = int(round(CELL_W * 0.5 - cx_body))
            ox = max(0, min(CELL_W - tw, ox))
            if mode == "leap" and c_idx in (1, 2):
                # Airborne apex & plunge centered slightly above floor
                oy = max(0, (CELL_H - th) // 2)
            else:
                # Grounded frames locked strictly to foot baseline y = CELL_H - 1
                oy = CELL_H - th

            master.alpha_composite(df, (c_idx * CELL_W + ox, r_idx * CELL_H + oy))

        print(f"Row {r_idx} ({label:9s}): frames = {', '.join(sizes)}")

    # Lock Row 0 (IDLE) static head/armor pixels to Frame 0 so idle never shimmers
    f0_idle = master.crop((0, 0, CELL_W, CELL_H))
    f0_px = f0_idle.load()
    for c_idx in range(1, COLS):
        cell = master.crop((c_idx * CELL_W, 0, (c_idx + 1) * CELL_W, CELL_H))
        c_px = cell.load()
        locked = f0_idle.copy()
        l_px = locked.load()
        for y in range(CELL_H):
            for x in range(CELL_W):
                # Flowing cape region to the left of torso
                if x <= 41 and y >= 32:
                    l_px[x, y] = c_px[x, y]
                # Pulsing molten furnace grate inside chest
                elif 44 <= x <= 55 and 30 <= y <= 42:
                    def is_fire(p):
                        return p[3] >= 128 and p[0] > 130 and p[0] > p[2] + 45
                    if is_fire(f0_px[x, y]) or is_fire(c_px[x, y]):
                        l_px[x, y] = c_px[x, y]
        master.paste(locked, (c_idx * CELL_W, 0))

    # Quantize ALL 24 frames together against ONE single 24-color master palette!
    master = quantize_global(master, max_colors=24)

    dst_sheet = out_dir / "kiln_warden_sheet.png"
    master.save(dst_sheet, "PNG")
    print(f"Saved unified master boss sprite sheet: {dst_sheet} ({master.width}x{master.height})")

    # Render 3x zoomed visual audit contact sheet with grid & baseline guides
    zoom = 3
    audit = Image.new("RGBA", (master.width * zoom, master.height * zoom), (24, 22, 36, 255))
    draw = ImageDraw.Draw(audit)
    for r in range(ROWS):
        y0 = r * CELL_H * zoom
        y_base = (r + 1) * CELL_H * zoom - 1
        draw.line([(0, y0), (audit.width, y0)], fill=(52, 48, 74, 255), width=1)
        draw.line([(0, y_base), (audit.width, y_base)], fill=(70, 52, 62, 255), width=1)
        for c in range(COLS):
            x0 = c * CELL_W * zoom
            x_mid = x0 + (CELL_W * zoom) // 2
            draw.line([(x0, y0), (x0, y0 + CELL_H * zoom)], fill=(46, 42, 66, 255), width=1)
            draw.line([(x_mid, y0), (x_mid, y0 + CELL_H * zoom)], fill=(36, 34, 54, 255), width=1)

    audit.alpha_composite(master.resize((master.width * zoom, master.height * zoom), Image.Resampling.NEAREST))
    for r, (label, _, _, _) in enumerate(row_specs):
        draw.text((6, r * CELL_H * zoom + 4), f"R{r} {label}", fill=(235, 220, 175, 255))

    audit_path = art / "boss_master_sheet_audit.png"
    audit.save(audit_path, "PNG")
    print(f"Saved 3x visual audit sheet: {audit_path}")


if __name__ == "__main__":
    main()
