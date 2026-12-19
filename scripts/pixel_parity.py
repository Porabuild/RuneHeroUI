#!/usr/bin/env python3
"""Pixel-by-pixel parity harness comparing 48 RuneHeroUI tiles (light & dark) to HeroGPUI v3."""

from __future__ import annotations

import argparse
from concurrent.futures import ThreadPoolExecutor, as_completed
import json
from pathlib import Path
import re
import statistics
import subprocess
import sys
from typing import Any

from PIL import Image, ImageChops, ImageDraw, ImageFont

DEFAULT_REF_DIR = Path("/home/antigravity/Porabuild/HeroGPUI/.shots")
TILE_W = 624
TILE_H = 361
HEADER_H = 56
ROW_SCALE_W = 1440
ROW_SCALE_H = 308
ROWS_PER_SHEET = 12
THEMES = ("light", "dark")

ALL_SLUGS = [
    "accordion",
    "alert",
    "alertdialog",
    "autocomplete",
    "avatar",
    "badge",
    "breadcrumbs",
    "button",
    "buttongroup",
    "calendar",
    "card",
    "checkbox",
    "checkboxgroup",
    "chip",
    "closebutton",
    "colorarea",
    "colorfield",
    "colorpicker",
    "colorslider",
    "colorswatch",
    "colorswatchpicker",
    "combobox",
    "datefield",
    "datepicker",
    "daterangepicker",
    "disclosure",
    "drawer",
    "dropdown",
    "fieldset",
    "form",
    "input",
    "inputgroup",
    "inputotp",
    "kbd",
    "label-messages",
    "link",
    "listbox",
    "meter",
    "modal",
    "numberfield",
    "pagination",
    "popover",
    "progressbar",
    "progresscircle",
    "radiogroup",
    "rangecalendar",
    "scrollshadow",
    "searchfield",
    "select",
    "separator",
    "skeleton",
    "slider",
    "spinner",
    "surface",
    "switch",
    "table",
    "tabs",
    "taggroup",
    "textarea",
    "textfield",
    "timefield",
    "toast",
    "togglebutton",
    "toolbar",
    "tooltip",
    "typography",
]

STATE_SLUGS = [
    "dropdown-open",
    "select-open",
    "combobox-open",
    "autocomplete-open",
    "tooltip-open",
    "toast-open",
    "colorpicker-open",
    "datepicker-open",
    "daterangepicker-open",
    "button-variants",
    "input-states",
    "checkbox-states",
    "switch-states",
    "tabs-secondary",
    "alert-statuses",
    "badge-variants",
    "chip-variants",
    "slider-states",
]

SCRIM_SLUGS = {"modal", "alertdialog", "drawer"}

WARNING_RE = re.compile(
    r"(0(?:\.0+)?\s*pt\s*tall|missing\s+key|no\s+element|not\s+shown|"
    r"overflow|overlap|panic|warning:|error:)",
    re.IGNORECASE,
)

# Precomputed LUTs avoid per-pixel Python loops.
_GT4_LUT = [255 if v > 4 else 0 for v in range(256)]
_GT8_LUT = [255 if v > 8 else 0 for v in range(256)]
_GT24_LUT = [255 if v > 24 else 0 for v in range(256)]
_AMP4_LUT = [min(255, v * 4) for v in range(256)] * 3


def load_font(size: int, bold: bool = False) -> ImageFont.FreeTypeFont | ImageFont.ImageFont:
    candidates = (
        [
            "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf",
            "/usr/share/fonts/truetype/liberation/LiberationSans-Bold.ttf",
        ]
        if bold
        else [
            "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
            "/usr/share/fonts/truetype/liberation/LiberationSans-Regular.ttf",
        ]
    )
    for path in candidates:
        if Path(path).exists():
            return ImageFont.truetype(path, size=size)
    return ImageFont.load_default()


def extract_warnings(stderr: str) -> list[str]:
    return [line.strip() for line in stderr.splitlines() if line.strip() and WARNING_RE.search(line)]


def ref_path_for(ref_dir: Path, slug: str, theme: str) -> Path:
    ref_name = "label&messages" if slug == "label-messages" else slug
    suffix = "dark-v3" if theme == "dark" else "v3"
    return ref_dir / f"{ref_name}-tile-{suffix}.png"


def fg_mask(im: Image.Image, bg: tuple[int, int, int], lut: list[int]) -> Image.Image:
    bg_im = Image.new("RGB", im.size, bg)
    diff = ImageChops.difference(im, bg_im)
    r, g, b = diff.split()
    max_ch = ImageChops.lighter(ImageChops.lighter(r, g), b)
    return max_ch.point(lut)


def bbox_list(mask: Image.Image) -> list[int] | None:
    box = mask.getbbox()
    return list(box) if box is not None else None


def bbox_size(box: list[int] | None) -> tuple[int, int]:
    if box is None:
        return (0, 0)
    return (box[2] - box[0], box[3] - box[1])


