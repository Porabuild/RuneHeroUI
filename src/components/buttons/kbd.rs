//! HeroUI v3 `Kbd` and `KbdKey` rendering keyboard shortcut keycaps.

use crate::core::Size;
use rune::{Direction, El, TextStyle, row, text};
use rune_kit::Kit;

use crate::components::common::{hero_tokens, nonblank, scoped_key};

use super::apply_opt_key;

/// Visual style of a [`Kbd`] keycap cluster.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum KbdVariant {
    /// Neutral chip using `default` background and `border` hairline.
    #[default]
    Default,
    /// Transparent keycap for inline prose.
    Light,
}

impl KbdVariant {
    /// Every `Kbd` variant in declaration order.
    pub const ALL: [KbdVariant; 2] = [KbdVariant::Default, KbdVariant::Light];

    /// Human-readable label for this variant.
    pub const fn label(self) -> &'static str {
        match self {
            KbdVariant::Default => "Default",
            KbdVariant::Light => "Light",
        }
    }
}

/// Named special key matching HeroUI v3's `KbdKey` vocabulary.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum KbdKey {
    /// `"command"` — ⌘.
    Command,
    /// `"shift"` — ⇧.
    Shift,
    /// `"ctrl"` — ⌃.
    Ctrl,
    /// `"option"` — ⌥.
    Option,
    /// `"enter"` — ↵.
    Enter,
    /// `"delete"` — ⌫.
    Delete,
    /// `"escape"` — ⎋.
    Escape,
    /// `"tab"` — ⇥.
    Tab,
    /// `"capslock"` — ⇪.
    CapsLock,
    /// `"up"` — ↑.
    Up,
    /// `"right"` — →.
    Right,
    /// `"down"` — ↓.
    Down,
    /// `"left"` — ←.
    Left,
    /// `"pageup"` — ⇞.
    PageUp,
    /// `"pagedown"` — ⇟.
    PageDown,
    /// `"home"` — ↖.
    Home,
    /// `"end"` — ↘.
    End,
    /// `"help"` — ?.
    Help,
    /// `"space"` — ␣.
    Space,
    /// `"fn"` — Fn.
    Fn,
    /// `"win"` — ⌘.
    Win,
    /// `"alt"` — ⌥.
    Alt,
}

impl KbdKey {
    /// Every named key in declaration order.
    pub const ALL: [KbdKey; 22] = [
        KbdKey::Command,
        KbdKey::Shift,
        KbdKey::Ctrl,
        KbdKey::Option,
        KbdKey::Enter,
        KbdKey::Delete,
        KbdKey::Escape,
        KbdKey::Tab,
        KbdKey::CapsLock,
        KbdKey::Up,
        KbdKey::Right,
        KbdKey::Down,
        KbdKey::Left,
        KbdKey::PageUp,
        KbdKey::PageDown,
        KbdKey::Home,
        KbdKey::End,
        KbdKey::Help,
        KbdKey::Space,
        KbdKey::Fn,
        KbdKey::Win,
        KbdKey::Alt,
    ];

    /// The compact glyph rendered inside the keycap.
    pub const fn symbol(self) -> &'static str {
        match self {
            KbdKey::Command | KbdKey::Win => "⌘",
            KbdKey::Shift => "⇧",
            KbdKey::Ctrl => "⌃",
            KbdKey::Option | KbdKey::Alt => "⌥",
            KbdKey::Enter => "↵",
            KbdKey::Delete => "⌫",
            KbdKey::Escape => "⎋",
            KbdKey::Tab => "⇥",
            KbdKey::CapsLock => "⇪",
            KbdKey::Up => "↑",
            KbdKey::Right => "→",
            KbdKey::Down => "↓",
            KbdKey::Left => "←",
            KbdKey::PageUp => "⇞",
            KbdKey::PageDown => "⇟",
            KbdKey::Home => "↖",
            KbdKey::End => "↘",
            KbdKey::Help => "?",
            KbdKey::Space => "␣",
            KbdKey::Fn => "Fn",
        }
    }

    /// The accessible full name of this key (e.g. `"Command"`, `"Control"`).
    pub const fn label(self) -> &'static str {
        match self {
            KbdKey::Command => "Command",
            KbdKey::Shift => "Shift",
            KbdKey::Ctrl => "Control",
            KbdKey::Option => "Option",
            KbdKey::Enter => "Enter",
            KbdKey::Delete => "Delete",
            KbdKey::Escape => "Escape",
            KbdKey::Tab => "Tab",
            KbdKey::CapsLock => "Caps Lock",
            KbdKey::Up => "Up",
            KbdKey::Right => "Right",
            KbdKey::Down => "Down",
            KbdKey::Left => "Left",
            KbdKey::PageUp => "Page Up",
            KbdKey::PageDown => "Page Down",
            KbdKey::Home => "Home",
            KbdKey::End => "End",
            KbdKey::Help => "Help",
            KbdKey::Space => "Space",
            KbdKey::Fn => "Fn",
            KbdKey::Win => "Win",
            KbdKey::Alt => "Alt",
        }
    }
}

