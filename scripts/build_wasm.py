#!/usr/bin/env python3
"""Build the RuneHeroUI Gallery for wasm32-unknown-unknown (browser WebGPU + CPU fallback)."""

from __future__ import annotations

import argparse
import gzip
import hashlib
import json
import os
from pathlib import Path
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


def validate_wasm(wasm_path: Path) -> tuple[bool, str]:
    node = shutil.which("node")
    if node is None:
        return (True, "node not on PATH")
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
    return (proc.returncode == 0, (proc.stderr or proc.stdout).strip())


def optimize_wasm(wasm_path: Path) -> None:
    wasm_opt = shutil.which("wasm-opt")
    if not wasm_opt:
        print("note: wasm-opt not found on PATH; skipping -Oz pass", file=sys.stderr)
        return
    raw_bytes = wasm_path.read_bytes()
    raw_gz = len(gzip.compress(raw_bytes, compresslevel=9))
    with tempfile.NamedTemporaryFile(suffix=".wasm", delete=False) as tmp:
        tmp_path = Path(tmp.name)
    try:
        proc = subprocess.run(
            [wasm_opt, "-Oz", *WASM_OPT_FEATURES, str(wasm_path), "-o", str(tmp_path)],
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
  <style>
    html, body {{
      margin: 0;
      width: 100%;
      height: 100%;
      overflow: hidden;
      background: #070709;
      color: #eaf0fb;
      overscroll-behavior: none;
      touch-action: pinch-zoom;
      font: 13px/1.4 ui-monospace, SFMono-Regular, Menlo, monospace;
    }}
    #status {{
      position: fixed;
      inset: 0;
      display: grid;
      place-items: center;
      background: #070709;
      color: #9ba6be;
      z-index: 10;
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
      if (el) el.textContent = String(error);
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
        profile = "release"
        cargo_args.append("--release")
        env.setdefault("CARGO_PROFILE_RELEASE_OPT_LEVEL", "z")
        env.setdefault("CARGO_PROFILE_RELEASE_LTO", "fat")
        env.setdefault("CARGO_PROFILE_RELEASE_CODEGEN_UNITS", "1")
        env.setdefault("CARGO_PROFILE_RELEASE_PANIC", "abort")

    subprocess.run(cargo_args, cwd=ROOT, env=env, check=True)
    raw_wasm = ROOT / "target" / "wasm32-unknown-unknown" / profile / "rune-heroui-gallery.wasm"
    if not raw_wasm.is_file():
        raise RuntimeError(f"expected wasm artifact missing: {raw_wasm}")

    out_dir = args.out.resolve()
    if out_dir.exists():
        shutil.rmtree(out_dir)
    out_dir.mkdir(parents=True, exist_ok=True)

    wb_cmd = [wb_bin, "--target", "web", "--out-dir", str(out_dir), "--out-name", "app"]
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
