//! Sparse theme documents, applied through [`ThemeBuilder`].
//!
//! A document records only the tokens a caller overrode, the same way HeroUI v3
//! authors a `[data-theme]` block: everything else derives from the named
//! `base` (`"light"` or `"dark"`). Serializing a complete [`Theme`] would
//! freeze every derived hover / soft mix; going through the builder keeps those
//! mixes live.

use std::fmt;

use crate::core::{Color as ColorRole, oklcha};
use rune::{Color, Cursor};
use serde::{Deserialize, Serialize};

use crate::theme::{Appearance, RoleColor, SurfaceColor, Theme, ThemeBuilder};

/// A sparse override document for a [`Theme`].
///
/// `id` and `base` are required. Every other field is optional and maps onto
/// one [`ThemeBuilder`] method of the same name (`role` is the map `roles`).
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ThemeDocument {
    /// The theme id, as passed to [`Theme::builder`].
    pub id: String,
    /// Which built-in theme the overrides extend: `"light"` or `"dark"`.
    pub base: Appearance,
    /// Overrides [`ThemeBuilder::appearance`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub appearance: Option<Appearance>,
    /// Overrides [`ThemeBuilder::radius`], in logical points.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub radius: Option<f32>,
    /// Overrides [`ThemeBuilder::field_radius`], in logical points.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub field_radius: Option<f32>,
    /// Overrides [`ThemeBuilder::border_width`], in logical points.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub border_width: Option<f32>,
    /// Overrides [`ThemeBuilder::disabled_opacity`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub disabled_opacity: Option<f32>,
    /// Overrides [`ThemeBuilder::cursor_interactive`] using [`rune::Cursor`]
    /// variant names (e.g. `"Pointer"`, `"Default"`, `"Text"`).
    #[serde(
        default,
        with = "serde_cursor",
        skip_serializing_if = "Option::is_none"
    )]
    pub cursor_interactive: Option<Cursor>,
    /// Overrides [`ThemeBuilder::tabs_hover_opacity`]; clamped to `0.0..=1.0`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tabs_hover_opacity: Option<f32>,
    /// Overrides [`ThemeBuilder::tooltip_cooldown_ms`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tooltip_cooldown_ms: Option<u64>,
    /// Overrides [`ThemeBuilder::long_press_ms`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub long_press_ms: Option<u64>,
    /// Overrides [`ThemeBuilder::hover_fade_ms`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hover_fade_ms: Option<u64>,
    /// Overrides [`ThemeBuilder::tooltip_delay_ms`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tooltip_delay_ms: Option<u64>,
    /// Overrides [`ThemeBuilder::tooltip_close_delay_ms`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tooltip_close_delay_ms: Option<u64>,
    /// Overrides [`ThemeBuilder::background`]; `oklch()`, `oklcha()`, or `#hex`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub background: Option<String>,
    /// Overrides [`ThemeBuilder::foreground`]; `oklch()`, `oklcha()`, or `#hex`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub foreground: Option<String>,
    /// Overrides [`ThemeBuilder::muted`]; `oklch()`, `oklcha()`, or `#hex`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub muted: Option<String>,
    /// Overrides [`ThemeBuilder::border`]; `oklch()`, `oklcha()`, or `#hex`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub border: Option<String>,
    /// Overrides [`ThemeBuilder::separator`]; `oklch()`, `oklcha()`, or `#hex`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub separator: Option<String>,
    /// Overrides [`ThemeBuilder::focus`]; `oklch()`, `oklcha()`, or `#hex`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub focus: Option<String>,
    /// Overrides [`ThemeBuilder::link`]; `oklch()`, `oklcha()`, or `#hex`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub link: Option<String>,
    /// Overrides [`ThemeBuilder::backdrop`]; `oklch()`, `oklcha()`, or `#hex`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub backdrop: Option<String>,
    /// Overrides [`ThemeBuilder::surface`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub surface: Option<ColorPair>,
    /// Overrides [`ThemeBuilder::surface_levels`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub surface_levels: Option<SurfaceLevels>,
    /// Overrides [`ThemeBuilder::overlay`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub overlay: Option<ColorPair>,
    /// Overrides [`ThemeBuilder::segment`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub segment: Option<ColorPair>,
    /// Shorthand for [`ThemeBuilder::accent`]: sets `--accent` and derives
    /// the foreground. Conflicts with `roles.accent`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub accent: Option<String>,
    /// Per-role overrides, applied through [`ThemeBuilder::role`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub roles: Option<Roles>,
    /// Overrides [`ThemeBuilder::field`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub field: Option<ColorPair>,
    /// Overrides [`ThemeBuilder::field_placeholder`]; color string.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub field_placeholder: Option<String>,
    /// Overrides [`ThemeBuilder::field_border`]; color string.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub field_border: Option<String>,
    /// HeroUI's `[data-vibrant-palette="true"]`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub vibrant_palette: Option<bool>,
}