def bbox_center(box: list[int] | None) -> tuple[float, float] | None:
    if box is None:
        return None
    return ((box[0] + box[2]) * 0.5, (box[1] + box[3]) * 0.5)


def rgb_mae_from_hist(hist: list[int], count_px: int) -> float:
    if count_px <= 0:
        return 0.0
    total = 0
    for ch in range(3):
        offset = ch * 256
        for val in range(1, 256):
            total += val * hist[offset + val]
    return total / (3.0 * count_px)


def mask_count(mask: Image.Image) -> int:
    # histogram()[255] is the exact count of non-zero pixels for a 0/255 L image.
    return mask.histogram()[255]


def shift_image(im: Image.Image, bg: tuple[int, int, int], sx: int, sy: int) -> Image.Image:
    if sx == 0 and sy == 0:
        return im
    out = Image.new("RGB", im.size, bg)
    out.paste(im, (sx, sy))
    return out


def shift_mask(mask: Image.Image, sx: int, sy: int) -> Image.Image:
    if sx == 0 and sy == 0:
        return mask
    out = Image.new("L", mask.size, 0)
    out.paste(mask, (sx, sy))
    return out


def eval_pair(
    ref_im: Image.Image,
    ref_mask: Image.Image,
    our_im: Image.Image,
    our_mask: Image.Image,
) -> tuple[float, float, int]:
    inter = ImageChops.darker(ref_mask, our_mask)
    union = ImageChops.lighter(ref_mask, our_mask)
    inter_px = mask_count(inter)
    union_px = mask_count(union)
    if union_px == 0:
        return (1.0, 0.0, 0)
    diff = ImageChops.difference(ref_im, our_im)
    mae = rgb_mae_from_hist(diff.histogram(mask=union), union_px)
    return (inter_px / union_px, mae, union_px)


def compute_metrics(slug: str, theme: str, ref_im: Image.Image, our_im: Image.Image) -> dict[str, Any]:
    ref_bg = ref_im.getpixel((4, 4))
    our_bg = our_im.getpixel((4, 4))
    total_px = ref_im.size[0] * ref_im.size[1]

    whole_diff = ImageChops.difference(ref_im, our_im)
    whole_mae = rgb_mae_from_hist(whole_diff.histogram(), total_px)
    wr, wg, wb = whole_diff.split()
    max_ch = ImageChops.lighter(ImageChops.lighter(wr, wg), wb)
    within_8_px = sum(max_ch.histogram()[:9])
    pct_within_8 = (100.0 * within_8_px) / total_px

    ref_mask = fg_mask(ref_im, ref_bg, _GT8_LUT)
    our_mask = fg_mask(our_im, our_bg, _GT8_LUT)
    fg_iou, fg_mae, union_px = eval_pair(ref_im, ref_mask, our_im, our_mask)

    ref_box = bbox_list(ref_mask)
    our_box = bbox_list(our_mask)
    rw, rh = bbox_size(ref_box)
    ow, oh = bbox_size(our_box)
    dw = ow - rw
    dh = oh - rh
    rc = bbox_center(ref_box)
    oc = bbox_center(our_box)
    dx_center = round(oc[0] - rc[0], 1) if (rc and oc) else 0.0
    dy_center = round(oc[1] - rc[1], 1) if (rc and oc) else 0.0

    # Shift search: coarse step 2 over -12..=12, then fine ±1 around best.
    best_sx, best_sy = 0, 0
    best_mae = fg_mae
    best_iou = fg_iou

    def check_shift(sx: int, sy: int) -> None:
        nonlocal best_sx, best_sy, best_mae, best_iou
        s_im = shift_image(our_im, our_bg, sx, sy)
        s_mask = shift_mask(our_mask, sx, sy)
        iou, mae, _ = eval_pair(ref_im, ref_mask, s_im, s_mask)
        if mae < best_mae - 1e-6 or (abs(mae - best_mae) <= 1e-6 and iou > best_iou):
            best_mae = mae
            best_iou = iou
            best_sx = sx
            best_sy = sy

    for sy in range(-12, 13, 2):
        for sx in range(-12, 13, 2):
            if sx == 0 and sy == 0:
                continue
            check_shift(sx, sy)

    cx, cy = best_sx, best_sy
    for sy in range(max(-12, cy - 1), min(12, cy + 1) + 1):
        for sx in range(max(-12, cx - 1), min(12, cx + 1) + 1):
            if sx == cx and sy == cy:
                continue
            check_shift(sx, sy)

    metrics: dict[str, Any] = {
        "slug": slug,
        "theme": theme,
        "ref_bg": list(ref_bg),
        "our_bg": list(our_bg),
        "whole_mae": round(whole_mae, 3),
        "pct_within_8": round(pct_within_8, 2),
        "fg_iou": round(fg_iou, 4),
        "fg_mae": round(fg_mae, 3),
        "fg_union_px": union_px,
        "ref_bbox": ref_box,
        "our_bbox": our_box,
        "dw": dw,
        "dh": dh,
        "dx_center": dx_center,
        "dy_center": dy_center,
        "best_shift": [best_sx, best_sy],
        "shifted_fg_mae": round(best_mae, 3),
        "shifted_fg_iou": round(best_iou, 4),
    }

    if ref_box is None:
        ref_mask_t4 = fg_mask(ref_im, ref_bg, _GT4_LUT)
        our_mask_t4 = fg_mask(our_im, our_bg, _GT4_LUT)
        t4_iou, t4_mae, _ = eval_pair(ref_im, ref_mask_t4, our_im, our_mask_t4)
        metrics["ref_bbox_t4"] = bbox_list(ref_mask_t4)
        metrics["our_bbox_t4"] = bbox_list(our_mask_t4)
        metrics["fg_iou_t4"] = round(t4_iou, 4)
        metrics["fg_mae_t4"] = round(t4_mae, 3)

    if slug in SCRIM_SLUGS:
        ref_card = bbox_list(fg_mask(ref_im, ref_bg, _GT24_LUT))
        our_card = bbox_list(fg_mask(our_im, our_bg, _GT24_LUT))
        metrics["ref_card_bbox"] = ref_card
        metrics["our_card_bbox"] = our_card

    return metrics


