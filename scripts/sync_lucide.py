#!/usr/bin/env python3
"""Generate `src/theme/icons.rs` from Lucide SVG assets.

Reads flat `lucide-static` SVGs, propagates inherited presentation attributes
(`fill`, `stroke`, `stroke-width`, `stroke-linecap`, `stroke-linejoin`, etc.)
from each outer `<svg>` onto every inner shape element without overriding any
shape's explicit attributes, strips XML comments and the outer `<svg>` wrapper,
and emits deterministic Rust definitions for `rune::Icon`, `IconName`, and
`kit_glyphs() -> rune_kit_core::Glyphs`.
"""

from __future__ import annotations

import argparse
import math
import re
import sys
import xml.etree.ElementTree as ET
from dataclasses import dataclass
from pathlib import Path
from xml.sax.saxutils import quoteattr

REPO_ROOT = Path(__file__).resolve().parent.parent
DEFAULT_LUCIDE_DIR = (
    REPO_ROOT.parent / "HeroGPUI" / "crates" / "herogpui-components" / "assets" / "lucide"
)
DEFAULT_OUT = REPO_ROOT / "src" / "theme" / "icons.rs"

LICENSE_VERSION_RE = re.compile(r"@license\s+lucide-static\s+v([^\s]+)")
IDENT_CONST_RE = re.compile(r"^[A-Z][A-Z0-9_]*$")
IDENT_VARIANT_RE = re.compile(r"^[A-Z][A-Za-z0-9]*$")

SHAPE_TAGS = frozenset(
    {"path", "circle", "rect", "line", "polyline", "polygon", "ellipse"}
)

PRESENTATION_ATTRS = frozenset(
    {
        "fill",
        "stroke",
        "stroke-width",
        "stroke-linecap",
        "stroke-linejoin",
        "stroke-miterlimit",
        "stroke-dasharray",
        "stroke-dashoffset",
        "fill-rule",
        "fill-opacity",
        "stroke-opacity",
        "opacity",
    }
)

# Maps every `rune_kit_core::Glyphs` field to (lucide_kebab_name, rationale).
KIT_GLYPH_MAP: tuple[tuple[str, str, str], ...] = (
    ("check", "check", "Lucide `check`"),
    ("check_small", "check", "Lucide `check`"),
    ("chevron_down", "chevron-down", "Lucide `chevron-down`"),
    ("chevron_up", "chevron-up", "Lucide `chevron-up`"),
    (
        "caret_right",
        "chevron-right",
        "Lucide `chevron-right` (submenu chevron in `rune-kit-core`)",
    ),
    (
        "triangle_down",
        "chevron-down",
        "Lucide `chevron-down` (expanded disclosure; no filled triangle in subset)",
    ),
    (
        "triangle_right",
        "chevron-right",
        "Lucide `chevron-right` (collapsed disclosure; 90 deg rotation matches `chevron-down`)",
    ),
    ("close", "x", "Lucide `x`"),
    ("clear", "x", "Lucide `x`"),
    ("copy", "copy", "Lucide `copy`"),
    ("search", "search", "Lucide `search`"),
    ("lock", "lock", "Lucide `lock`"),
    ("eye", "eye", "Lucide `eye`"),
    ("eye_off", "eye-off", "Lucide `eye-off`"),
    ("circle_x", "circle-x", "Lucide `circle-x`"),
    ("dash", "minus", "Lucide `minus` (indeterminate mark & card title placeholder)"),
)


@dataclass(frozen=True)
class ParsedIcon:
    stem: str
    const_name: str
    variant_name: str
    view: float
    body: str


def local_tag(tag: str) -> str:
    if "}" in tag:
        return tag.rsplit("}", 1)[1]
    return tag


def stem_to_const(stem: str) -> str:
    name = stem.replace("-", "_").upper()
    if not IDENT_CONST_RE.match(name):
        raise ValueError(f"SVG stem {stem!r} produces invalid Rust const name {name!r}")
    return name


def stem_to_variant(stem: str) -> str:
    parts = stem.split("-")
    if any(not p for p in parts):
        raise ValueError(f"SVG stem {stem!r} contains an empty segment")
    name = "".join(p[0].upper() + p[1:] for p in parts)
    if not IDENT_VARIANT_RE.match(name):
        raise ValueError(
            f"SVG stem {stem!r} produces invalid Rust enum variant {name!r}"
        )
    return name


