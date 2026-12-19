#!/usr/bin/env python3
"""Record and compare RuneHeroUI parity stills, 60 fps videos, strips, and animation frames.

Subcommands:
  record  --phase before|after --bin PATH --out-dir DIR [--only stills,videos,anim]
  compare --before DIR --after DIR --out-dir DIR
"""

from __future__ import annotations

import argparse
import json
import math
import os
import re
import stat
import subprocess
import sys
import tempfile
from dataclasses import dataclass
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont

REPO_ROOT = Path(__file__).resolve().parent.parent
SCRIPTS_DIR = REPO_ROOT / "scripts" / "video_scripts"

SCENES: tuple[str, ...] = (
    "overview",
    "buttons",
    "buttons-extras",
    "surfaces",
    "surfaces-extras",
    "forms",
    "forms-inputs",
    "navigation",
    "navigation-extras",
    "overlays",
    "states",
    "rune-kit-interop",
    "modal-open",
    "alert-dialog-open",
    "drawer-open",
    "popover-open",
    "tooltip-open",
    "hover-card-open",
    "dropdown-open",
    "select-open",
    "combobox-open",
    "toast-open",
    "command-palette-open",
)


@dataclass(frozen=True)
class ClipSpec:
    name: str
    title: str
    scene: str
    theme: str
    duration: float
    script: str


CLIPS: tuple[ClipSpec, ...] = (
    ClipSpec("01-buttons", "Buttons, Groups, Toggles & Pending", "buttons", "light", 4.0, "01-buttons.json"),
    ClipSpec("02-surfaces", "Skeleton, Spinner, ScrollShadow & Alerts", "surfaces-extras", "dark", 3.5, "02-surfaces.json"),
    ClipSpec("03-forms-controls", "Switch, Checkbox, Radio, Slider & Progress", "forms", "light", 4.5, "03-forms-controls.json"),
    ClipSpec("04-forms-inputs", "Inputs, NumberField, OTP, Validation & ListBox", "forms-inputs", "dark", 5.0, "04-forms-inputs.json"),
    ClipSpec("05-navigation", "Tabs, Accordion & Disclosure", "navigation", "light", 4.8, "05-navigation.json"),
    ClipSpec("06-navigation-extras", "Breadcrumbs, Pagination & TagGroup", "navigation-extras", "dark", 3.5, "06-navigation-extras.json"),
    ClipSpec("07-overlays", "Modals, Popovers, Dropdown, Select, Toast & Cmd+K", "overlays", "dark", 7.0, "07-overlays.json"),
    ClipSpec("08-states-theme", "Forced States, OKLCH Accents & Live Dark Mode", "states", "light", 4.0, "08-states-theme.json"),
)

ANIM_GROUPS: tuple[tuple[str, str], ...] = (
    ("forms", "light"),
    ("forms", "dark"),
    ("surfaces-extras", "dark"),
)
ANIM_TIMES: tuple[float, ...] = (0.0, 0.35, 0.70, 1.05)
ANIM_REDUCED_AT: float = 0.50

VIDEO_W = 1200
VIDEO_H = 760
VIDEO_FPS = 60
STILL_SIZE = "1200x900"
BANNER_H = 48

WARNING_RE = re.compile(
    r"(0(?:\.0+)?\s*pt\s*tall|missing\s+key|no\s+element|not\s+shown|"
    r"overflow|overlap|panic|warning:|error:)",
    re.IGNORECASE,
)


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
        if os.path.exists(path):
            return ImageFont.truetype(path, size=size)
    return ImageFont.load_default()


def remove_if_exists(path: Path) -> None:
    if path.exists():
        path.unlink()


def extract_warnings(stderr: str) -> list[str]:
    return [line.strip() for line in stderr.splitlines() if line.strip() and WARNING_RE.search(line)]


def run_cmd(cmd: list[str]) -> subprocess.CompletedProcess[str]:
    return subprocess.run(cmd, text=True, capture_output=True, check=False)