def make_diff_panel(
    ref_im: Image.Image,
    our_im: Image.Image,
    metrics: dict[str, Any],
    font_bold: ImageFont.FreeTypeFont | ImageFont.ImageFont,
    font_reg: ImageFont.FreeTypeFont | ImageFont.ImageFont,
) -> Image.Image:
    slug = metrics["slug"]
    theme = metrics["theme"]
    rw, rh = bbox_size(metrics["ref_bbox"])
    ow, oh = bbox_size(metrics["our_bbox"])
    sx, sy = metrics["best_shift"]

    diff_4x = ImageChops.difference(ref_im, our_im).point(_AMP4_LUT)
    canvas = Image.new("RGB", (TILE_W * 3, HEADER_H + TILE_H), (18, 18, 22))
    draw = ImageDraw.Draw(canvas)

    header = (
        f"{slug} ({theme}) | FG IoU={metrics['fg_iou']:.3f} | FG MAE={metrics['fg_mae']:.1f} | "
        f"BBox ref={rw}×{rh} ours={ow}×{oh} (dw={metrics['dw']:+d}, dh={metrics['dh']:+d}) | "
        f"shift=({sx:+d},{sy:+d})"
    )
    if "fg_iou_t4" in metrics:
        t4w, t4h = bbox_size(metrics["ref_bbox_t4"])
        header += f" | t4 IoU={metrics['fg_iou_t4']:.3f} (ref {t4w}×{t4h})"
    draw.text((12, 8), header, fill=(244, 244, 245), font=font_bold)

    # Bottom row: centered column headers above each 624px panel with zero overlap.
    draw.line([(0, 29), (TILE_W * 3, 29)], fill=(39, 39, 42), width=1)
    for col_i, txt in enumerate(["HeroGPUI v3 Ref", "RuneHeroUI", "4× Amplified Diff"]):
        center_x = col_i * TILE_W + TILE_W * 0.5
        draw.text((center_x, 42), txt, fill=(161, 161, 170), font=font_reg, anchor="mm")

    canvas.paste(ref_im, (0, HEADER_H))
    canvas.paste(our_im, (TILE_W, HEADER_H))
    canvas.paste(diff_4x, (TILE_W * 2, HEADER_H))

    # Crisp 1px column separators across label row and images.
    draw.line([(TILE_W, 29), (TILE_W, HEADER_H + TILE_H)], fill=(63, 63, 70), width=1)
    draw.line([(TILE_W * 2, 29), (TILE_W * 2, HEADER_H + TILE_H)], fill=(63, 63, 70), width=1)
    return canvas


def choose_rows_per_sheet(slug_count: int, requested: int | None = None) -> int:
    if requested is not None:
        return max(1, requested)
    if slug_count <= 0:
        return ROWS_PER_SHEET
    for candidate in (12, 11, 10):
        if slug_count % candidate == 0:
            return candidate
    return ROWS_PER_SHEET


def build_contact_sheets(
    diff_paths: dict[tuple[str, str], Path],
    slugs: list[str],
    sheets_dir: Path,
    rows_per_sheet: int | None = None,
) -> list[str]:
    sheets_dir.mkdir(parents=True, exist_ok=True)
    written: list[str] = []
    sorted_slugs = sorted(slugs)
    per_sheet = choose_rows_per_sheet(len(sorted_slugs), rows_per_sheet)
    for theme in THEMES:
        for idx in range(0, len(sorted_slugs), per_sheet):
            chunk = sorted_slugs[idx : idx + per_sheet]
            sheet_num = idx // per_sheet + 1
            sheet_h = len(chunk) * ROW_SCALE_H
            sheet = Image.new("RGB", (ROW_SCALE_W, sheet_h), (12, 12, 15))
            for row_i, slug in enumerate(chunk):
                panel_path = diff_paths.get((slug, theme))
                if panel_path is None or not panel_path.exists():
                    continue
                with Image.open(panel_path) as panel:
                    scaled = panel.resize((ROW_SCALE_W, ROW_SCALE_H), Image.Resampling.LANCZOS)
                sheet.paste(scaled, (0, row_i * ROW_SCALE_H))
            out_path = sheets_dir / f"{theme}-{sheet_num:02d}.png"
            sheet.save(out_path)
            written.append(out_path.name)
    return written


