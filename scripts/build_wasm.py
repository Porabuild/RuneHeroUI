#!/usr/bin/env python3
"""Build the RuneHeroUI Gallery for wasm32-unknown-unknown (browser WebGPU + CPU fallback)."""

from __future__ import annotations

import argparse
import gzip
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys
import tarfile
import tempfile
import tomllib

ROOT = Path(__file__).resolve().parent.parent
CARGO_TOML = ROOT / "Cargo.toml"
CARGO_LOCK = ROOT / "Cargo.lock"
INTER_FACES = ("Inter-Regular.ttf", "Inter-Medium.ttf", "Inter-SemiBold.ttf")


def sha256_hex(path: Path) -> str:
    return hashlib.sha256(path.read_bytes()).hexdigest()


def read_package_version() -> str:
    data = tomllib.loads(CARGO_TOML.read_text(encoding="utf-8"))
    return str(data["package"]["version"])


def read_wasm_bindgen_version() -> str:
    lock = tomllib.loads(CARGO_LOCK.read_text(encoding="utf-8"))
    for pkg in lock.get("package", []):
        if pkg.get("name") == "wasm-bindgen":
            return str(pkg["version"])
    raise RuntimeError("could not find wasm-bindgen in Cargo.lock")


def cargo_target_directory() -> Path:
    """Where Cargo puts finished artifacts; CARGO_TARGET_DIR can move it."""
    proc = subprocess.run(
        ["cargo", "metadata", "--format-version", "1", "--no-deps"],
        cwd=ROOT,
        capture_output=True,
        text=True,
        encoding="utf-8",
        check=True,
    )
    return Path(json.loads(proc.stdout)["target_directory"])


def git_commit_sha() -> str:
    proc = subprocess.run(
        ["git", "rev-parse", "HEAD"],
        cwd=ROOT,
        capture_output=True,
        text=True,
        check=False,
    )
    return proc.stdout.strip() if proc.returncode == 0 else "unknown"


def find_inter_faces_dir() -> Path | None:
    proc = subprocess.run(
        ["cargo", "metadata", "--format-version", "1", "--filter-platform", "wasm32-unknown-unknown"],
        cwd=ROOT,
        capture_output=True,
        text=True,
        check=True,
    )
    meta = json.loads(proc.stdout)
    for pkg in meta.get("packages", []):
        if pkg.get("name") in ("rune-text-fonts", "rune"):
            manifest_dir = Path(pkg["manifest_path"]).parent
            candidate = manifest_dir / "assets" / "web"
            if all((candidate / name).is_file() for name in INTER_FACES):
                return candidate
    return None


WASM_OPT_FEATURES = (
    "--enable-bulk-memory",
    "--enable-nontrapping-float-to-int",
    "--enable-sign-ext",
    "--enable-reference-types",
    "--enable-multivalue",
    "--enable-mutable-globals",
)


MIN_WASM_OPT_VERSION = 119


def wasm_opt_major_version(wasm_opt: str) -> int | None:
    proc = subprocess.run([wasm_opt, "--version"], capture_output=True, text=True, check=False)
    out = (proc.stdout or proc.stderr).strip()
    match = re.search(r"\b(\d+)\b", out)
    return int(match.group(1)) if match else None


def _read_uleb(data: bytes, pos: int) -> tuple[int, int]:
    val = 0
    shift = 0
    while True:
        byte = data[pos]
        pos += 1
        val |= (byte & 0x7F) << shift
        if not (byte & 0x80):
            return val, pos
        shift += 7


def check_externref_table_export(wasm_path: Path) -> tuple[bool, str]:
    data = wasm_path.read_bytes()
    if len(data) < 8 or data[:4] != b"\x00asm":
        return (False, "invalid wasm header")
    pos = 8
    tables: list[int] = []
    externref_export_idx: int | None = None
    while pos < len(data):
        sec_id = data[pos]
        pos += 1
        size, pos = _read_uleb(data, pos)
        end = pos + size
        if sec_id == 4:  # Table section
            count, p = _read_uleb(data, pos)
            for _ in range(count):
                elem_type = data[p]
                p += 1
                flags = data[p]
                p += 1
                _, p = _read_uleb(data, p)
                if flags & 1:
                    _, p = _read_uleb(data, p)
                tables.append(elem_type)
        elif sec_id == 7:  # Export section
            count, p = _read_uleb(data, pos)
            for _ in range(count):
                nlen, p = _read_uleb(data, p)
                name = data[p : p + nlen].decode("utf-8", "replace")
                p += nlen
                kind = data[p]
                p += 1
                idx, p = _read_uleb(data, p)
                if kind == 1 and name == "__wbindgen_externrefs":
                    externref_export_idx = idx
        pos = end
    if externref_export_idx is None:
        return (True, "no __wbindgen_externrefs table export")
    if externref_export_idx >= len(tables):
        return (
            False,
            f"__wbindgen_externrefs export index {externref_export_idx} out of range (tables={len(tables)})",
        )
    elem = tables[externref_export_idx]
    if elem != 0x6F:
        return (
            False,
            f"__wbindgen_externrefs points to table {externref_export_idx} with elemtype 0x{elem:02x} (expected 0x6f externref)",
        )
    return (True, f"__wbindgen_externrefs -> table {externref_export_idx} (0x6f externref)")