def ffprobe_video(path: Path) -> dict[str, object]:
    proc = run_cmd(
        [
            "ffprobe",
            "-v",
            "error",
            "-select_streams",
            "v:0",
            "-show_entries",
            "stream=codec_name,width,height,r_frame_rate,pix_fmt",
            "-show_entries",
            "format=duration",
            "-of",
            "json",
            str(path),
        ]
    )
    if proc.returncode != 0:
        raise RuntimeError(f"ffprobe failed on {path}: {proc.stderr.strip()}")
    data = json.loads(proc.stdout)
    streams = data.get("streams") or []
    if not streams:
        raise RuntimeError(f"no video stream in {path}")
    stream = streams[0]
    fps_num, fps_den = (stream.get("r_frame_rate") or "0/1").split("/")
    fps = float(fps_num) / float(fps_den) if float(fps_den) else 0.0
    return {
        "codec": stream.get("codec_name", ""),
        "width": int(stream.get("width", 0)),
        "height": int(stream.get("height", 0)),
        "pix_fmt": stream.get("pix_fmt", ""),
        "fps": fps,
        "duration": float((data.get("format") or {}).get("duration", 0.0)),
    }


def verify_mp4(path: Path, expected_fps: float = VIDEO_FPS) -> tuple[bool, str]:
    try:
        info = ffprobe_video(path)
    except RuntimeError as exc:
        return False, str(exc)
    codec = info["codec"]
    w = int(info["width"])
    h = int(info["height"])
    fps = float(info["fps"])
    dur = float(info["duration"])
    ok = (
        codec == "h264"
        and w > 0
        and h > 0
        and w % 2 == 0
        and h % 2 == 0
        and dur > 0.1
        and abs(fps - expected_fps) < 0.5
    )
    desc = f"{codec} {w}x{h} {fps:.1f}fps {dur:.2f}s {path.stat().st_size:,}B"
    return ok, desc