def render_one(
    bin_path: Path,
    slug: str,
    theme: str,
    out_path: Path,
    scene_prefix: str = "tile",
) -> tuple[str, str, int, list[str]]:
    if out_path.exists():
        out_path.unlink()
    cmd = [
        str(bin_path),
        "--scene",
        f"{scene_prefix}:{slug}",
        "--theme",
        theme,
        "--size",
        f"{TILE_W}x{TILE_H}",
        "--scale",
        "1",
        "--settle",
        "--snap",
        str(out_path),
    ]
    proc = subprocess.run(cmd, capture_output=True, text=True, check=False)
    warns = extract_warnings(proc.stderr)
    return (slug, theme, proc.returncode, warns)


def check_regressions(
    results: list[dict[str, Any]],
    check_min_iou: float | None,
    baseline_floors: Path | None,
    max_drop: float,
) -> tuple[bool, dict[str, Any]]:
    passed = True
    report: dict[str, Any] = {}

    if check_min_iou is not None:
        median_iou = statistics.median(r["fg_iou"] for r in results) if results else 0.0
        ok = bool(results) and median_iou + 1e-9 >= check_min_iou
        if not ok:
            passed = False
        report["min_median_iou"] = {
            "threshold": check_min_iou,
            "actual": round(median_iou, 4),
            "passed": ok,
        }

    if baseline_floors is not None:
        raw = json.loads(baseline_floors.read_text(encoding="utf-8"))
        base_map = {(t["slug"], t["theme"]): float(t["fg_iou"]) for t in raw.get("tiles", [])}
        shared = 0
        drops: list[dict[str, Any]] = []
        for r in results:
            key = (r["slug"], r["theme"])
            if key not in base_map:
                continue
            shared += 1
            base_iou = base_map[key]
            cur_iou = float(r["fg_iou"])
            delta = cur_iou - base_iou
            if delta < -max_drop - 1e-9:
                drops.append(
                    {
                        "slug": r["slug"],
                        "theme": r["theme"],
                        "baseline_fg_iou": round(base_iou, 4),
                        "current_fg_iou": round(cur_iou, 4),
                        "delta": round(delta, 4),
                    }
                )
        drops.sort(key=lambda d: (d["delta"], d["slug"], d["theme"]))
        ok = len(drops) == 0
        if not ok:
            passed = False
        report["baseline_floors"] = {
            "path": str(baseline_floors),
            "max_drop": max_drop,
            "shared_tiles": shared,
            "passed": ok,
            "regressions": drops,
        }

    return (passed, report)


