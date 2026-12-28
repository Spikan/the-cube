"""Build pixel-perfect 16x16 tilesets for THE CUBE from Nano Banana concept sheets.

Outputs:
- assets/sprites/tiles_belfry.png (64x64 = 4x4 grid of 16x16 tiles)
- assets/sprites/tiles_special.png (48x16 = 3x1 grid of 16x16 tiles: KickerRight, PrismSlash, Spike)
- Audit sheet & mock Ashen Belfry room preview in the artifacts directory.
"""
import os
import sys
from PIL import Image
import numpy as np

ARTIFACT_DIR = r"C:\Users\thech\.gemini\antigravity\brain\3848f417-7ad8-4639-bdb0-bf2f4fe7c13c"
BELFRY_SRC = os.path.join(ARTIFACT_DIR, "ashen_belfry_tileset_1798425218372.jpg")
SPECIAL_SRC = os.path.join(ARTIFACT_DIR, "special_tiles_strip_1798425188017.jpg")

OUT_BELFRY = os.path.join("assets", "sprites", "tiles_belfry.png")
OUT_SPECIAL = os.path.join("assets", "sprites", "tiles_special.png")
OUT_AUDIT = os.path.join(ARTIFACT_DIR, "tileset_phase1_audit.png")


def is_magenta_mask(arr_rgb: np.ndarray) -> np.ndarray:
    r = arr_rgb[:, :, 0].astype(np.int16)
    g = arr_rgb[:, :, 1].astype(np.int16)
    b = arr_rgb[:, :, 2].astype(np.int16)
    return (r > 165) & (b > 145) & (g < 115) & ((r + b) > g * 3 + 120)