def cmd_record(args: argparse.Namespace) -> int:
    binary = Path(args.bin).resolve()
    if not binary.is_file():
        print(f"error: gallery binary not found: {binary}", file=sys.stderr)
        return 2

    out_dir = Path(args.out_dir).resolve()
    stills_dir = out_dir / "stills"
    videos_dir = out_dir / "videos"
    strips_dir = out_dir / "strips"
    anim_dir = out_dir / "anim"
    for d in (stills_dir, videos_dir, strips_dir, anim_dir):
        d.mkdir(parents=True, exist_ok=True)

    wanted = {part.strip() for part in args.only.split(",") if part.strip()}
    results: list[tuple[str, str, bool, str, list[str]]] = []

    if "stills" in wanted:
        print(f"[{args.phase}] Capturing {len(SCENES) * 2} stills ({STILL_SIZE} @{args.still_scale}x)...")
        for scene in SCENES:
            for theme in ("light", "dark"):
                target = stills_dir / f"{scene}-{theme}.png"
                remove_if_exists(target)
                cmd = [
                    str(binary),
                    "--scene",
                    scene,
                    "--theme",
                    theme,
                    "--size",
                    STILL_SIZE,
                    "--scale",
                    str(args.still_scale),
                    "--settle",
                    "--snap",
                    str(target),
                ]
                proc = run_cmd(cmd)
                warns = extract_warnings(proc.stderr)
                ok = proc.returncode == 0 and target.is_file() and target.stat().st_size > 0
                detail = (
                    f"{target.stat().st_size:,}B"
                    if ok
                    else (proc.stderr.strip().splitlines()[-1] if proc.stderr.strip() else f"exit {proc.returncode}")
                )
                results.append(("still", f"{scene}-{theme}", ok, detail, warns))
                if not ok:
                    print(f"  FAIL still {scene}-{theme}: {detail}", file=sys.stderr)

    if "videos" in wanted:
        print(f"[{args.phase}] Recording {len(CLIPS)} videos ({VIDEO_W}x{VIDEO_H} @ {VIDEO_FPS}fps)...")
        for clip in CLIPS:
            script_path = SCRIPTS_DIR / clip.script
            if not script_path.is_file():
                results.append(("video", clip.name, False, f"missing script {script_path}", []))
                print(f"  FAIL video {clip.name}: missing script {script_path}", file=sys.stderr)
                continue
            video_out = videos_dir / f"{clip.name}.mp4"
            strip_out = strips_dir / f"{clip.name}.png"
            remove_if_exists(video_out)
            remove_if_exists(strip_out)
            total_frames = max(1, int(round(clip.duration * VIDEO_FPS)))
            every = max(1, math.ceil(total_frames / 8))
            cmd = [
                str(binary),
                "--scene",
                clip.scene,
                "--theme",
                clip.theme,
                "--size",
                f"{VIDEO_W}x{VIDEO_H}",
                "--scale",
                "1",
                "--fps",
                str(VIDEO_FPS),
                "--duration",
                f"{clip.duration:.2f}",
                "--script",
                str(script_path),
                "--keys",
                "bottom-left",
                "--pointer",
                "--video",
                str(video_out),
                "--strip",
                str(strip_out),
                "--every",
                str(every),
                "--cols",
                "8",
            ]
            proc = run_cmd(cmd)
            warns = extract_warnings(proc.stderr)
            ok = proc.returncode == 0 and video_out.is_file() and strip_out.is_file()
            if ok:
                probe_ok, detail = verify_mp4(video_out)
                ok = probe_ok
            else:
                detail = proc.stderr.strip().splitlines()[-1] if proc.stderr.strip() else f"exit {proc.returncode}"
            results.append(("video", clip.name, ok, detail, warns))
            status = "OK" if ok else "FAIL"
            print(f"  {status:4s} video {clip.name}: {detail}" + (f" ({len(warns)} warn)" if warns else ""))
            if not ok and proc.stderr.strip():
                for line in proc.stderr.strip().splitlines()[-8:]:
                    print(f"    | {line}", file=sys.stderr)

    if "anim" in wanted:
        print(f"[{args.phase}] Capturing animation progression frames...")
        for scene, theme in ANIM_GROUPS:
            for t in ANIM_TIMES:
                target = anim_dir / f"{scene}-{theme}-at-{t:.2f}.png"
                remove_if_exists(target)
                cmd = [
                    str(binary),
                    "--scene",
                    scene,
                    "--theme",
                    theme,
                    "--size",
                    STILL_SIZE,
                    "--scale",
                    str(args.still_scale),
                    "--at",
                    f"{t:.2f}",
                    "--snap",
                    str(target),
                ]
                proc = run_cmd(cmd)
                warns = extract_warnings(proc.stderr)
                ok = proc.returncode == 0 and target.is_file() and target.stat().st_size > 0
                detail = f"{target.stat().st_size:,}B" if ok else f"exit {proc.returncode}"
                results.append(("anim", target.stem, ok, detail, warns))
                if not ok:
                    print(f"  FAIL anim {target.stem}: {proc.stderr.strip()}", file=sys.stderr)

            reduced_target = anim_dir / f"{scene}-{theme}-reduced-motion.png"
            remove_if_exists(reduced_target)
            cmd = [
                str(binary),
                "--scene",
                scene,
                "--theme",
                theme,
                "--size",
                STILL_SIZE,
                "--scale",
                str(args.still_scale),
                "--prefer",
                "reduce-motion",
                "--at",
                f"{ANIM_REDUCED_AT:.2f}",
                "--snap",
                str(reduced_target),
            ]
            proc = run_cmd(cmd)
            warns = extract_warnings(proc.stderr)
            ok = proc.returncode == 0 and reduced_target.is_file() and reduced_target.stat().st_size > 0
            detail = f"{reduced_target.stat().st_size:,}B" if ok else f"exit {proc.returncode}"
            results.append(("anim", reduced_target.stem, ok, detail, warns))
            if not ok:
                print(f"  FAIL anim {reduced_target.stem}: {proc.stderr.strip()}", file=sys.stderr)

    print("\n=== Record Summary ===")
    print(f"Phase: {args.phase} | Output: {out_dir}")
    passed = sum(1 for r in results if r[2])
    failed = len(results) - passed
    total_warns = sum(len(r[4]) for r in results)
    for kind, name, ok, detail, warns in results:
        if not ok or warns or kind == "video":
            tag = "PASS" if ok else "FAIL"
            wtag = f" warn={len(warns)}" if warns else ""
            print(f"  [{tag}] {kind:5s} {name:38s} {detail}{wtag}")
            for w in warns[:5]:
                print(f"         ! {w}")
    print(f"Totals: {passed}/{len(results)} passed, {failed} failed, {total_warns} warning line(s).")
    return 0 if failed == 0 else 1