/// A background / foreground pair, matching the two-argument builder methods.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ColorPair {
    /// Background color string.
    pub background: String,
    /// Foreground color string.
    pub foreground: String,
}

/// `--surface-secondary` and `--surface-tertiary`.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct SurfaceLevels {
    /// Color string for `--surface-secondary`.
    pub secondary: String,
    /// Color string for `--surface-tertiary`.
    pub tertiary: String,
}

/// The five role slots [`ThemeBuilder::role`] accepts.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Roles {
    /// Override for the `default` role.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub default: Option<RoleOverride>,
    /// Override for the `accent` role.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub accent: Option<RoleOverride>,
    /// Override for the `success` role.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub success: Option<RoleOverride>,
    /// Override for the `warning` role.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub warning: Option<RoleOverride>,
    /// Override for the `danger` role.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub danger: Option<RoleOverride>,
}

/// One role's base color, on-color foreground, and optional explicit hover.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct RoleOverride {
    /// The role's base color string.
    pub color: String,
    /// The on-color foreground string.
    pub foreground: String,
    /// An explicit `*-hover` override (the JSON spelling of
    /// [`ThemeBuilder::role_hover`]). Unset keeps the derived shade.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hover: Option<String>,
}

/// Why a document could not become a [`Theme`].
#[derive(Debug)]
pub enum ThemeDocumentError {
    /// The input was not valid JSON for a [`ThemeDocument`].
    Json(serde_json::Error),
    /// A color string could not be parsed.
    Color {
        /// The document field the value came from.
        field: String,
        /// The rejected color string.
        value: String,
        /// Why the color string was rejected.
        detail: String,
    },
    /// Both `accent` and `roles.accent` were set.
    AccentConflict,
}

impl fmt::Display for ThemeDocumentError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Json(err) => write!(f, "theme document: {err}"),
            Self::Color {
                field,
                value,
                detail,
            } => write!(
                f,
                "theme document: {field} value {value:?} is not a color ({detail})"
            ),
            Self::AccentConflict => write!(
                f,
                "theme document: `accent` and `roles.accent` cannot both be set"
            ),
        }
    }
}

impl std::error::Error for ThemeDocumentError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Json(err) => Some(err),
            Self::Color { .. } | Self::AccentConflict => None,
        }
    }
}

impl From<serde_json::Error> for ThemeDocumentError {
    fn from(err: serde_json::Error) -> Self {
        Self::Json(err)
    }
}

mod serde_cursor {
    use rune::Cursor;
    use serde::{Deserialize, Deserializer, Serializer, de::Error as _};

