#!/usr/bin/env python3
"""
Pack, palette-lock, align, and visually audit multi-frame sprite sheets for
the abbey enemies & NPCs:
  - ash_husk_4f.png          (1x4 strip, cell 30x20)
  - censer_wisp_4f.png       (1x4 strip, cell 20x28)
  - merchant_4f.png          (1x4 strip, cell 24x38)
  - shield_acolyte_sheet.png (2x4 grid:  R0 WALK, R1 TELEGRAPH, cell 32x36)
  - kiln_brute_sheet.png     (3x4 grid:  R0 WALK, R1 TELEGRAPH, R2 SLAM, cell 48x44 — when present)
"""

from pathlib import Path
from PIL import Image, ImageDraw
import sys

sys.path.insert(0, str(Path(__file__).parent))
from build_boss_sheet import (
    extract_row_frames,
    clean_stray_magenta,
    strip_tiny_islands,
    body_center_x,
    quantize_global,
)
from process_sprite import crisp_cell_downsample


def pack_grid(
    row_specs: list[tuple[str, Path, int]],
    cell_w: int,
    cell_h: int,
    cols: int,
    max_colors: int,
    dst: Path,
    lock_idle_body: bool = False,
) -> Image.Image:
    rows = len(row_specs)
    master = Image.new("RGBA", (cell_w * cols, cell_h * rows), (0, 0, 0, 0))
    for r_idx, (label, src, target_max_h) in enumerate(row_specs):
        raw_frames = extract_row_frames(src, cols)
        max_raw_h = max(f.height for f in raw_frames)
        scale = target_max_h / max_raw_h
        sizes = []
        for c_idx, rf in enumerate(raw_frames):
            tw = min(cell_w - 2, max(1, round(rf.width * scale)))
            th = min(cell_h - 2, max(1, round(rf.height * scale)))
            df = strip_tiny_islands(clean_stray_magenta(crisp_cell_downsample(rf, tw, th)), min_pixels=8)
            bb = df.getbbox()
            if bb:
                df = df.crop(bb)
                tw, th = df.size
            sizes.append(f"{tw}x{th}")
            cx = body_center_x(df)
            ox = max(0, min(cell_w - tw, int(round(cell_w * 0.5 - cx))))
            oy = cell_h - th
            master.alpha_composite(df, (c_idx * cell_w + ox, r_idx * cell_h + oy))
        print(f"  {dst.name} R{r_idx} ({label:9s}): {', '.join(sizes)}")

    master = quantize_global(master, max_colors=max_colors)
    dst.parent.mkdir(parents=True, exist_ok=True)
    master.save(dst, "PNG")
    print(f"Saved {dst} ({master.width}x{master.height})")
    return master


def main() -> None:
    art = Path(r"C:\Users\thech\.gemini\antigravity\brain\3848f417-7ad8-4639-bdb0-bf2f4fe7c13c")
    out = Path(r"g:\The Cube\assets\sprites")

    sheets: list[tuple[str, Image.Image, int, int]] = []

    husk = pack_grid(
        [("WALK", art / "ash_husk_walk_spritesheet_v2_1798345338261.jpg", 18)],
        cell_w=30, cell_h=20, cols=4, max_colors=12, dst=out / "ash_husk_4f.png",
    )
    sheets.append(("ASH HUSK (4f)", husk, 30, 20))

    wisp = pack_grid(
        [("IDLE", art / "censer_wisp_idle_sheet_1798345316162.jpg", 26)],
        cell_w=22, cell_h=28, cols=4, max_colors=16, dst=out / "censer_wisp_4f.png",
    )
    sheets.append(("CENSER WISP (4f)", wisp, 22, 28))

    merch = pack_grid(
        [("IDLE", art / "abbey_merchant_idle_sheet_1798345319452.jpg", 36)],
        cell_w=24, cell_h=38, cols=4, max_colors=16, dst=out / "merchant_4f.png",
    )
    sheets.append(("MERCHANT (4f)", merch, 24, 38))

    acolyte = pack_grid(
        [
            ("WALK",      art / "shield_acolyte_march_sheet_1798345326137.jpg", 32),
            ("TELEGRAPH", art / "shield_acolyte_telegraph_sheet_v2_1798345335685.jpg", 32),
        ],
        cell_w=34, cell_h=36, cols=4, max_colors=16, dst=out / "shield_acolyte_sheet.png",
    )
    sheets.append(("SHIELD ACOLYTE (2x4)", acolyte, 34, 36))

    # Kiln Brute 3x4 (R0 WALK, R1 OVERHEAT TELEGRAPH, R2 SLAM)
    kb_w = art / "kiln_brute_walk_spritesheet_1798345593086.jpg"
    kb_t = art / "kiln_brute_overheat_windup_sheet_v2_1798345618606.jpg"
    kb_s = art / "kiln_brute_slam_sheet_v2_1798345615667.jpg"
    if kb_w.exists() and kb_t.exists() and kb_s.exists():
        brute = pack_grid(
            [("WALK", kb_w, 34), ("TELEGRAPH", kb_t, 40), ("SLAM", kb_s, 36)],
            cell_w=54, cell_h=44, cols=4, max_colors=16, dst=out / "kiln_brute_sheet.png",
        )
        sheets.append(("KILN BRUTE (3x4)", brute, 54, 44))

    # Render combined 4x visual audit contact sheet
    zoom = 4
    pad = 16
    max_w = max(s.width for _, s, _, _ in sheets) * zoom + pad * 2
    total_h = sum(s.height * zoom + pad + 18 for _, s, _, _ in sheets) + pad
    audit = Image.new("RGBA", (max_w, total_h), (24, 22, 36, 255))
    draw = ImageDraw.Draw(audit)
    y = pad
    for label, s, cw, ch in sheets:
        draw.text((pad, y), label, fill=(235, 220, 175, 255))
        y += 16
        # Cell guides
        rows = s.height // ch
        cols = s.width // cw
        for r in range(rows):
            for c in range(cols):
                x0 = pad + c * cw * zoom
                y0 = y + r * ch * zoom
                draw.rectangle([x0, y0, x0 + cw * zoom - 1, y0 + ch * zoom - 1], outline=(48, 44, 70, 255))
        audit.alpha_composite(s.resize((s.width * zoom, s.height * zoom), Image.Resampling.NEAREST), (pad, y))
        y += s.height * zoom + pad

    audit_path = art / "cast_sheets_audit.png"
    audit.save(audit_path, "PNG")
    print(f"Saved cast visual audit sheet: {audit_path}")


if __name__ == "__main__":
    main()