def make_banner(
    out_path: Path,
    width: int,
    height: int,
    left_label: str,
    center_label: str,
    right_label: str,
) -> None:
    img = Image.new("RGB", (width, height), (17, 19, 24))
    draw = ImageDraw.Draw(img)
    font_side = load_font(16, bold=True)
    font_center = load_font(18, bold=True)

    # Bottom hairline divider.
    draw.rectangle((0, height - 2, width, height), fill=(48, 54, 66))
    # Subtle center divider.
    draw.rectangle((width // 2 - 1, 8, width // 2 + 1, height - 8), fill=(58, 65, 80))

    cy = height // 2
    draw.text((20, cy), left_label, fill=(214, 219, 230), font=font_side, anchor="lm")
    draw.text((width // 2, cy), center_label, fill=(255, 255, 255), font=font_center, anchor="mm")
    draw.text((width - 20, cy), right_label, fill=(134, 239, 172), font=font_side, anchor="rm")
    img.save(out_path)


def make_row_label_banner(width: int, height: int, label: str, fg: tuple[int, int, int]) -> Image.Image:
    bar = Image.new("RGB", (width, height), (24, 27, 34))
    draw = ImageDraw.Draw(bar)
    draw.text((16, height // 2), label, fill=fg, font=load_font(15, bold=True), anchor="lm")
    return bar


def stitch_compare_strip(before_strip: Path, after_strip: Path, out_path: Path, title: str) -> None:
    with Image.open(before_strip) as b_raw, Image.open(after_strip) as a_raw:
        b_img = b_raw.convert("RGB")
        a_img = a_raw.convert("RGB")
        target_w = max(b_img.width, a_img.width)
        if b_img.width != target_w:
            b_img = b_img.resize((target_w, max(1, round(b_img.height * target_w / b_img.width))), Image.Resampling.LANCZOS)
        if a_img.width != target_w:
            a_img = a_img.resize((target_w, max(1, round(a_img.height * target_w / a_img.width))), Image.Resampling.LANCZOS)

        top_h = 44
        sub_h = 30
        gap = 8
        canvas = Image.new("RGB", (target_w, top_h + sub_h + b_img.height + gap + sub_h + a_img.height), (12, 14, 18))
        draw = ImageDraw.Draw(canvas)
        draw.rectangle((0, 0, target_w, top_h), fill=(17, 19, 24))
        draw.text((target_w // 2, top_h // 2), title, fill=(255, 255, 255), font=load_font(18, bold=True), anchor="mm")

        y = top_h
        canvas.paste(make_row_label_banner(target_w, sub_h, "BEFORE (baseline)", (214, 219, 230)), (0, y))
        y += sub_h
        canvas.paste(b_img, (0, y))
        y += b_img.height + gap
        canvas.paste(make_row_label_banner(target_w, sub_h, "AFTER (polished + animated)", (134, 239, 172)), (0, y))
        y += sub_h
        canvas.paste(a_img, (0, y))
        canvas.save(out_path)


def stitch_anim_sheet(before_dir: Path, after_dir: Path, scene: str, theme: str, out_path: Path) -> bool:
    suffixes = [f"at-{t:.2f}" for t in ANIM_TIMES] + ["reduced-motion"]
    labels = [f"t = {t:.2f}s" for t in ANIM_TIMES] + [f"reduce-motion @ {ANIM_REDUCED_AT:.2f}s"]
    before_paths = [before_dir / f"{scene}-{theme}-{s}.png" for s in suffixes]
    after_paths = [after_dir / f"{scene}-{theme}-{s}.png" for s in suffixes]
    if not all(p.is_file() for p in before_paths + after_paths):
        return False

    tile_w = 360
    with Image.open(before_paths[0]) as sample:
        tile_h = max(1, round(sample.height * tile_w / sample.width))
    pad = 10
    top_h = 46
    col_h = 28
    row_h = 28
    total_w = pad + len(suffixes) * (tile_w + pad)
    total_h = top_h + col_h + row_h + tile_h + pad + row_h + tile_h + pad

    canvas = Image.new("RGB", (total_w, total_h), (12, 14, 18))
    draw = ImageDraw.Draw(canvas)
    draw.rectangle((0, 0, total_w, top_h), fill=(17, 19, 24))
    draw.text(
        (total_w // 2, top_h // 2),
        f"Animation Progression — {scene} ({theme})",
        fill=(255, 255, 255),
        font=load_font(18, bold=True),
        anchor="mm",
    )
    col_font = load_font(14, bold=True)
    for idx, label in enumerate(labels):
        cx = pad + idx * (tile_w + pad) + tile_w // 2
        draw.text((cx, top_h + col_h // 2), label, fill=(195, 202, 214), font=col_font, anchor="mm")

    y = top_h + col_h
    canvas.paste(make_row_label_banner(total_w, row_h, "BEFORE (baseline)", (214, 219, 230)), (0, y))
    y += row_h
    for idx, path in enumerate(before_paths):
        with Image.open(path) as img:
            tile = img.convert("RGB").resize((tile_w, tile_h), Image.Resampling.LANCZOS)
        canvas.paste(tile, (pad + idx * (tile_w + pad), y))

    y += tile_h + pad
    canvas.paste(make_row_label_banner(total_w, row_h, "AFTER (polished + animated)", (134, 239, 172)), (0, y))
    y += row_h
    for idx, path in enumerate(after_paths):
        with Image.open(path) as img:
            tile = img.convert("RGB").resize((tile_w, tile_h), Image.Resampling.LANCZOS)
        canvas.paste(tile, (pad + idx * (tile_w + pad), y))

    canvas.save(out_path)
    return True


def cmd_compare(args: argparse.Namespace) -> int:
    before_dir = Path(args.before).resolve()
    after_dir = Path(args.after).resolve()
    out_dir = Path(args.out_dir).resolve()
    strips_out = out_dir / "strips"
    out_dir.mkdir(parents=True, exist_ok=True)
    strips_out.mkdir(parents=True, exist_ok=True)

    compare_mp4s: list[Path] = []
    failures = 0

    with tempfile.TemporaryDirectory(prefix="runeheroui-banner-") as tmp_str:
        tmp_dir = Path(tmp_str)
        for clip in CLIPS:
            b_vid = before_dir / "videos" / f"{clip.name}.mp4"
            a_vid = after_dir / "videos" / f"{clip.name}.mp4"
            if not b_vid.is_file() or not a_vid.is_file():
                print(f"FAIL compare {clip.name}: missing input mp4 ({b_vid.is_file()=}, {a_vid.is_file()=})", file=sys.stderr)
                failures += 1
                continue

            b_info = ffprobe_video(b_vid)
            a_info = ffprobe_video(a_vid)
            target_h = max(int(b_info["height"]), int(a_info["height"]))
            target_h = target_h + (target_h % 2)
            half_w = VIDEO_W + (VIDEO_W % 2)
            total_w = half_w * 2
            max_dur = max(float(b_info["duration"]), float(a_info["duration"]), clip.duration)

            banner_path = tmp_dir / f"{clip.name}-banner.png"
            make_banner(banner_path, total_w, BANNER_H, "BEFORE (baseline)", clip.title, "AFTER (polished + animated)")

            out_mp4 = out_dir / f"{clip.name}-compare.mp4"
            remove_if_exists(out_mp4)
            filter_graph = (
                f"[0:v]scale={half_w}:{target_h}:force_original_aspect_ratio=decrease,"
                f"pad={half_w}:{target_h}:(ow-iw)/2:(oh-ih)/2,setsar=1,"
                f"tpad=stop_mode=clone:stop_duration={max_dur:.3f},trim=duration={max_dur:.3f},setpts=PTS-STARTPTS[left];"
                f"[1:v]scale={half_w}:{target_h}:force_original_aspect_ratio=decrease,"
                f"pad={half_w}:{target_h}:(ow-iw)/2:(oh-ih)/2,setsar=1,"
                f"tpad=stop_mode=clone:stop_duration={max_dur:.3f},trim=duration={max_dur:.3f},setpts=PTS-STARTPTS[right];"
                f"[left][right]hstack=inputs=2[pair];"
                f"[2:v]format=yuv420p,loop=-1:size=1:start=0,setpts=N/({VIDEO_FPS}*TB),trim=duration={max_dur:.3f}[bar];"
                f"[bar][pair]vstack=inputs=2,format=yuv420p[out]"
            )
            cmd = [
                "ffmpeg",
                "-y",
                "-hide_banner",
                "-loglevel",
                "error",
                "-i",
                str(b_vid),
                "-i",
                str(a_vid),
                "-i",
                str(banner_path),
                "-filter_complex",
                filter_graph,
                "-map",
                "[out]",
                "-c:v",
                "libx264",
                "-preset",
                "medium",
                "-crf",
                "20",
                "-pix_fmt",
                "yuv420p",
                "-r",
                str(VIDEO_FPS),
                "-fps_mode",
                "cfr",
                "-movflags",
                "+faststart",
                "-t",
                f"{max_dur:.3f}",
                str(out_mp4),
            ]
            proc = run_cmd(cmd)
            if proc.returncode != 0:
                print(f"FAIL compare {clip.name}: {proc.stderr.strip()}", file=sys.stderr)
                failures += 1
                continue
            ok, desc = verify_mp4(out_mp4)
            print(f"  [{'PASS' if ok else 'FAIL'}] {clip.name}-compare.mp4: {desc}")
            if not ok:
                failures += 1
                continue
            compare_mp4s.append(out_mp4)

            b_strip = before_dir / "strips" / f"{clip.name}.png"
            a_strip = after_dir / "strips" / f"{clip.name}.png"
            if b_strip.is_file() and a_strip.is_file():
                strip_target = strips_out / f"{clip.name}-compare-strip.png"
                stitch_compare_strip(b_strip, a_strip, strip_target, f"{clip.name} — {clip.title}")

        for scene, theme in ANIM_GROUPS:
            sheet_out = strips_out / f"anim-{scene}-{theme}-compare.png"
            if stitch_anim_sheet(before_dir / "anim", after_dir / "anim", scene, theme, sheet_out):
                print(f"  [PASS] {sheet_out.name}: {sheet_out.stat().st_size:,}B")
            else:
                print(f"  [WARN] skipped {sheet_out.name} (missing anim frames)", file=sys.stderr)

        if compare_mp4s:
            concat_txt = tmp_dir / "concat.txt"
            concat_txt.write_text("".join(f"file '{p.as_posix()}'\n" for p in compare_mp4s), encoding="utf-8")
            full_mp4 = out_dir / "runeheroui-before-after-full.mp4"
            remove_if_exists(full_mp4)
            proc = run_cmd(
                [
                    "ffmpeg",
                    "-y",
                    "-hide_banner",
                    "-loglevel",
                    "error",
                    "-f",
                    "concat",
                    "-safe",
                    "0",
                    "-i",
                    str(concat_txt),
                    "-c",
                    "copy",
                    "-movflags",
                    "+faststart",
                    str(full_mp4),
                ]
            )
            if proc.returncode != 0:
                print(f"FAIL concat full mp4: {proc.stderr.strip()}", file=sys.stderr)
                failures += 1
            else:
                ok, desc = verify_mp4(full_mp4)
                print(f"  [{'PASS' if ok else 'FAIL'}] runeheroui-before-after-full.mp4: {desc}")
                if not ok:
                    failures += 1

    return 0 if failures == 0 else 1


def build_parser() -> argparse.ArgumentParser:
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    sub = parser.add_subparsers(dest="command", required=True)

    rec = sub.add_parser("record", help="Capture stills, 60 fps videos, strips, and anim frames")
    rec.add_argument("--phase", choices=("before", "after"), required=True)
    rec.add_argument("--bin", required=True, help="Path to built rune-heroui-gallery binary")
    rec.add_argument("--out-dir", required=True, help="Output directory")
    rec.add_argument("--only", default="stills,videos,anim", help="Comma-separated subset: stills,videos,anim")
    rec.add_argument("--still-scale", type=int, default=1, help="Pixel scale for stills and anim frames (default 1)")
    rec.set_defaults(func=cmd_record)

    cmp_p = sub.add_parser("compare", help="Stitch BEFORE|AFTER comparison MP4s, reel, and contact sheets")
    cmp_p.add_argument("--before", required=True, help="Directory produced by `record --phase before`")
    cmp_p.add_argument("--after", required=True, help="Directory produced by `record --phase after`")
    cmp_p.add_argument("--out-dir", required=True, help="Comparison output directory")
    cmp_p.set_defaults(func=cmd_compare)
    return parser


def main() -> int:
    parser = build_parser()
    args = parser.parse_args()
    return int(args.func(args))


if __name__ == "__main__":
    # Keep script executable bit untouched on direct invocation.
    _ = stat.S_IXUSR
    raise SystemExit(main())