def validate_wasm(wasm_path: Path) -> tuple[bool, str]:
    ok, msg = check_externref_table_export(wasm_path)
    if not ok:
        return (False, msg)
    node = shutil.which("node")
    if node is None:
        return (True, f"{msg}; node not on PATH")
    proc = subprocess.run(
        [
            node,
            "-e",
            'const fs = require("fs"); new WebAssembly.Module(fs.readFileSync(process.argv[1]));',
            str(wasm_path),
        ],
        capture_output=True,
        text=True,
        check=False,
    )
    if proc.returncode != 0:
        return (False, (proc.stderr or proc.stdout).strip())
    return (True, msg)


def optimize_wasm(wasm_path: Path) -> None:
    wasm_opt = shutil.which("wasm-opt")
    if not wasm_opt:
        print("note: wasm-opt not found on PATH; skipping -Oz pass", file=sys.stderr)
        return
    ver = wasm_opt_major_version(wasm_opt)
    if ver is None or ver < MIN_WASM_OPT_VERSION:
        print(
            f"note: wasm-opt version {ver} < {MIN_WASM_OPT_VERSION}; skipping -Oz pass",
            file=sys.stderr,
        )
        return
    raw_bytes = wasm_path.read_bytes()
    raw_gz = len(gzip.compress(raw_bytes, compresslevel=9))
    with tempfile.NamedTemporaryFile(suffix=".wasm", delete=False) as tmp:
        tmp_path = Path(tmp.name)
    try:
        proc = subprocess.run(
            [
                wasm_opt,
                "-Oz",
                "--strip-debug",
                "--strip-dwarf",
                "--strip-producers",
                *WASM_OPT_FEATURES,
                str(wasm_path),
                "-o",
                str(tmp_path),
            ],
            capture_output=True,
            text=True,
            check=False,
        )
        if proc.returncode != 0:
            err = (proc.stderr or proc.stdout).strip()
            print(f"warning: wasm-opt -Oz failed ({err}); keeping unoptimized wasm", file=sys.stderr)
            return
        ok, err = validate_wasm(tmp_path)
        if not ok:
            print(
                f"warning: wasm-opt -Oz produced invalid wasm ({err}); keeping unoptimized wasm",
                file=sys.stderr,
            )
            return
        opt_bytes = tmp_path.read_bytes()
        opt_gz = len(gzip.compress(opt_bytes, compresslevel=9))
        if (opt_gz, len(opt_bytes)) < (raw_gz, len(raw_bytes)):
            wasm_path.write_bytes(opt_bytes)
            print(
                f"wasm-opt -Oz improved size: {len(raw_bytes)} -> {len(opt_bytes)} B "
                f"(gzip {raw_gz} -> {opt_gz} B)"
            )
        else:
            print(f"note: keeping unoptimized wasm (gzip {raw_gz} B <= -Oz {opt_gz} B)", file=sys.stderr)
    finally:
        tmp_path.unlink(missing_ok=True)


def write_index_html(out_dir: Path, js_hash16: str, wasm_hash16: str) -> None:
    html = f"""<!doctype html>
<html lang="en">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width,initial-scale=1,viewport-fit=cover">
  <meta name="color-scheme" content="dark light">
  <title>RuneHeroUI Gallery</title>
  <link rel="modulepreload" href="./app.js?v={js_hash16}">
  <link rel="preload" as="fetch" href="./app_bg.wasm?v={wasm_hash16}" crossorigin>
  <script>
    const params = new URLSearchParams(location.search);
    if (params.get("theme") === "light") {{
      document.documentElement.dataset.theme = "light";
    }}
    const embed = params.get("embed");
    if (embed === "1" || embed === "true") {{
      document.documentElement.dataset.embed = "1";
    }}
  </script>
  <style>
    html, body {{
      margin: 0;
      width: 100%;
      height: 100%;
      overflow: hidden;
      background: #060606;
      color: #eaf0fb;
      overscroll-behavior: none;
      touch-action: pinch-zoom;
      font: 13px/1.4 ui-monospace, SFMono-Regular, Menlo, monospace;
    }}
    html[data-theme="light"], html[data-theme="light"] body, html[data-theme="light"] #status {{
      background: #f6f6f6;
      color: #52525b;
    }}
    #status {{
      position: fixed;
      inset: 0;
      display: grid;
      place-items: center;
      background: #060606;
      color: #9ba6be;
      z-index: 10;
    }}
    html[data-embed="1"] #status {{
      display: none;
    }}
    html[data-embed="1"] #status.error {{
      display: grid;
    }}
    :focus-visible {{
      outline: 2px solid #5ee6e0;
      outline-offset: 2px;
    }}
  </style>
</head>
<body>
  <div id="status" role="status" aria-live="polite">Loading RuneHeroUI Gallery…</div>
  <script type="module">
    import init from "./app.js?v={js_hash16}";
    try {{
      await init({{ module_or_path: "./app_bg.wasm?v={wasm_hash16}" }});
      document.getElementById("status")?.remove();
    }} catch (error) {{
      const el = document.getElementById("status");
      if (el) {{
        el.className = "error";
        el.textContent = String(error);
      }}
      console.error(error);
    }}
  </script>
</body>
</html>
"""
    (out_dir / "index.html").write_text(html, encoding="utf-8")