def format_summary_md(
    results: list[dict[str, Any]],
    failures: list[dict[str, Any]],
    sheets: list[str],
    regression_checks: dict[str, Any] | None = None,
) -> str:
    sorted_rows = sorted(results, key=lambda r: (r["fg_iou"], -r["fg_mae"], r["slug"], r["theme"]))
    ious = [r["fg_iou"] for r in results]
    maes = [r["fg_mae"] for r in results]
    whole_maes = [r["whole_mae"] for r in results]
    within8 = [r["pct_within_8"] for r in results]

    lines = [
        f"# RuneHeroUI vs HeroGPUI v3 — {len(results)}-Tile Pixel Parity Summary",
        "",
        f"- **Tiles scored**: {len(results)} ({len(failures)} render failures)",
        f"- **Contact sheets**: {', '.join(sheets) if sheets else 'none'}",
    ]
    if results:
        lines.extend(
            [
                f"- **FG IoU**: median `{statistics.median(ious):.4f}` | mean `{statistics.mean(ious):.4f}` | min `{min(ious):.4f}` | max `{max(ious):.4f}`",
                f"- **FG MAE**: median `{statistics.median(maes):.2f}` | mean `{statistics.mean(maes):.2f}` | min `{min(maes):.2f}` | max `{max(maes):.2f}`",
                f"- **Whole MAE**: median `{statistics.median(whole_maes):.2f}` | mean `{statistics.mean(whole_maes):.2f}`",
                f"- **Pixels within ±8**: median `{statistics.median(within8):.2f}%` | mean `{statistics.mean(within8):.2f}%`",
            ]
        )

    if regression_checks:
        lines.extend(["", "## Regression Checks", ""])
        min_check = regression_checks.get("min_median_iou")
        if min_check is not None:
            status = "PASS" if min_check["passed"] else "FAIL"
            lines.append(
                f"- **Median FG IoU floor**: {status} (`{min_check['actual']:.4f}` vs threshold `{min_check['threshold']:.4f}`)"
            )
        base_check = regression_checks.get("baseline_floors")
        if base_check is not None:
            status = "PASS" if base_check["passed"] else "FAIL"
            lines.append(
                f"- **Baseline floors (`{Path(base_check['path']).name}`, max drop `{base_check['max_drop']:.4f}`)**: "
                f"{status} ({base_check['shared_tiles']} shared tiles, {len(base_check['regressions'])} regressions)"
            )
            for d in base_check["regressions"]:
                lines.append(
                    f"  - `{d['slug']} ({d['theme']})`: `{d['baseline_fg_iou']:.4f}` → `{d['current_fg_iou']:.4f}` (`{d['delta']:+.4f}`)"
                )

    warn_rows = [r for r in results if r.get("warnings")]
    if warn_rows:
        lines.extend(["", f"## Stderr Warnings ({sum(len(r['warnings']) for r in warn_rows)})", ""])
        for r in warn_rows:
            for w in r["warnings"]:
                lines.append(f"- `{r['slug']} ({r['theme']})`: {w}")

    if failures:
        lines.extend(["", "## Render Failures", ""])
        for f in failures:
            lines.append(f"- `{f['slug']} ({f['theme']})`: exit `{f['exit_code']}` {f.get('error', '')}")

    lines.extend(
        [
            "",
            "## Scorecard (Worst-First by FG IoU asc, FG MAE desc)",
            "",
            "| Slug | Theme | FG IoU | FG MAE | Whole MAE | ≤8 (%) | Ref BBox | Our BBox | dw | dh | Shift (sx,sy) | Shifted MAE | Shifted IoU |",
            "|---|---|---:|---:|---:|---:|---|---|---:|---:|---|---:|---:|",
        ]
    )
    for r in sorted_rows:
        rw, rh = bbox_size(r["ref_bbox"])
        ow, oh = bbox_size(r["our_bbox"])
        sx, sy = r["best_shift"]
        extra = ""
        if "fg_iou_t4" in r:
            t4w, t4h = bbox_size(r["ref_bbox_t4"])
            extra += f" (t4 IoU={r['fg_iou_t4']:.3f}, ref {t4w}×{t4h})"
        if "ref_card_bbox" in r:
            rcw, rch = bbox_size(r["ref_card_bbox"])
            ocw, och = bbox_size(r["our_card_bbox"])
            extra += f" (card {rcw}×{rch}→{ocw}×{och})"
        lines.append(
            f"| `{r['slug']}` | {r['theme']} | {r['fg_iou']:.3f} | {r['fg_mae']:.1f} | "
            f"{r['whole_mae']:.1f} | {r['pct_within_8']:.1f} | {rw}×{rh} | {ow}×{oh}{extra} | "
            f"{r['dw']:+d} | {r['dh']:+d} | ({sx:+d},{sy:+d}) | {r['shifted_fg_mae']:.1f} | {r['shifted_fg_iou']:.3f} |"
        )
    lines.append("")
    return "\n".join(lines)


def build_state_contact_sheets(
    render_paths: dict[tuple[str, str], Path],
    stats_map: dict[tuple[str, str], dict[str, Any]],
    slugs: list[str],
    sheets_dir: Path,
    font_bold: ImageFont.FreeTypeFont | ImageFont.ImageFont,
) -> list[str]:
    sheets_dir.mkdir(parents=True, exist_ok=True)
    written: list[str] = []
    cols = 3
    rows = 3
    per_sheet = cols * rows
    cell_header_h = 34
    cell_h = cell_header_h + TILE_H
    sheet_w = cols * TILE_W
    sheet_h = rows * cell_h

    for theme in THEMES:
        for idx in range(0, len(slugs), per_sheet):
            chunk = slugs[idx : idx + per_sheet]
            sheet_num = idx // per_sheet + 1
            sheet = Image.new("RGB", (sheet_w, sheet_h), (18, 18, 22))
            draw = ImageDraw.Draw(sheet)
            for pos, slug in enumerate(chunk):
                col_i = pos % cols
                row_i = pos // cols
                x0 = col_i * TILE_W
                y0 = row_i * cell_h
                rec = stats_map.get((slug, theme))
                if rec is not None:
                    bw, bh = bbox_size(rec.get("bbox"))
                    label = f"{slug} ({theme}) | fg={rec['pct_fg'] * 100.0:.1f}% | bbox={bw}×{bh}"
                    fg_color = (244, 244, 245) if rec["passed"] else (248, 113, 113)
                else:
                    label = f"{slug} ({theme}) | MISSING"
                    fg_color = (248, 113, 113)
                draw.rectangle([x0, y0, x0 + TILE_W - 1, y0 + cell_header_h - 1], fill=(24, 24, 27))
                draw.text((x0 + 12, y0 + 9), label, fill=fg_color, font=font_bold)
                rpath = render_paths.get((slug, theme))
                if rpath is not None and rpath.exists():
                    with Image.open(rpath) as im:
                        tile_im = im.convert("RGB")
                        if tile_im.size != (TILE_W, TILE_H):
                            tile_im = tile_im.resize((TILE_W, TILE_H), Image.Resampling.LANCZOS)
                        sheet.paste(tile_im, (x0, y0 + cell_header_h))
                draw.rectangle([x0, y0, x0 + TILE_W - 1, y0 + cell_h - 1], outline=(63, 63, 70), width=1)
            out_path = sheets_dir / f"states-{theme}-{sheet_num:02d}.png"
            sheet.save(out_path)
            written.append(out_path.name)
    return written