    fn to_name(cursor: Cursor) -> Option<&'static str> {
        Some(match cursor {
            Cursor::Default => "Default",
            Cursor::Pointer => "Pointer",
            Cursor::Text => "Text",
            Cursor::Grab => "Grab",
            Cursor::Grabbing => "Grabbing",
            Cursor::NotAllowed => "NotAllowed",
            Cursor::Move => "Move",
            Cursor::AllScroll => "AllScroll",
            Cursor::Crosshair => "Crosshair",
            Cursor::Cell => "Cell",
            _ => return None,
        })
    }

    fn from_name(name: &str) -> Option<Cursor> {
        Some(match name {
            "Default" => Cursor::Default,
            "Pointer" => Cursor::Pointer,
            "Text" => Cursor::Text,
            "Grab" => Cursor::Grab,
            "Grabbing" => Cursor::Grabbing,
            "NotAllowed" => Cursor::NotAllowed,
            "Move" => Cursor::Move,
            "AllScroll" => Cursor::AllScroll,
            "Crosshair" => Cursor::Crosshair,
            "Cell" => Cursor::Cell,
            _ => return None,
        })
    }

    pub fn serialize<S: Serializer>(val: &Option<Cursor>, s: S) -> Result<S::Ok, S::Error> {
        match val {
            Some(cursor) => {
                let name = to_name(*cursor).ok_or_else(|| {
                    serde::ser::Error::custom(format!("unsupported cursor {cursor:?}"))
                })?;
                s.serialize_str(name)
            }
            None => s.serialize_none(),
        }
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<Option<Cursor>, D::Error> {
        let opt = Option::<String>::deserialize(d)?;
        match opt {
            Some(name) => from_name(&name)
                .map(Some)
                .ok_or_else(|| D::Error::custom(format!("unknown cursor {name:?}"))),
            None => Ok(None),
        }
    }
}

impl ThemeDocument {
    /// Parse a JSON document.
    pub fn from_json(json: &str) -> Result<Self, ThemeDocumentError> {
        Ok(serde_json::from_str(json)?)
    }

    /// Parse a JSON document and apply it through [`ThemeBuilder`].
    pub fn theme_from_json(json: &str) -> Result<Theme, ThemeDocumentError> {
        Self::from_json(json)?.to_theme()
    }

    /// Serialize this sparse document. Derived tokens are not written.
    pub fn to_json(&self) -> Result<String, ThemeDocumentError> {
        Ok(serde_json::to_string_pretty(self)?)
    }