enum KeyEntry {
    Abbr(KbdKey),
    Text(String),
}

/// Displays one or more keyboard shortcut keycaps using HeroUI `theme.layout.radius`.
pub struct Kbd {
    key: Option<String>,
    variant: KbdVariant,
    size: Size,
    entries: Vec<KeyEntry>,
    separator: Option<String>,
}

impl Default for Kbd {
    fn default() -> Self {
        Self::new()
    }
}

impl Kbd {
    /// Creates an empty keyboard shortcut display.
    pub fn new() -> Self {
        Self {
            key: None,
            variant: KbdVariant::Default,
            size: Size::Md,
            entries: Vec::new(),
            separator: None,
        }
    }

    /// Convenience constructor for a slice of plain text key labels (e.g. `&["Ctrl", "K"]`).
    pub fn combo<S: AsRef<str>>(keys: &[S]) -> Self {
        let mut kbd = Self::new();
        for key in keys {
            kbd = kbd.text(key.as_ref());
        }
        kbd
    }

    /// Sets the element key attached to the keycap group root.
    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = nonblank(key);
        self
    }

    /// Sets the visual [`KbdVariant`].
    pub fn variant(mut self, variant: KbdVariant) -> Self {
        self.variant = variant;
        self
    }

    /// Sets the keycap [`Size`] (`Sm`, `Md`, or `Lg`).
    pub fn size(mut self, size: Size) -> Self {
        self.size = size;
        self
    }

    /// Appends a named modifier or navigation [`KbdKey`] glyph.
    pub fn abbr(mut self, key: KbdKey) -> Self {
        self.entries.push(KeyEntry::Abbr(key));
        self
    }

    /// Appends a literal key label (e.g. `"K"`, `"S"`, or `"Enter"`).
    pub fn text(mut self, label: impl Into<String>) -> Self {
        self.entries.push(KeyEntry::Text(label.into()));
        self
    }

    /// Inserts an optional visual separator (such as `"+"`) between keycaps.
    pub fn separator(mut self, sep: impl Into<String>) -> Self {
        self.separator = nonblank(sep);
        self
    }

    /// Builds the keyboard shortcut keycap cluster using HeroUI v3 tokens from `k`.
    pub fn build(self, k: &Kit) -> El {
        let tokens = hero_tokens(k);
        let theme = &tokens.theme;
        let radius = theme.layout.capped(theme.layout.radius_md());
        let (height, pad_x, font_size, gap) = match self.size {
            Size::Sm => (18.0, 5.0, 11.0, 2.0),
            Size::Md => (20.0, 6.0, 12.0, 3.0),
            Size::Lg => (24.0, 8.0, 13.0, 4.0),
        };
        let font = TextStyle::new(font_size, 500.0).lh(height);
        let (fill, ink, border) = match self.variant {
            KbdVariant::Default => (
                theme.colors.default.color,
                theme.colors.muted,
                Some((theme.layout.border_width, theme.colors.border)),
            ),
            KbdVariant::Light => (rune::Color::TRANSPARENT, theme.colors.muted, None),
        };

        let a11y_label = self
            .entries
            .iter()
            .map(|entry| match entry {
                KeyEntry::Abbr(abbr) => abbr.label(),
                KeyEntry::Text(label) => label.as_str(),
            })
            .collect::<Vec<_>>()
            .join(" ");

        let mut root = row()
            .role("group")
            .label(a11y_label)
            .dir(Direction::Ltr)
            .center_y()
            .gap(gap);

        for (index, entry) in self.entries.into_iter().enumerate() {
            if index > 0
                && let Some(sep) = &self.separator
            {
                root = root.child(
                    text(sep.clone())
                        .font(TextStyle::new(font_size, 400.0).lh(height))
                        .color(theme.colors.muted)
                        .a11y_hidden(),
                );
            }
            let glyph = match entry {
                KeyEntry::Abbr(abbr) => abbr.symbol().to_owned(),
                KeyEntry::Text(label) => label,
            };
            let mut cap = row()
                .min_w(height)
                .h(height)
                .px(pad_x)
                .center()
                .radius(radius)
                .fill(fill)
                .a11y_hidden();
            if let Some((w, color)) = border {
                cap = cap.border(w, color).border_layout();
            }
            if let Some(base) = &self.key {
                cap = cap.key(scoped_key(base, &format!("cap-{index}")));
            }
            root = root.child(cap.child(text(glyph).font(font).color(ink)));
        }

        apply_opt_key(root, self.key)
    }
}