def format_states_summary_md(
    results: list[dict[str, Any]],
    failures: list[dict[str, Any]],
    sheets: list[str],
) -> str:
    passed = sum(1 for r in results if r["passed"])
    total_warns = sum(len(r.get("warnings", [])) for r in results)
    lines = [
        f"# RuneHeroUI — {len(results)}-Render Interactive State Parity Summary",
        "",
        f"- **Renders passed**: {passed}/{len(results)} ({len(failures)} render failures, {total_warns} warning lines)",
        f"- **Contact sheets**: {', '.join(sheets) if sheets else 'none'}",
        "",
        "| Slug | Theme | FG % | BBox | Exit | Warnings | Status |",
        "|---|---|---:|---|---:|---:|---|",
    ]
    for r in results:
        bw, bh = bbox_size(r.get("bbox"))
        status = "PASS" if r["passed"] else "FAIL"
        lines.append(
            f"| `{r['slug']}` | {r['theme']} | {r['pct_fg'] * 100.0:.2f}% | "
            f"{bw}×{bh} | {r['exit_code']} | {len(r.get('warnings', []))} | {status} |"
        )
    lines.append("")
    return "\n".join(lines)


def run_states_mode(args: argparse.Namespace, bin_path: Path, out_dir: Path) -> int:
    if args.only:
        slugs = [s.strip() for s in args.only.split(",") if s.strip()]
        unknown = [s for s in slugs if s not in STATE_SLUGS]
        if unknown:
            print(f"error: unknown state slug(s): {', '.join(unknown)}", file=sys.stderr)
            return 2
    else:
        slugs = list(STATE_SLUGS)

    renders_dir = out_dir / "renders"
    sheets_dir = out_dir / "sheets"
    renders_dir.mkdir(parents=True, exist_ok=True)
    sheets_dir.mkdir(parents=True, exist_ok=True)

    font_bold = load_font(14, bold=True)
    tasks = [(slug, theme) for slug in slugs for theme in THEMES]
    failures: list[dict[str, Any]] = []
    render_meta: dict[tuple[str, str], tuple[int, list[str]]] = {}
    render_paths: dict[tuple[str, str], Path] = {}

    print(f"Rendering {len(tasks)} state scene(s) with {args.jobs} worker(s) -> {renders_dir}")
    with ThreadPoolExecutor(max_workers=max(1, args.jobs)) as pool:
        future_map = {
            pool.submit(
                render_one,
                bin_path,
                slug,
                theme,
                renders_dir / f"{slug}-{theme}.png",
                "state",
            ): (slug, theme)
            for slug, theme in tasks
        }
        for fut in as_completed(future_map):
            slug, theme, code, warns = fut.result()
            out_png = renders_dir / f"{slug}-{theme}.png"
            render_meta[(slug, theme)] = (code, warns)
            if code != 0 or not out_png.exists():
                failures.append({"slug": slug, "theme": theme, "exit_code": code, "warnings": warns})
                print(f"  [FAIL] state:{slug} ({theme}) exit={code}", file=sys.stderr)
            else:
                render_paths[(slug, theme)] = out_png

    results: list[dict[str, Any]] = []
    stats_map: dict[tuple[str, str], dict[str, Any]] = {}
    for slug in slugs:
        for theme in THEMES:
            code, warns = render_meta.get((slug, theme), (-1, []))
            out_png = render_paths.get((slug, theme))
            if out_png is None:
                rec = {
                    "slug": slug,
                    "theme": theme,
                    "exit_code": code,
                    "warnings": warns,
                    "fg_px": 0,
                    "pct_fg": 0.0,
                    "bbox": None,
                    "passed": False,
                }
            else:
                with Image.open(out_png) as raw:
                    im = raw.convert("RGB")
                    bg = im.getpixel((4, 4))
                    mask = fg_mask(im, bg, _GT8_LUT)
                    fg_px = mask_count(mask)
                    total_px = im.size[0] * im.size[1]
                    pct_fg = fg_px / total_px if total_px else 0.0
                    box = bbox_list(mask)
                ok = code == 0 and len(warns) == 0 and pct_fg > 0.005
                rec = {
                    "slug": slug,
                    "theme": theme,
                    "exit_code": code,
                    "warnings": warns,
                    "fg_px": fg_px,
                    "pct_fg": round(pct_fg, 5),
                    "bbox": box,
                    "passed": ok,
                }
            results.append(rec)
            stats_map[(slug, theme)] = rec

    sheets = build_state_contact_sheets(render_paths, stats_map, slugs, sheets_dir, font_bold)
    summary_json = {
        "mode": "states",
        "bin": str(bin_path),
        "tile_size": [TILE_W, TILE_H],
        "count": len(results),
        "failures": failures,
        "sheets": sheets,
        "states": results,
    }
    (out_dir / "states-summary.json").write_text(json.dumps(summary_json, indent=2) + "\n", encoding="utf-8")
    (out_dir / "states-summary.md").write_text(format_states_summary_md(results, failures, sheets), encoding="utf-8")

    passed_count = sum(1 for r in results if r["passed"])
    total_warns = sum(len(r.get("warnings", [])) for r in results)
    print(f"States: {passed_count}/{len(results)} passed, {len(failures)} failed, {total_warns} warning line(s).")
    print(f"Sheets: {', '.join(sheets)}")
    print(f"Summary: {out_dir / 'states-summary.md'}")
    return 0 if (not failures and passed_count == len(results)) else 1