def parse_square_view_box(root: ET.Element, svg_path: Path) -> float:
    raw = root.attrib.get("viewBox")
    if not raw:
        raise ValueError(f"{svg_path}: missing viewBox attribute")
    parts = re.split(r"[\s,]+", raw.strip())
    if len(parts) != 4:
        raise ValueError(f"{svg_path}: expected 4 numbers in viewBox, got {raw!r}")
    values = [float(p) for p in parts]
    if not all(math.isfinite(v) for v in values):
        raise ValueError(f"{svg_path}: non-finite viewBox {raw!r}")
    min_x, min_y, width, height = values
    if min_x != 0.0 or min_y != 0.0 or width != height or width <= 0.0:
        raise ValueError(
            f"{svg_path}: expected square zero-origin viewBox, got {raw!r}"
        )
    return width


def format_f32(value: float) -> str:
    if value.is_integer():
        return f"{int(value)}.0"
    return f"{value:g}"


def rust_raw_string(value: str) -> str:
    hashes = 1
    while ('"' + "#" * hashes) in value:
        hashes += 1
    fence = "#" * hashes
    return f'r{fence}"{value}"{fence}'


def parse_svg(svg_path: Path) -> tuple[ParsedIcon, str | None]:
    raw = svg_path.read_text(encoding="utf-8")
    version_match = LICENSE_VERSION_RE.search(raw)
    version = version_match.group(1) if version_match else None

    root = ET.fromstring(raw)
    if local_tag(root.tag) != "svg":
        raise ValueError(f"{svg_path}: root element is <{local_tag(root.tag)}>, expected <svg>")

    view = parse_square_view_box(root, svg_path)

    inherited: list[tuple[str, str]] = [
        (k, v) for k, v in root.attrib.items() if local_tag(k) in PRESENTATION_ATTRS
    ]

    shapes: list[str] = []
    for child in root:
        tag = local_tag(child.tag)
        if tag in {"g", "svg"}:
            raise ValueError(f"{svg_path}: disallowed nested <{tag}> element")
        if tag not in SHAPE_TAGS:
            raise ValueError(f"{svg_path}: unsupported SVG child element <{tag}>")
        if len(child) > 0:
            raise ValueError(f"{svg_path}: nested children inside <{tag}> are not supported")
        if child.text and child.text.strip():
            raise ValueError(f"{svg_path}: unexpected text inside <{tag}>")

        attrs: list[tuple[str, str]] = []
        seen_keys: set[str] = set()
        for k, v in child.attrib.items():
            lk = local_tag(k)
            attrs.append((lk, v))
            seen_keys.add(lk)

        # Propagate outer `<svg>` presentation attributes without clobbering explicit ones.
        for k, v in inherited:
            lk = local_tag(k)
            if lk not in seen_keys:
                attrs.append((lk, v))
                seen_keys.add(lk)

        if "stroke" not in seen_keys and "fill" not in seen_keys:
            raise ValueError(
                f"{svg_path}: <{tag}> has neither stroke= nor fill= after attribute propagation"
            )

        rendered_attrs = " ".join(f"{k}={quoteattr(v)}" for k, v in attrs)
        shapes.append(f"<{tag} {rendered_attrs}/>")

    if not shapes:
        raise ValueError(f"{svg_path}: SVG contains no shape elements")

    body = "".join(shapes)
    if "<svg" in body or "<g" in body or "<!--" in body:
        raise ValueError(f"{svg_path}: sanitized body contains forbidden markup")

    stem = svg_path.stem
    return (
        ParsedIcon(
            stem=stem,
            const_name=stem_to_const(stem),
            variant_name=stem_to_variant(stem),
            view=view,
            body=body,
        ),
        version,
    )


def format_static(icon: ParsedIcon) -> str:
    view_lit = format_f32(icon.view)
    body_lit = rust_raw_string(icon.body)
    single = (
        f'pub static {icon.const_name}: Icon = Icon '
        f'{{ name: "{icon.stem}", view: {view_lit}, body: {body_lit} }};'
    )
    if len(single) <= 100:
        return single
    return "\n".join(
        [
            f"pub static {icon.const_name}: Icon = Icon {{",
            f'    name: "{icon.stem}",',
            f"    view: {view_lit},",
            f"    body: {body_lit},",
            "};",
        ]
    )