def write_tarball(out_dir: Path, tarball_path: Path) -> None:
    tarball_path.parent.mkdir(parents=True, exist_ok=True)
    with tarfile.open(tarball_path, "w:gz", format=tarfile.GNU_FORMAT) as tf:
        for item in sorted(out_dir.rglob("*")):
            rel = item.relative_to(out_dir)
            info = tf.gettarinfo(str(item), arcname=str(rel))
            info.uid = 0
            info.gid = 0
            info.uname = ""
            info.gname = ""
            info.mtime = 0
            if item.is_file():
                with item.open("rb") as fh:
                    tf.addfile(info, fh)
            elif item.is_dir():
                tf.addfile(info)
    print(f"Wrote tarball {tarball_path} ({tarball_path.stat().st_size} B)")


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--out", type=Path, required=True, help="Output directory for web bundle")
    parser.add_argument("--tarball", type=Path, help="Optional .tar.gz archive path")
    parser.add_argument("--dev", action="store_true", help="Build fast debug profile without wasm-opt")
    args = parser.parse_args()

    expected_wb = read_wasm_bindgen_version()
    wb_bin = shutil.which("wasm-bindgen")
    if not wb_bin:
        raise RuntimeError(f"wasm-bindgen not found on PATH (need version {expected_wb})")
    wb_out = subprocess.check_output([wb_bin, "--version"], text=True).strip()
    if wb_out != f"wasm-bindgen {expected_wb}":
        raise RuntimeError(f"expected `wasm-bindgen {expected_wb}`, found `{wb_out}`")

    env = os.environ.copy()
    cargo_args = [
        "cargo",
        "build",
        "--locked",
        "--target",
        "wasm32-unknown-unknown",
        "--bin",
        "rune-heroui-gallery",
    ]
    if args.dev:
        profile = "debug"
    else:
        profile = "wasm-release"
        cargo_args.extend(["--profile", profile])

    subprocess.run(cargo_args, cwd=ROOT, env=env, check=True)
    raw_wasm = cargo_target_directory() / "wasm32-unknown-unknown" / profile / "rune-heroui-gallery.wasm"
    if not raw_wasm.is_file():
        raise RuntimeError(f"expected wasm artifact missing: {raw_wasm}")

    out_dir = args.out.resolve()
    if out_dir.exists():
        shutil.rmtree(out_dir)
    out_dir.mkdir(parents=True, exist_ok=True)

    wb_cmd = [
        wb_bin,
        "--target",
        "web",
        "--no-typescript",
        "--out-dir",
        str(out_dir),
        "--out-name",
        "app",
    ]
    if not args.dev:
        wb_cmd.append("--remove-name-section")
    wb_cmd.append(str(raw_wasm))
    subprocess.run(wb_cmd, cwd=ROOT, check=True)

    app_wasm = out_dir / "app_bg.wasm"
    app_js = out_dir / "app.js"
    if not args.dev:
        optimize_wasm(app_wasm)

    ok, err = validate_wasm(app_wasm)
    if not ok:
        raise RuntimeError(f"emitted wasm failed V8 WebAssembly.Module validation: {err}")

    fonts_dir = find_inter_faces_dir()
    if fonts_dir is None:
        raise RuntimeError("could not locate Rune Inter web fonts in cargo metadata")
    for face in INTER_FACES:
        shutil.copy2(fonts_dir / face, out_dir / face)

    js_sha = sha256_hex(app_js)
    wasm_sha = sha256_hex(app_wasm)
    wasm_bytes = app_wasm.stat().st_size
    wasm_gz_bytes = len(gzip.compress(app_wasm.read_bytes(), compresslevel=9))

    write_index_html(out_dir, js_sha[:16], wasm_sha[:16])

    files = sorted(str(p.relative_to(out_dir)) for p in out_dir.rglob("*") if p.is_file())
    manifest = {
        "version": read_package_version(),
        "commit": git_commit_sha(),
        "js": "app.js",
        "wasm": "app_bg.wasm",
        "jsSha256": js_sha,
        "wasmSha256": wasm_sha,
        "wasmBytes": wasm_bytes,
        "wasmGzipBytes": wasm_gz_bytes,
        "files": files,
    }
    (out_dir / "manifest.json").write_text(json.dumps(manifest, indent=2) + "\n", encoding="utf-8")

    print(
        f"Built web gallery v{manifest['version']}: app_bg.wasm={wasm_bytes} B "
        f"(gzip {wasm_gz_bytes} B), files={len(files)}"
    )
    if args.tarball:
        write_tarball(out_dir, args.tarball.resolve())
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