def parse_args() -> argparse.Namespace:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "--mode",
        choices=("tiles", "states"),
        default="tiles",
        help="Capture mode: tiles (HeroGPUI pixel parity, default) or states (18 interactive/open scenes)",
    )
    parser.add_argument("--bin", type=Path, required=True, help="Path to rune-heroui-gallery binary")
    parser.add_argument("--out-dir", type=Path, required=True, help="Output directory for renders, diffs, sheets, and scorecard")
    parser.add_argument("--ref-dir", type=Path, default=DEFAULT_REF_DIR, help="HeroGPUI .shots reference directory")
    parser.add_argument("--only", type=str, default=None, help="Comma-separated subset of slugs to run")
    parser.add_argument("--jobs", type=int, default=6, help="Parallel render workers (default: 6)")
    parser.add_argument(
        "--rows-per-sheet",
        type=int,
        default=None,
        help="Rows per contact sheet (default: auto-balanced from 12/11/10, e.g. 12 for 48 slugs, 11 for 66 slugs)",
    )
    parser.add_argument(
        "--check-min-iou",
        type=float,
        default=None,
        help="Exit 1 if median fg_iou across scored tiles falls below this threshold",
    )
    parser.add_argument(
        "--baseline-floors",
        type=Path,
        default=None,
        help="Path to a baseline scorecard.json; exit 1 if any shared tile drops more than --max-drop",
    )
    parser.add_argument(
        "--max-drop",
        type=float,
        default=0.03,
        help="Maximum allowed fg_iou drop vs --baseline-floors (default: 0.03)",
    )
    return parser.parse_args()