def render_rust(icons: list[ParsedIcon], version: str) -> str:
    by_stem = {icon.stem: icon for icon in icons}
    for field, stem, _ in KIT_GLYPH_MAP:
        if stem not in by_stem:
            raise ValueError(
                f"kit_glyphs field {field!r} references missing Lucide icon {stem!r}"
            )

    lines: list[str] = [
        "// @generated by `scripts/sync_lucide.py` — do not edit by hand.",
        "//",
        f"// Source: `lucide-static` v{version} (ISC License; Feather-derived icons MIT License).",
        "// See repository `NOTICE` for full attribution.",
        "",
        "//! Embedded Lucide icon catalog and `rune-kit-core` glyph adapter.",
        "//!",
        f"//! Contains {len(icons)} flat [`rune::Icon`] definitions generated deterministically from",
        f"//! `lucide-static` v{version} with presentation attributes propagated onto every shape",
        "//! element so `rune-svg` compiles them identically to the original `<svg>` documents.",
        "//!",
        "//! [`kit_glyphs`] maps every field of [`rune_kit_core::Glyphs`] onto Lucide icons.",
        "//! Because this curated subset contains no filled disclosure triangles, `caret_right`",
        "//! and `triangle_right` map to [`CHEVRON_RIGHT`] and `triangle_down` maps to",
        "//! [`CHEVRON_DOWN`] (matching HeroUI v3's chevron disclosure language; rotating",
        "//! `chevron-right` 90 degrees clockwise yields `chevron-down`). `dash` maps to [`MINUS`].",
        "//! Callers wanting solid filled triangles can override those fields from",
        "//! `rune_kit_core::glyphs`.",
        "",
        "use rune::Icon;",
        "use rune_kit_core::Glyphs;",
        "",
        f"/// The `lucide-static` version these icon definitions were generated from.",
        f'pub const LUCIDE_VERSION: &str = "{version}";',
        "",
    ]

    for icon in icons:
        lines.append(f"/// Lucide `{icon.stem}`.")
        lines.append(format_static(icon))

    lines.extend(
        [
            "",
            "/// Named handle for every embedded Lucide icon.",
            "#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]",
            "pub enum IconName {",
        ]
    )
    for icon in icons:
        lines.append(f"    /// Lucide `{icon.stem}`.")
        lines.append(f"    {icon.variant_name},")
    lines.extend(
        [
            "}",
            "",
            "impl IconName {",
            "    /// Every embedded icon, sorted lexicographically by [`Self::name`].",
            "    pub const ALL: &'static [IconName] = &[",
        ]
    )
    for icon in icons:
        lines.append(f"        IconName::{icon.variant_name},")
    lines.extend(
        [
            "    ];",
            "",
            "    /// Lucide's kebab-case icon name (for example `\"circle-check\"`).",
            "    pub const fn name(self) -> &'static str {",
            "        match self {",
        ]
    )
    for icon in icons:
        lines.append(f'            IconName::{icon.variant_name} => "{icon.stem}",')
    lines.extend(
        [
            "        }",
            "    }",
            "",
            "    /// Looks up an [`IconName`] by its kebab-case Lucide name.",
            "    pub fn from_name(name: &str) -> Option<IconName> {",
            "        Self::ALL",
            "            .binary_search_by(|icon| icon.name().cmp(name))",
            "            .ok()",
            "            .map(|index| Self::ALL[index])",
            "    }",
            "",
            "    /// Returns the static [`rune::Icon`] descriptor for this icon.",
            "    pub const fn to_rune_icon(self) -> &'static Icon {",
            "        match self {",
        ]
    )
    for icon in icons:
        lines.append(
            f"            IconName::{icon.variant_name} => &{icon.const_name},"
        )
    lines.extend(
        [
            "        }",
            "    }",
            "}",
            "",
            "/// Returns a [`rune_kit_core::Glyphs`] table populated with Lucide icons.",
            "///",
            "/// Every slot is backed by a Lucide icon from this module:",
        ]
    )
    for field, stem, note in KIT_GLYPH_MAP:
        lines.append(f"/// - `{field}` -> [`{by_stem[stem].const_name}`] ({note})")
    lines.extend(
        [
            "pub const fn kit_glyphs() -> Glyphs {",
            "    Glyphs {",
        ]
    )
    for field, stem, _ in KIT_GLYPH_MAP:
        lines.append(f"        {field}: &{by_stem[stem].const_name},")
    lines.extend(
        [
            "    }",
            "}",
            "",
            "#[cfg(test)]",
            "mod tests {",
            "    use super::*;",
            "",
            "    #[test]",
            "    fn catalog_invariants_hold() {",
            f"        assert_eq!(IconName::ALL.len(), {len(icons)});",
            "        for pair in IconName::ALL.windows(2) {",
            "            assert!(",
            "                pair[0].name() < pair[1].name(),",
            '                "IconName::ALL must stay sorted: {} >= {}",',
            "                pair[0].name(),",
            "                pair[1].name()",
            "            );",
            "        }",
            "        for &variant in IconName::ALL {",
            "            let name = variant.name();",
            "            assert_eq!(IconName::from_name(name), Some(variant));",
            "            let icon = variant.to_rune_icon();",
            "            assert_eq!(icon.name, name);",
            "            assert!(icon.view > 0.0 && icon.view.is_finite());",
            '            assert!(!icon.body.contains("<svg"), "{name} contains <svg");',
            '            assert!(!icon.body.contains("<g"), "{name} contains <g");',
            '            assert!(!icon.body.contains("<!--"), "{name} contains comment");',
            "            assert!(",
            '                icon.body.contains("stroke=") || icon.body.contains("fill="),',
            '                "{name} is missing propagated paint attributes"',
            "            );",
            "        }",
            "        assert_eq!(IconName::from_name(\"nonexistent-lucide-icon\"), None);",
            "    }",
            "",
            "    #[test]",
            "    fn kit_glyphs_reference_catalog_icons() {",
            "        let g = kit_glyphs();",
            "        let slots = [",
        ]
    )
    for field, _, _ in KIT_GLYPH_MAP:
        lines.append(f"            g.{field},")
    lines.extend(
        [
            "        ];",
            "        for slot in slots {",
            "            assert!(",
            "                IconName::from_name(slot.name).is_some(),",
            '                "glyph {} missing from IconName catalog",',
            "                slot.name",
            "            );",
            "        }",
            "    }",
            "}",
            "",
        ]
    )
    return "\n".join(lines)


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "--lucide-dir",
        type=Path,
        default=DEFAULT_LUCIDE_DIR,
        help=f"Directory containing Lucide .svg files (default: {DEFAULT_LUCIDE_DIR})",
    )
    parser.add_argument(
        "--out",
        type=Path,
        default=DEFAULT_OUT,
        help=f"Output Rust file path (default: {DEFAULT_OUT})",
    )
    parser.add_argument(
        "--version",
        default=None,
        help="Override LUCIDE_VERSION instead of reading it from SVG license headers",
    )
    parser.add_argument(
        "--check",
        action="store_true",
        help="Fail without writing if --out is missing or differs from generated output",
    )
    args = parser.parse_args()

    lucide_dir: Path = args.lucide_dir
    if not lucide_dir.is_dir():
        print(f"error: lucide directory does not exist: {lucide_dir}", file=sys.stderr)
        return 1

    # Sort by stem (not full filename) so `-` (45) < `.` (46) never breaks Rust `str::cmp` order.
    svg_paths = sorted(lucide_dir.glob("*.svg"), key=lambda p: p.stem)
    if not svg_paths:
        print(f"error: no .svg files found in {lucide_dir}", file=sys.stderr)
        return 1

    icons: list[ParsedIcon] = []
    versions: set[str] = set()
    seen_consts: set[str] = set()
    seen_variants: set[str] = set()

    for path in svg_paths:
        icon, version = parse_svg(path)
        if version is not None:
            versions.add(version)
        if icon.const_name in seen_consts:
            raise ValueError(f"duplicate const name {icon.const_name} for {path}")
        if icon.variant_name in seen_variants:
            raise ValueError(f"duplicate variant name {icon.variant_name} for {path}")
        seen_consts.add(icon.const_name)
        seen_variants.add(icon.variant_name)
        icons.append(icon)

    if args.version is not None:
        lucide_version = args.version
    elif len(versions) == 1:
        lucide_version = next(iter(versions))
    elif not versions:
        raise ValueError(
            f"no @license lucide-static version header found in {lucide_dir}; pass --version"
        )
    else:
        raise ValueError(f"conflicting lucide-static versions found: {sorted(versions)}")

    rendered = render_rust(icons, lucide_version)

    out_path: Path = args.out
    if args.check:
        if not out_path.exists():
            print(f"error: {out_path} does not exist", file=sys.stderr)
            return 1
        existing = out_path.read_text(encoding="utf-8")
        if existing != rendered:
            print(
                f"error: {out_path} is out of date; run scripts/sync_lucide.py",
                file=sys.stderr,
            )
            return 1
        print(f"ok: {out_path} matches {len(icons)} Lucide v{lucide_version} icons")
        return 0

    out_path.parent.mkdir(parents=True, exist_ok=True)
    out_path.write_text(rendered, encoding="utf-8")
    print(f"wrote {len(icons)} Lucide v{lucide_version} icons to {out_path}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