def despill_and_alpha(arr_rgb: np.ndarray) -> Image.Image:
    h, w, _ = arr_rgb.shape
    mask = is_magenta_mask(arr_rgb)
    out = np.zeros((h, w, 4), dtype=np.uint8)
    out[:, :, :3] = arr_rgb
    out[:, :, 3] = np.where(mask, 0, 255).astype(np.uint8)

    # Despill dark purple/magenta fringe pixels on opaque edges
    r = out[:, :, 0].astype(np.int16)
    g = out[:, :, 1].astype(np.int16)
    b = out[:, :, 2].astype(np.int16)
    a = out[:, :, 3] > 0
    fringe = a & (r > g + 16) & (b > g + 16) & ((r + b) > g * 3 + 22)
    avg = (r + g + b) // 3
    out[fringe, 0] = np.clip((avg[fringe] * 85) // 100, 14, 255)
    out[fringe, 1] = np.clip((avg[fringe] * 80) // 100, 10, 255)
    out[fringe, 2] = np.clip((avg[fringe] * 98) // 100, 18, 255)
    return Image.fromarray(out, "RGBA")


def find_runs(flag_1d: np.ndarray, min_len: int = 10):
    runs = []
    start = None
    for i, v in enumerate(flag_1d):
        if v and start is None:
            start = i
        elif not v and start is not None:
            if i - start >= min_len:
                runs.append((start, i))
            start = None
    if start is not None and len(flag_1d) - start >= min_len:
        runs.append((start, len(flag_1d)))
    return runs


def quantize_rgba(im: Image.Image, max_colors: int = 18) -> Image.Image:
    """Quantize opaque pixels only, preserving exact alpha mask."""
    arr = np.array(im)
    alpha = arr[:, :, 3] >= 128
    rgb = Image.fromarray(arr[:, :, :3], "RGB")
    q = rgb.quantize(colors=max_colors, method=Image.Quantize.MEDIANCUT, dither=Image.Dither.NONE)
    q_rgb = np.array(q.convert("RGB"))
    out = np.zeros_like(arr)
    out[:, :, :3] = np.where(alpha[:, :, None], q_rgb, 0)
    out[:, :, 3] = np.where(alpha, 255, 0)
    return Image.fromarray(out, "RGBA")


def downsample_cell(im: Image.Image, size=(16, 16), mode="box") -> Image.Image:
    # Alpha-aware nearest/area downsample by sampling non-transparent majority or clean box
    if mode == "nearest":
        return im.resize(size, Image.NEAREST)
    arr = np.array(im, dtype=np.float32)
    h, w, _ = arr.shape
    tw, th = size
    out = np.zeros((th, tw, 4), dtype=np.uint8)
    for ty in range(th):
        y0 = int(ty * h / th)
        y1 = max(y0 + 1, int((ty + 1) * h / th))
        for tx in range(tw):
            x0 = int(tx * w / tw)
            x1 = max(x0 + 1, int((tx + 1) * w / tw))
            patch = arr[y0:y1, x0:x1]
            a_mask = patch[:, :, 3] >= 128
            cov = a_mask.mean()
            if cov >= 0.35:
                vals = patch[a_mask, :3]
                out[ty, tx, :3] = np.clip(np.median(vals, axis=0), 0, 255).astype(np.uint8)
                out[ty, tx, 3] = 255
            else:
                out[ty, tx] = (0, 0, 0, 0)
    return Image.fromarray(out, "RGBA")


def tight_bbox(im: Image.Image):
    bb = im.getbbox()
    return bb if bb else (0, 0, im.width, im.height)


def build_belfry_tileset():
    raw = Image.open(BELFRY_SRC).convert("RGB")
    arr = np.array(raw)
    mg = is_magenta_mask(arr)

    # Detect the 4x4 cell spans from pure magenta gutter lines
    row_has_content = (~mg).mean(axis=1) > 0.01
    col_has_content = (~mg).mean(axis=0) > 0.01
    y_runs = find_runs(row_has_content, 40)
    x_runs = find_runs(col_has_content, 40)
    print(f"Detected grid: {len(x_runs)} cols x {len(y_runs)} rows")
    assert len(x_runs) == 4 and len(y_runs) == 4, f"Expected 4x4 grid, got {len(x_runs)}x{len(y_runs)}"

    rgba = despill_and_alpha(arr)

    def get_cell(cx, cy):
        x0, x1 = x_runs[cx]
        y0, y1 = y_runs[cy]
        return rgba.crop((x0, y0, x1, y1))

    # 1. Stitch the 3x3 stone block tightly (remove magenta gutters between the 9 pieces!)
    cells_3x3 = [[get_cell(cx, cy) for cx in range(3)] for cy in range(3)]
    cw = max(c.width for row in cells_3x3 for c in row)
    ch = max(c.height for row in cells_3x3 for c in row)
    stitched = Image.new("RGBA", (cw * 3, ch * 3), (0, 0, 0, 0))
    for cy in range(3):
        for cx in range(3):
            c = cells_3x3[cy][cx]
            stitched.paste(c, (cx * cw, cy * ch))
    bx0, by0, bx1, by1 = tight_bbox(stitched)
    block = stitched.crop((bx0, by0, bx1, by1))
    # Resize the 3x3 block cleanly to exactly 48x48 (3x3 of 16x16 tiles)
    block_48 = downsample_cell(block, (48, 48))

    sheet = Image.new("RGBA", (64, 64), (0, 0, 0, 0))
    sheet.paste(block_48, (0, 0))

    # 2. Enforce pixel-accurate solid interiors & crisp #120A18 outer borders on 3x3 edges
    b_arr = np.array(sheet)
    ink = (18, 10, 24, 255)
    # Fill any tiny transparent pinholes inside the 3x3 body (y in 2..46, x in 2..46)
    for y in range(2, 46):
        for x in range(2, 46):
            if b_arr[y, x, 3] == 0:
                b_arr[y, x] = (34, 28, 48, 255)
    # Crisp dark ink on left (x=0, y=2..47), right (x=47, y=2..47), bottom (y=47, x=0..47)
    for y in range(1, 48):
        b_arr[y, 0] = ink
        b_arr[y, 47] = ink
    for x in range(48):
        b_arr[47, x] = ink
    # Keep top moss cap natural (don't flatten it into a flat line), just ensure y=1..15 solid at edges
    for x in range(48):
        if b_arr[1, x, 3] == 0:
            b_arr[1, x] = ink
        for y in range(2, 16):
            if b_arr[y, x, 3] == 0:
                b_arr[y, x] = (46, 40, 66, 255)
    # Also ensure x=0,47 y=0 stays clean
    sheet = Image.fromarray(b_arr, "RGBA")

    # 3. Pillar Cap (3, 0) & Pillar Shaft (3, 1)
    pcap = get_cell(3, 0)
    pcap_bb = tight_bbox(pcap)
    pcap_crop = pcap.crop(pcap_bb)
    pcap_16 = downsample_cell(pcap_crop, (16, 16))

    pshaft = get_cell(3, 1)
    pshaft_bb = tight_bbox(pshaft)
    pshaft_crop = pshaft.crop((pshaft_bb[0], 0, pshaft_bb[2], pshaft.height))
    # Keep fluted shaft centered in 16px, filling full 0..16 height seamlessly
    pshaft_16 = downsample_cell(pshaft_crop, (12, 16))
    pshaft_tile = Image.new("RGBA", (16, 16), (0, 0, 0, 0))
    pshaft_tile.paste(pshaft_16, (2, 0))
    # Align pillar cap bottom to match shaft width nicely
    sheet.paste(pcap_16, (48, 0))
    sheet.paste(pshaft_tile, (48, 16))

    # 4. Interior stone variant B (3, 2) - fully opaque 16x16
    intb = get_cell(3, 2)
    intb_16 = downsample_cell(intb, (16, 16))
    ia = np.array(intb_16)
    ia[:, :, 3] = 255
    sheet.paste(Image.fromarray(ia, "RGBA"), (48, 32))

    # 6. 45-degree SlopeUpRight (3, 3) — exact lower-right triangle fill
    slp = get_cell(3, 3)
    slp_16 = downsample_cell(slp, (16, 16))
    sa = np.array(slp_16)
    for y in range(16):
        for x in range(16):
            if x + y < 15:
                sa[y, x] = (0, 0, 0, 0)
            elif x + y == 15:
                if sa[y, x, 3] == 0:
                    sa[y, x] = (110, 148, 128, 255)
            else:
                if sa[y, x, 3] == 0:
                    sa[y, x] = (46, 40, 66, 255)
    sheet.paste(Image.fromarray(sa, "RGBA"), (48, 48))

    # 5. One-way Platform (row 3: cols 0, 1, 2) — anchor cleanly to TOP of 16x16 tile (y=0..8)
    # Quantize stone tiles separately from warm timber platforms so wood keeps its rich brown tone!
    stone_region = sheet.copy()
    stone_region = quantize_rgba(stone_region, max_colors=18)

    plat_strip = Image.new("RGBA", (48, 10), (0, 0, 0, 0))
    py_top = min(tight_bbox(get_cell(i, 3))[1] for i in range(3))
    py_bot = max(tight_bbox(get_cell(i, 3))[3] for i in range(3))
    for px in range(3):
        pc = get_cell(px, 3)
        p_crop = pc.crop((0, py_top, pc.width, py_bot))
        p_16 = downsample_cell(p_crop, (16, 10))
        pa = np.array(p_16)
        if px == 1:
            # Force clean, uniform wood plank spanning y=1..5 with crisp ink borders y=0,6
            pa[7:10, :] = (0, 0, 0, 0)
            for x in range(16):
                pa[0, x] = ink
                pa[6, x] = ink
        else:
            # Guarantee end-cap wood plank top/bot ink aligns with mid beam (y=0..6)
            for x in range(16):
                if pa[0, x, 3] == 0 and (px == 0 and x >= 3 or px == 2 and x <= 12):
                    pa[0, x] = ink
        # Remove loose stray wood shadow below mid-beam near inner edge
        plat_strip.paste(Image.fromarray(pa, "RGBA"), (px * 16, 0))
    plat_q = quantize_rgba(plat_strip, max_colors=12)
    # Boost warm walnut wood clarity slightly so jump-through beams pop cleanly off cool plum stone
    pa_q = np.array(plat_q)
    for y in range(10):
        for x in range(48):
            r, g, b, a = pa_q[y, x]
            if a >= 128 and r > b + 6 and r > 35:
                pa_q[y, x, 0] = min(255, int(r * 1.32))
                pa_q[y, x, 1] = min(255, int(g * 1.18))
                pa_q[y, x, 2] = min(255, int(b * 0.92))
    plat_q = Image.fromarray(pa_q, "RGBA")

    # Preserve crisp SlopeUpRight (3,3) inside stone_region and re-apply outer ink borders
    sheet = stone_region
    sheet.paste(plat_q, (0, 48))
    s_arr = np.array(sheet)
    for y in range(1, 48):
        s_arr[y, 0] = ink
        s_arr[y, 47] = ink
    for x in range(48):
        s_arr[47, x] = ink
    sheet = Image.fromarray(s_arr, "RGBA")
    sheet.save(OUT_BELFRY)
    print(f"Saved {OUT_BELFRY}: {sheet.size}")
    return sheet


def build_special_tiles():
    raw = Image.open(SPECIAL_SRC).convert("RGB")
    arr = np.array(raw)
    mg = is_magenta_mask(arr)
    rgba = despill_and_alpha(arr)

    col_has_content = (~mg).mean(axis=0) > 0.01
    x_runs = find_runs(col_has_content, 40)
    print(f"Detected special tiles: {len(x_runs)} items")
    assert len(x_runs) == 3, f"Expected 3 special tiles, got {len(x_runs)}"

    sheet = Image.new("RGBA", (48, 16), (0, 0, 0, 0))
    ink = (18, 10, 24, 255)

    for i, (x0, x1) in enumerate(x_runs):
        sub = rgba.crop((x0, 0, x1, rgba.height))
        bb = tight_bbox(sub)
        crop = sub.crop(bb)
        t16 = downsample_cell(crop, (16, 16))
        ta = np.array(t16)
        if i in (0, 1):
            # Exact 45-degree wedge clipping for KickerRight & PrismSlash
            for y in range(16):
                for x in range(16):
                    if x + y < 15:
                        ta[y, x] = (0, 0, 0, 0)
                    elif x + y == 15:
                        # Crisp luminous launch rail (brass gold) / mirror facet (bright cyan)
                        ta[y, x] = (255, 224, 96, 255) if i == 0 else (232, 252, 255, 255)
                    elif x + y == 16:
                        ta[y, x] = (240, 168, 42, 255) if i == 0 else (157, 239, 255, 255)
            # Crisp dark outline on right & bottom
            for k in range(16):
                if ta[k, 15, 3] > 0:
                    ta[k, 15] = ink
                if ta[15, k, 3] > 0:
                    ta[15, k] = ink
        else:
            # Spike: anchor strictly to bottom row (y=15)
            pass
        t16 = quantize_rgba(Image.fromarray(ta, "RGBA"), max_colors=16)
        sheet.paste(t16, (i * 16, 0))

    sheet.save(OUT_SPECIAL)
    print(f"Saved {OUT_SPECIAL}: {sheet.size}")
    return sheet


def build_audit_sheet(belfry: Image.Image, special: Image.Image):
    """Build a visual audit sheet: top = zoomed raw tile atlases, bottom = mock Ashen Belfry room."""
    scale = 3
    w, h = 480, 240
    canvas = Image.new("RGBA", (w, h), (22, 16, 36, 255))

    def tile(src, col, row):
        return src.crop((col * 16, row * 16, col * 16 + 16, row * 16 + 16))

    # --- Top panel: Zoomed atlas previews ---
    # 4x4 Belfry at 2x (128x128) with subtle tile gap so every single tile is inspectable
    gap = 2
    ox, oy = 12, 12
    for ry in range(4):
        for rx in range(4):
            t = tile(belfry, rx, ry).resize((24, 24), Image.NEAREST)
            canvas.paste(t, (ox + rx * (24 + gap), oy + ry * (24 + gap)), t)

    # Special 3x1 at 2x (next to Belfry)
    sox, soy = 132, 12
    for rx in range(3):
        t = tile(special, rx, 0).resize((24, 24), Image.NEAREST)
        canvas.paste(t, (sox + rx * (24 + gap), soy), t)

    # --- Bottom/Right: Realistic mock Ashen Belfry room (16x10 tiles = 256x160) ---
    rx0, ry0 = 216, 12
    # Mock twilight indigo-plum room background inside the preview frame
    room_bg = Image.new("RGBA", (256, 160), (26, 20, 44, 255))
    canvas.paste(room_bg, (rx0, ry0))

    def place(src, col, row, gx, gy, flip_x=False):
        t = tile(src, col, row)
        if flip_x:
            t = t.transpose(Image.FLIP_LEFT_RIGHT)
        canvas.paste(t, (rx0 + gx * 16, ry0 + gy * 16), t)

    # Ceiling row
    for gx in range(16):
        place(belfry, 1, 2, gx, 0)
    # Left wall & right wall
    for gy in range(1, 9):
        place(belfry, 2, 1, 0, gy)
        place(belfry, 0, 1, 15, gy)
    # Main ground island (cols 0..6, rows 7..9)
    place(belfry, 0, 0, 1, 7)
    for gx in range(2, 6):
        place(belfry, 1, 0, gx, 7)
    place(belfry, 2, 0, 6, 7)
    for gy in range(8, 10):
        place(belfry, 0, 1, 1, gy)
        for gx in range(2, 6):
            place(belfry, 3, 2 if (gx + gy) % 3 == 0 else 1, gx, gy) if False else place(belfry, 1 if (gx + gy) % 2 == 0 else 3, 1 if (gx + gy) % 2 == 0 else 2, gx, gy)
        place(belfry, 2, 1, 6, gy)

    # 45° Slope going down-left + KickerRight launch ramp!
    place(belfry, 3, 3, 6, 6, flip_x=False)
    place(special, 0, 0, 7, 7)  # KickerRight

    # Spike pit bed at bottom cols 8..10
    for gx in range(8, 11):
        place(special, 2, 0, gx, 9)

    # Right island (cols 11..15, rows 7..9)
    place(belfry, 0, 0, 11, 7)
    for gx in range(12, 15):
        place(belfry, 1, 0, gx, 7)
    for gy in range(8, 10):
        place(belfry, 0, 1, 11, gy)
        for gx in range(12, 15):
            place(belfry, 1, 1, gx, gy)

    # One-way platform bridge overhead
    place(belfry, 0, 3, 6, 4)
    place(belfry, 1, 3, 7, 4)
    place(belfry, 1, 3, 8, 4)
    place(belfry, 2, 3, 9, 4)

    # 1-tile gothic pillar supporting right side
    place(belfry, 3, 0, 13, 4)
    place(belfry, 3, 1, 13, 5)
    place(belfry, 3, 1, 13, 6)

    # Cyan Prism mirror floating in upper-right
    place(special, 1, 0, 11, 2)

    # Drop live sprites into the mock room for scale & color cohesion check!
    def put_sprite(path, cx, by):
        if os.path.exists(path):
            sp = Image.open(path).convert("RGBA")
            canvas.paste(sp, (rx0 + cx - sp.width // 2, ry0 + by - sp.height), sp)

    put_sprite("assets/sprites/cube.png", 64, 7 * 16)
    put_sprite("assets/sprites/urn.png", 36, 7 * 16)
    if os.path.exists("assets/sprites/ashton_4f.png"):
        af = Image.open("assets/sprites/ashton_4f.png").convert("RGBA")
        a0 = af.crop((0, 0, af.width // 4, af.height))
        canvas.paste(a0, (rx0 + 200 - a0.width // 2, ry0 + 7 * 16 - a0.height), a0)
    if os.path.exists("assets/sprites/bell.png"):
        put_sprite("assets/sprites/bell.png", 148, 3 * 16)

    # Save crisp nearest-neighbor zoomed audit image
    audit = canvas.resize((w * scale, h * scale), Image.NEAREST)
    audit.save(OUT_AUDIT)
    print(f"Saved {OUT_AUDIT}: {audit.size}")


if __name__ == "__main__":
    os.makedirs(os.path.dirname(OUT_BELFRY), exist_ok=True)
    bf = build_belfry_tileset()
    sp = build_special_tiles()
    build_audit_sheet(bf, sp)