    /// Exports `theme` as a sparse [`ThemeDocument`] relative to `base`.
    pub fn from_theme(id: impl Into<String>, base: Appearance, theme: &Theme) -> Self {
        let base_theme = match base {
            Appearance::Light => Theme::light(),
            Appearance::Dark => Theme::dark(),
        };
        let opt_f32 =
            |actual: f32, default: f32| (actual.to_bits() != default.to_bits()).then_some(actual);
        let opt_u64 = |actual: u64, default: u64| (actual != default).then_some(actual);
        let opt_color =
            |actual: Color, default: Color| (actual != default).then(|| format_color(actual));
        let opt_pair = |actual: SurfaceColor, default: SurfaceColor| {
            (actual.background != default.background || actual.foreground != default.foreground)
                .then(|| ColorPair {
                    background: format_color(actual.background),
                    foreground: format_color(actual.foreground),
                })
        };
        let opt_role = |actual: RoleColor, default: RoleColor| {
            (actual.color != default.color
                || actual.foreground != default.foreground
                || actual.hover_override() != default.hover_override())
            .then(|| RoleOverride {
                color: format_color(actual.color),
                foreground: format_color(actual.foreground),
                hover: actual.hover_override().map(format_color),
            })
        };

        let roles_doc = Roles {
            default: opt_role(theme.colors.default, base_theme.colors.default),
            accent: opt_role(theme.colors.accent, base_theme.colors.accent),
            success: opt_role(theme.colors.success, base_theme.colors.success),
            warning: opt_role(theme.colors.warning, base_theme.colors.warning),
            danger: opt_role(theme.colors.danger, base_theme.colors.danger),
        };
        let has_roles = roles_doc.default.is_some()
            || roles_doc.accent.is_some()
            || roles_doc.success.is_some()
            || roles_doc.warning.is_some()
            || roles_doc.danger.is_some();
        let emit_focus = theme.colors.focus != base_theme.colors.focus
            || (roles_doc.accent.is_some() && theme.colors.focus != theme.colors.accent.color);
        let emit_field = theme.colors.field.background != base_theme.colors.field.background
            || theme.colors.field.foreground != base_theme.colors.field.foreground
            || (roles_doc.default.is_some()
                && theme.colors.field.background != theme.colors.default.color);

        Self {
            id: id.into(),
            base,
            appearance: (theme.appearance != base).then_some(theme.appearance),
            radius: opt_f32(theme.layout.radius, base_theme.layout.radius),
            field_radius: opt_f32(theme.layout.field_radius, base_theme.layout.field_radius),
            border_width: opt_f32(theme.layout.border_width, base_theme.layout.border_width),
            disabled_opacity: opt_f32(
                theme.layout.disabled_opacity,
                base_theme.layout.disabled_opacity,
            ),
            cursor_interactive: (theme.layout.cursor_interactive
                != base_theme.layout.cursor_interactive)
                .then_some(theme.layout.cursor_interactive),
            tabs_hover_opacity: opt_f32(
                theme.layout.tabs_hover_opacity,
                base_theme.layout.tabs_hover_opacity,
            ),
            tooltip_cooldown_ms: opt_u64(
                theme.layout.tooltip_cooldown_ms,
                base_theme.layout.tooltip_cooldown_ms,
            ),
            long_press_ms: opt_u64(theme.layout.long_press_ms, base_theme.layout.long_press_ms),
            hover_fade_ms: opt_u64(theme.layout.hover_fade_ms, base_theme.layout.hover_fade_ms),
            tooltip_delay_ms: opt_u64(
                theme.layout.tooltip_delay_ms,
                base_theme.layout.tooltip_delay_ms,
            ),
            tooltip_close_delay_ms: opt_u64(
                theme.layout.tooltip_close_delay_ms,
                base_theme.layout.tooltip_close_delay_ms,
            ),
            background: opt_color(theme.colors.background, base_theme.colors.background),
            foreground: opt_color(theme.colors.foreground, base_theme.colors.foreground),
            muted: opt_color(theme.colors.muted, base_theme.colors.muted),
            border: opt_color(theme.colors.border, base_theme.colors.border),
            separator: opt_color(theme.colors.separator, base_theme.colors.separator),
            focus: emit_focus.then(|| format_color(theme.colors.focus)),
            link: opt_color(theme.colors.link, base_theme.colors.link),
            backdrop: opt_color(theme.colors.backdrop, base_theme.colors.backdrop),
            surface: opt_pair(theme.colors.surface, base_theme.colors.surface),
            surface_levels: (theme.colors.surface_secondary != base_theme.colors.surface_secondary
                || theme.colors.surface_tertiary != base_theme.colors.surface_tertiary)
                .then(|| SurfaceLevels {
                    secondary: format_color(theme.colors.surface_secondary),
                    tertiary: format_color(theme.colors.surface_tertiary),
                }),
            overlay: opt_pair(theme.colors.overlay, base_theme.colors.overlay),
            segment: opt_pair(theme.colors.segment, base_theme.colors.segment),
            accent: None,
            roles: has_roles.then_some(roles_doc),
            field: emit_field.then(|| ColorPair {
                background: format_color(theme.colors.field.background),
                foreground: format_color(theme.colors.field.foreground),
            }),
            field_placeholder: opt_color(
                theme.colors.field.placeholder,
                base_theme.colors.field.placeholder,
            ),
            field_border: opt_color(theme.colors.field.border, base_theme.colors.field.border),
            vibrant_palette: (theme.colors.vibrant_palette()
                != base_theme.colors.vibrant_palette())
            .then(|| theme.colors.vibrant_palette()),
        }
    }