def main() -> int:
    args = parse_args()
    bin_path: Path = args.bin.resolve()
    out_dir: Path = args.out_dir.resolve()
    ref_dir: Path = args.ref_dir.resolve()

    if not bin_path.exists():
        print(f"error: gallery binary not found: {bin_path}", file=sys.stderr)
        return 2

    if args.mode == "states":
        return run_states_mode(args, bin_path, out_dir)

    baseline_floors: Path | None = None
    if args.baseline_floors is not None:
        baseline_floors = args.baseline_floors.resolve()
        if not baseline_floors.exists():
            print(f"error: baseline scorecard not found: {baseline_floors}", file=sys.stderr)
            return 2

    if args.only:
        slugs = [s.strip() for s in args.only.split(",") if s.strip()]
        unknown = [s for s in slugs if s not in ALL_SLUGS]
        if unknown:
            print(f"error: unknown slug(s): {', '.join(unknown)}", file=sys.stderr)
            return 2
    else:
        slugs = list(ALL_SLUGS)

    renders_dir = out_dir / "renders"
    diffs_dir = out_dir / "diffs"
    sheets_dir = out_dir / "sheets"
    renders_dir.mkdir(parents=True, exist_ok=True)
    diffs_dir.mkdir(parents=True, exist_ok=True)
    sheets_dir.mkdir(parents=True, exist_ok=True)

    font_bold = load_font(15, bold=True)
    font_reg = load_font(13, bold=False)

    tasks = [(slug, theme) for slug in slugs for theme in THEMES]
    failures: list[dict[str, Any]] = []
    render_warns: dict[tuple[str, str], list[str]] = {}
    render_ok: list[tuple[str, str]] = []

    print(f"Rendering {len(tasks)} tile(s) with {args.jobs} worker(s) -> {renders_dir}")
    with ThreadPoolExecutor(max_workers=max(1, args.jobs)) as pool:
        future_map = {
            pool.submit(render_one, bin_path, slug, theme, renders_dir / f"{slug}-{theme}.png"): (slug, theme)
            for slug, theme in tasks
        }
        for fut in as_completed(future_map):
            slug, theme, code, warns = fut.result()
            render_warns[(slug, theme)] = warns
            out_png = renders_dir / f"{slug}-{theme}.png"
            if code != 0 or not out_png.exists():
                failures.append({"slug": slug, "theme": theme, "exit_code": code, "warnings": warns})
                print(f"  [FAIL] {slug} ({theme}) exit={code}", file=sys.stderr)
            else:
                render_ok.append((slug, theme))

    results: list[dict[str, Any]] = []
    diff_paths: dict[tuple[str, str], Path] = {}

    for slug, theme in sorted(render_ok):
        ref_png = ref_path_for(ref_dir, slug, theme)
        our_png = renders_dir / f"{slug}-{theme}.png"
        if not ref_png.exists():
            failures.append({"slug": slug, "theme": theme, "exit_code": -1, "error": f"missing ref {ref_png}"})
            print(f"  [FAIL] {slug} ({theme}) missing ref: {ref_png}", file=sys.stderr)
            continue

        with Image.open(ref_png) as r_raw, Image.open(our_png) as o_raw:
            ref_im = r_raw.convert("RGB")
            our_im = o_raw.convert("RGB")
            if ref_im.size != (TILE_W, TILE_H):
                ref_im = ref_im.resize((TILE_W, TILE_H), Image.Resampling.LANCZOS)
            if our_im.size != (TILE_W, TILE_H):
                our_im = our_im.resize((TILE_W, TILE_H), Image.Resampling.LANCZOS)
            metrics = compute_metrics(slug, theme, ref_im, our_im)
            metrics["warnings"] = render_warns.get((slug, theme), [])
            panel = make_diff_panel(ref_im, our_im, metrics, font_bold, font_reg)
            panel_path = diffs_dir / f"{slug}-{theme}.png"
            panel.save(panel_path)
            diff_paths[(slug, theme)] = panel_path
            results.append(metrics)

    sheets = build_contact_sheets(diff_paths, slugs, sheets_dir, rows_per_sheet=args.rows_per_sheet)
    checks_ok, regression_checks = check_regressions(
        results,
        check_min_iou=args.check_min_iou,
        baseline_floors=baseline_floors,
        max_drop=args.max_drop,
    )

    scorecard: dict[str, Any] = {
        "ref_dir": str(ref_dir),
        "bin": str(bin_path),
        "tile_size": [TILE_W, TILE_H],
        "count": len(results),
        "failures": failures,
        "sheets": sheets,
        "tiles": sorted(results, key=lambda r: (r["fg_iou"], -r["fg_mae"], r["slug"], r["theme"])),
    }
    if regression_checks:
        scorecard["regression_checks"] = regression_checks
    (out_dir / "scorecard.json").write_text(json.dumps(scorecard, indent=2) + "\n", encoding="utf-8")
    summary_md = format_summary_md(results, failures, sheets, regression_checks=regression_checks or None)
    (out_dir / "summary.md").write_text(summary_md, encoding="utf-8")

    total_warns = sum(len(r.get("warnings", [])) for r in results)
    print(f"Scored {len(results)}/{len(tasks)} tile(s), {len(failures)} failed, {total_warns} warning line(s).")
    if results:
        ious = [r["fg_iou"] for r in results]
        maes = [r["fg_mae"] for r in results]
        print(
            f"FG IoU median={statistics.median(ious):.4f} mean={statistics.mean(ious):.4f} min={min(ious):.4f} | "
            f"FG MAE median={statistics.median(maes):.2f} mean={statistics.mean(maes):.2f}"
        )

    if regression_checks:
        min_check = regression_checks.get("min_median_iou")
        if min_check is not None:
            tag = "PASS" if min_check["passed"] else "FAIL"
            stream = sys.stdout if min_check["passed"] else sys.stderr
            print(
                f"Regression guard [min-median-iou]: {tag} "
                f"(actual={min_check['actual']:.4f}, threshold={min_check['threshold']:.4f})",
                file=stream,
            )
        base_check = regression_checks.get("baseline_floors")
        if base_check is not None:
            tag = "PASS" if base_check["passed"] else "FAIL"
            stream = sys.stdout if base_check["passed"] else sys.stderr
            print(
                f"Regression guard [baseline-floors]: {tag} "
                f"({base_check['shared_tiles']} shared tile(s), max_drop={base_check['max_drop']:.4f}, "
                f"{len(base_check['regressions'])} regression(s))",
                file=stream,
            )
            for d in base_check["regressions"]:
                print(
                    f"  - {d['slug']} ({d['theme']}): {d['baseline_fg_iou']:.4f} -> {d['current_fg_iou']:.4f} "
                    f"(delta={d['delta']:+.4f})",
                    file=sys.stderr,
                )

    print(f"Scorecard: {out_dir / 'scorecard.json'}")
    print(f"Summary:   {out_dir / 'summary.md'}")
    return 1 if (failures or not checks_ok) else 0


if __name__ == "__main__":
    raise SystemExit(main())