    /// Apply the overrides through [`ThemeBuilder`].
    pub fn to_theme(&self) -> Result<Theme, ThemeDocumentError> {
        let base = match self.base {
            Appearance::Light => Theme::light(),
            Appearance::Dark => Theme::dark(),
        };
        let mut builder = Theme::builder(self.id.clone(), base);
        if let Some(appearance) = self.appearance {
            builder = builder.appearance(appearance);
        }
        if let Some(radius) = self.radius {
            builder = builder.radius(radius);
        }
        if let Some(radius) = self.field_radius {
            builder = builder.field_radius(radius);
        }
        if let Some(width) = self.border_width {
            builder = builder.border_width(width);
        }
        if let Some(opacity) = self.disabled_opacity {
            builder = builder.disabled_opacity(opacity);
        }
        if let Some(cursor) = self.cursor_interactive {
            builder = builder.cursor_interactive(cursor);
        }
        if let Some(opacity) = self.tabs_hover_opacity {
            builder = builder.tabs_hover_opacity(opacity);
        }
        if let Some(ms) = self.tooltip_cooldown_ms {
            builder = builder.tooltip_cooldown_ms(ms);
        }
        if let Some(ms) = self.long_press_ms {
            builder = builder.long_press_ms(ms);
        }
        if let Some(ms) = self.hover_fade_ms {
            builder = builder.hover_fade_ms(ms);
        }
        if let Some(ms) = self.tooltip_delay_ms {
            builder = builder.tooltip_delay_ms(ms);
        }
        if let Some(vibrant) = self.vibrant_palette {
            builder = builder.vibrant_palette(vibrant);
        }
        if let Some(ms) = self.tooltip_close_delay_ms {
            builder = builder.tooltip_close_delay_ms(ms);
        }
        builder = apply_color(
            builder,
            "background",
            self.background.as_deref(),
            ThemeBuilder::background,
        )?;
        builder = apply_color(
            builder,
            "foreground",
            self.foreground.as_deref(),
            ThemeBuilder::foreground,
        )?;
        builder = apply_color(builder, "muted", self.muted.as_deref(), ThemeBuilder::muted)?;
        builder = apply_color(
            builder,
            "border",
            self.border.as_deref(),
            ThemeBuilder::border,
        )?;
        builder = apply_color(
            builder,
            "separator",
            self.separator.as_deref(),
            ThemeBuilder::separator,
        )?;
        builder = apply_color(builder, "link", self.link.as_deref(), ThemeBuilder::link)?;
        builder = apply_color(
            builder,
            "backdrop",
            self.backdrop.as_deref(),
            ThemeBuilder::backdrop,
        )?;
        if let Some(pair) = &self.surface {
            builder = builder.surface(
                parse_color("surface.background", &pair.background)?,
                parse_color("surface.foreground", &pair.foreground)?,
            );
        }
        if let Some(levels) = &self.surface_levels {
            builder = builder.surface_levels(
                parse_color("surface_levels.secondary", &levels.secondary)?,
                parse_color("surface_levels.tertiary", &levels.tertiary)?,
            );
        }
        if let Some(pair) = &self.overlay {
            builder = builder.overlay(
                parse_color("overlay.background", &pair.background)?,
                parse_color("overlay.foreground", &pair.foreground)?,
            );
        }
        if let Some(pair) = &self.segment {
            builder = builder.segment(
                parse_color("segment.background", &pair.background)?,
                parse_color("segment.foreground", &pair.foreground)?,
            );
        }
        if self.accent.is_some() && self.roles.as_ref().is_some_and(|r| r.accent.is_some()) {
            return Err(ThemeDocumentError::AccentConflict);
        }
        if let Some(accent) = &self.accent {
            builder = builder.accent(parse_color("accent", accent)?);
        }
        if let Some(roles) = &self.roles {
            builder = apply_role(builder, ColorRole::Default, roles.default.as_ref())?;
            builder = apply_role(builder, ColorRole::Accent, roles.accent.as_ref())?;
            builder = apply_role(builder, ColorRole::Success, roles.success.as_ref())?;
            builder = apply_role(builder, ColorRole::Warning, roles.warning.as_ref())?;
            builder = apply_role(builder, ColorRole::Danger, roles.danger.as_ref())?;
        }
        // Apply focus and field after accent/roles because ThemeBuilder::role
        // links `--focus` to `--accent` and `--field-background` to `--default`.
        builder = apply_color(builder, "focus", self.focus.as_deref(), ThemeBuilder::focus)?;
        if let Some(pair) = &self.field {
            builder = builder.field(
                parse_color("field.background", &pair.background)?,
                parse_color("field.foreground", &pair.foreground)?,
            );
        }
        builder = apply_color(
            builder,
            "field_placeholder",
            self.field_placeholder.as_deref(),
            ThemeBuilder::field_placeholder,
        )?;
        builder = apply_color(
            builder,
            "field_border",
            self.field_border.as_deref(),
            ThemeBuilder::field_border,
        )?;
        Ok(builder.build())
    }
}

fn format_color(color: Color) -> String {
    let enc =
        |channel: f32| (rune::theme::srgb_encode(channel.clamp(0.0, 1.0)) * 255.0).round() as u8;
    let a = (color.a.clamp(0.0, 1.0) * 255.0).round() as u8;
    let (r, g, b) = (enc(color.r), enc(color.g), enc(color.b));
    if a == 255 {
        format!("#{r:02x}{g:02x}{b:02x}")
    } else {
        format!("#{r:02x}{g:02x}{b:02x}{a:02x}")
    }
}

fn apply_color(
    builder: ThemeBuilder,
    field: &str,
    raw: Option<&str>,
    apply: fn(ThemeBuilder, Color) -> ThemeBuilder,
) -> Result<ThemeBuilder, ThemeDocumentError> {
    match raw {
        Some(value) => Ok(apply(builder, parse_color(field, value)?)),
        None => Ok(builder),
    }
}

fn apply_role(
    builder: ThemeBuilder,
    slot: ColorRole,
    role: Option<&RoleOverride>,
) -> Result<ThemeBuilder, ThemeDocumentError> {
    let name = slot.token();
    let Some(role) = role else {
        return Ok(builder);
    };
    let builder = builder.role(
        slot,
        parse_color(&format!("roles.{name}.color"), &role.color)?,
        parse_color(&format!("roles.{name}.foreground"), &role.foreground)?,
    );
    match &role.hover {
        Some(hover) => {
            Ok(builder.role_hover(slot, parse_color(&format!("roles.{name}.hover"), hover)?))
        }
        None => Ok(builder),
    }
}

/// Parses CSS `oklch()` / `oklcha()` or `#RGB` / `#RGBA` / `#RRGGBB` / `#RRGGBBAA`
/// into a linear-sRGB [`Color`].
fn parse_color(field: &str, raw: &str) -> Result<Color, ThemeDocumentError> {
    let value = raw.trim();
    if let Some(hex) = value.strip_prefix('#') {
        return parse_hex(field, value, hex);
    }
    if let Some(inner) = value
        .strip_prefix("oklch(")
        .and_then(|rest| rest.strip_suffix(')'))
    {
        return parse_oklch(field, value, inner);
    }
    if let Some(inner) = value
        .strip_prefix("oklcha(")
        .and_then(|rest| rest.strip_suffix(')'))
    {
        return parse_oklch(field, value, inner);
    }
    Err(ThemeDocumentError::Color {
        field: field.to_owned(),
        value: value.to_owned(),
        detail: "expected oklch(...), oklcha(...) or #hex".into(),
    })
}

fn parse_oklch(field: &str, raw: &str, inner: &str) -> Result<Color, ThemeDocumentError> {
    let normalized = inner.replace('/', " ");
    let parts: Vec<&str> = normalized.split_whitespace().collect();
    if parts.len() < 3 || parts.len() > 4 {
        return Err(ThemeDocumentError::Color {
            field: field.to_owned(),
            value: raw.to_owned(),
            detail: "oklch takes L C H, optionally / alpha".into(),
        });
    }
    let l = parse_component(field, raw, parts[0], true)?;
    let c = parse_component(field, raw, parts[1], false)?;
    let h = parse_component(field, raw, parts[2], false)?;
    let a = match parts.get(3) {
        Some(part) => parse_component(field, raw, part, false)?,
        None => 1.0,
    };
    Ok(oklcha(l, c, h, a))
}

fn parse_component(
    field: &str,
    raw: &str,
    part: &str,
    lightness: bool,
) -> Result<f32, ThemeDocumentError> {
    let percent = part.ends_with('%');
    let number = part.trim_end_matches('%');
    let value: f32 = number
        .parse()
        .ok()
        .filter(|v: &f32| v.is_finite())
        .ok_or_else(|| ThemeDocumentError::Color {
            field: field.to_owned(),
            value: raw.to_owned(),
            detail: format!("cannot parse {part:?} as a finite number"),
        })?;
    if percent || (lightness && value > 1.0) {
        Ok(value / 100.0)
    } else {
        Ok(value)
    }
}

fn parse_hex(field: &str, raw: &str, hex: &str) -> Result<Color, ThemeDocumentError> {
    let hex = hex.trim();
    let fail = |detail: &str| ThemeDocumentError::Color {
        field: field.to_owned(),
        value: raw.to_owned(),
        detail: detail.into(),
    };
    let nibble = |ch: u8| match ch {
        b'0'..=b'9' => Ok(ch - b'0'),
        b'a'..=b'f' => Ok(ch - b'a' + 10),
        b'A'..=b'F' => Ok(ch - b'A' + 10),
        _ => Err(fail("hex digit is not 0-9A-F")),
    };
    let byte =
        |hi: u8, lo: u8| -> Result<u8, ThemeDocumentError> { Ok((nibble(hi)? << 4) | nibble(lo)?) };
    let (r, g, b, a) = match hex.as_bytes() {
        [r, g, b] => (nibble(*r)? * 17, nibble(*g)? * 17, nibble(*b)? * 17, 255),
        [r, g, b, a] => (
            nibble(*r)? * 17,
            nibble(*g)? * 17,
            nibble(*b)? * 17,
            nibble(*a)? * 17,
        ),
        [r1, r2, g1, g2, b1, b2] => (byte(*r1, *r2)?, byte(*g1, *g2)?, byte(*b1, *b2)?, 255),
        [r1, r2, g1, g2, b1, b2, a1, a2] => (
            byte(*r1, *r2)?,
            byte(*g1, *g2)?,
            byte(*b1, *b2)?,
            byte(*a1, *a2)?,
        ),
        _ => return Err(fail("hex is #RGB, #RGBA, #RRGGBB or #RRGGBBAA")),
    };
    Ok(Color::srgba_u8(r, g, b, a))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::{oklch, with_alpha};

    #[test]
    fn non_finite_color_components_are_rejected() {
        for raw in [
            "oklch(NaN 0.1 250)",
            "oklch(0.5 inf 250)",
            "oklch(0.5 0.1 -infinity)",
            "oklch(0.5 0.1 250 / nan)",
        ] {
            let json = format!(r#"{{ "id": "x", "base": "light", "accent": "{raw}" }}"#);
            let err = ThemeDocument::theme_from_json(&json).unwrap_err();
            assert!(
                matches!(err, ThemeDocumentError::Color { .. }),
                "{raw}: {err}"
            );
        }
    }

    #[test]
    fn empty_document_matches_base_with_new_id() {
        let theme =
            ThemeDocument::theme_from_json(r#"{ "id": "brand", "base": "light" }"#).unwrap();
        let base = Theme::light();
        assert_eq!(&*theme.id, "brand");
        assert_eq!(theme.appearance, Appearance::Light);
        assert_eq!(theme.colors.background, base.colors.background);
        assert_eq!(theme.colors.accent.color, base.colors.accent.color);
        assert!((theme.layout.radius - base.layout.radius).abs() < f32::EPSILON);
    }

    #[test]
    fn overrides_apply_through_builder_keeping_mixes_live() {
        let accent = oklch(0.55, 0.23, 295.0);
        let fg = oklch(0.30, 0.05, 120.0);
        let via_builder = Theme::builder("violet", Theme::light())
            .accent(accent)
            .foreground(fg)
            .build();
        let via_json = ThemeDocument::theme_from_json(
            r#"{
                "id": "violet",
                "base": "light",
                "accent": "oklch(0.55 0.23 295)",
                "foreground": "oklch(0.30 0.05 120)"
            }"#,
        )
        .unwrap();
        assert_eq!(
            via_json.colors.accent.color,
            via_builder.colors.accent.color
        );
        assert_eq!(
            via_json.colors.accent.foreground,
            via_builder.colors.accent.foreground
        );
        assert_eq!(via_json.colors.scrollbar, with_alpha(fg, 0.15));
        assert!((via_json.colors.accent.soft().a - 0.15).abs() < 1e-4);
    }

    #[test]
    fn unknown_keys_and_roles_are_rejected() {
        let err =
            ThemeDocument::from_json(r##"{ "id": "x", "base": "light", "primary": "#f00" }"##)
                .unwrap_err();
        let msg = err.to_string();
        assert!(msg.contains("primary") || msg.contains("unknown"), "{msg}");

        let err = ThemeDocument::from_json(
            r##"{ "id": "x", "base": "light",
                  "roles": { "sucess": { "color": "#0f0", "foreground": "#fff" } } }"##,
        )
        .unwrap_err();
        assert!(err.to_string().contains("sucess"));
        assert!(matches!(err, ThemeDocumentError::Json(_)));
    }

    #[test]
    fn accent_and_roles_accent_conflict() {
        let err = ThemeDocument::theme_from_json(
            r##"{
                "id": "x",
                "base": "light",
                "accent": "#006FEE",
                "roles": { "accent": { "color": "#006FEE", "foreground": "#fff" } }
            }"##,
        )
        .unwrap_err();
        assert!(matches!(err, ThemeDocumentError::AccentConflict));
    }

    #[test]
    fn hex_percent_oklch_and_cursor_round_trip() {
        let json = r##"{
            "id": "x",
            "base": "dark",
            "cursor_interactive": "Default",
            "background": "#111",
            "link": "oklch(55% 0.2 250 / 0.9)",
            "vibrant_palette": true,
            "tabs_hover_opacity": 0.4,
            "tooltip_delay_ms": 200,
            "roles": {
                "accent": { "color": "#006fee", "foreground": "#fff", "hover": "#0058be" }
            }
        }"##;
        let doc = ThemeDocument::from_json(json).unwrap();
        let theme = doc.to_theme().unwrap();
        assert_eq!(&*theme.id, "x");
        assert_eq!(theme.appearance, Appearance::Dark);
        assert_eq!(theme.layout.cursor_interactive, Cursor::Default);
        assert!((theme.colors.link.a - 0.9).abs() < 1e-4);
        assert!(theme.colors.vibrant_palette());
        assert!((theme.layout.tabs_hover_opacity - 0.4).abs() < 1e-6);
        assert_eq!(theme.layout.tooltip_delay_ms, 200);
        assert_eq!(
            theme.colors.accent.hover_override(),
            Some(Color::srgb_u8(0x00, 0x58, 0xbe))
        );

        let serialized = doc.to_json().unwrap();
        assert!(!serialized.contains("scrollbar"));
        assert!(!serialized.contains("soft"));
        let reparsed = ThemeDocument::theme_from_json(&serialized).unwrap();
        assert_eq!(reparsed.colors.accent.hover(), theme.colors.accent.hover());
        assert_eq!(reparsed.layout.cursor_interactive, Cursor::Default);
        assert!(reparsed.colors.vibrant_palette());
    }

    #[test]
    fn from_theme_exports_sparse_diff_and_preserves_focus_and_field() {
        let light = Theme::light();
        let accent = Color::srgb_u8(0x00, 0x55, 0xff);
        let focus = Color::srgb_u8(0xff, 0x00, 0x00);
        let custom = Theme::builder("custom-focus", light.clone())
            .accent(accent)
            .focus(focus)
            .radius(12.0)
            .build();
        let exported = ThemeDocument::from_theme("custom-focus", Appearance::Light, &custom);
        assert!(exported.accent.is_none());
        assert!(
            exported
                .roles
                .as_ref()
                .and_then(|r| r.accent.as_ref())
                .is_some()
        );
        assert!(exported.focus.is_some());
        assert_eq!(exported.radius, Some(12.0));
        assert_eq!(exported.field_radius, Some(18.0));
        assert!(exported.background.is_none());

        let reloaded = ThemeDocument::theme_from_json(&exported.to_json().unwrap()).unwrap();
        assert_eq!(reloaded.colors.focus, focus);
        assert_eq!(reloaded.colors.accent.color, accent);
        assert!((reloaded.layout.radius - 12.0).abs() < f32::EPSILON);
        assert!((reloaded.layout.field_radius - 18.0).abs() < f32::EPSILON);
        assert_eq!(reloaded.colors.background, light.colors.background);
    }
}
