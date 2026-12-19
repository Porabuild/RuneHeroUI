//! HeroUI v3 `Breadcrumbs` navigation trail with chevron separators and `aria-current="page"`.

use std::rc::Rc;

use crate::core::Size;
use crate::theme::IconName;
use rune::{Current, Cursor, El, StateAccess, Tx, TxHandler, icon, row, text};
use rune_kit::Kit;

use crate::components::common::{
    apply_focus_ring, control_font, control_icon_size, disabled_opacity, hero_tokens, nonblank,
    scoped_key,
};

type SelectHandler = Rc<dyn Fn(StateAccess<'_>, &str, &mut Tx)>;

/// Single crumb entry inside [`Breadcrumbs`].
pub struct BreadcrumbItem {
    id: String,
    label: String,
    href: Option<String>,
    leading_icon: Option<IconName>,
    is_disabled: bool,
}

impl BreadcrumbItem {
    /// Creates a breadcrumb item with stable `id` and visible `label`.
    pub fn new(id: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            href: None,
            leading_icon: None,
            is_disabled: false,
        }
    }

    /// Sets an optional destination URL on ancestor links.
    pub fn href(mut self, url: impl Into<String>) -> Self {
        self.href = nonblank(url);
        self
    }

    /// Places a leading Lucide [`IconName`] before the crumb label.
    pub fn leading_icon(mut self, icon: IconName) -> Self {
        self.leading_icon = Some(icon);
        self
    }

    /// Disables navigation for this crumb.
    pub fn is_disabled(mut self, disabled: bool) -> Self {
        self.is_disabled = disabled;
        self
    }
}

/// Hierarchical navigation trail separating clickable ancestor links with
/// chevrons and marking the final item `aria-current="page"`.
pub struct Breadcrumbs {
    key: String,
    label: String,
    separator_icon: IconName,
    size: Size,
    is_disabled: bool,
    items: Vec<BreadcrumbItem>,
    on_select: Option<SelectHandler>,
}

impl Breadcrumbs {
    /// Creates a breadcrumbs trail keyed `key` with default accessible label `"Breadcrumb"`.
    pub fn new(key: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            label: "Breadcrumb".to_owned(),
            separator_icon: IconName::ChevronRight,
            size: Size::Md,
            is_disabled: false,
            items: Vec::new(),
            on_select: None,
        }
    }

    /// Overrides the accessible landmark label (defaults to `"Breadcrumb"`).
    pub fn label(mut self, label: impl Into<String>) -> Self {
        if let Some(non_empty) = nonblank(label) {
            self.label = non_empty;
        }
        self
    }

    /// Overrides the separator glyph (defaults to [`IconName::ChevronRight`]).
    pub fn separator_icon(mut self, icon: IconName) -> Self {
        self.separator_icon = icon;
        self
    }

    /// Sets the text and icon [`Size`].
    pub fn size(mut self, size: Size) -> Self {
        self.size = size;
        self
    }

    /// Disables every ancestor link in the trail.
    pub fn is_disabled(mut self, disabled: bool) -> Self {
        self.is_disabled = disabled;
        self
    }

    /// Appends a [`BreadcrumbItem`].
    pub fn item(mut self, item: BreadcrumbItem) -> Self {
        self.items.push(item);
        self
    }

    /// Appends an iterator of [`BreadcrumbItem`]s.
    pub fn items(mut self, items: impl IntoIterator<Item = BreadcrumbItem>) -> Self {
        self.items.extend(items);
        self
    }

    /// Attaches a callback receiving the clicked ancestor item's `id`.
    pub fn on_select<S: 'static>(mut self, f: impl Fn(&mut S, &str) + 'static) -> Self {
        self.on_select = Some(Rc::new(move |s, id, _tx| f(s.downcast::<S>(), id)));
        self
    }

    /// Attaches a callback receiving `&mut S`, the clicked ancestor `id`, and `&mut Tx`.
    pub fn on_select_tx<S: 'static>(mut self, f: impl Fn(&mut S, &str, &mut Tx) + 'static) -> Self {
        self.on_select = Some(Rc::new(move |s, id, tx| f(s.downcast::<S>(), id, tx)));
        self
    }

    /// Builds the breadcrumbs navigation landmark using HeroUI v3 tokens from `k`.
    pub fn build(self, k: &Kit) -> El {
        let tokens = hero_tokens(k);
        let theme = &tokens.theme;
        let font = control_font(k, self.size);
        let icon_px = (control_icon_size(self.size) - 2.0).max(12.0);
        let count = self.items.len();

        let mut nav = row()
            .key(self.key.clone())
            .role("navigation")
            .label(self.label)
            .center_y()
            .gap(6.0);

        for (index, item) in self.items.into_iter().enumerate() {
            if index > 0 {
                nav = nav.child(
                    icon(self.separator_icon.to_rune_icon(), icon_px)
                        .color(theme.colors.muted)
                        .a11y_hidden(),
                );
            }

            let is_current = index + 1 == count;
            let disabled = self.is_disabled || item.is_disabled;
            let item_key = scoped_key(&self.key, &format!("item-{}", item.id));

            if is_current {
                let mut current_el = row()
                    .key(item_key)
                    .current(Current::Page)
                    .center_y()
                    .gap(4.0);
                if let Some(name) = item.leading_icon {
                    current_el = current_el.child(
                        icon(name.to_rune_icon(), icon_px)
                            .color(theme.colors.foreground)
                            .a11y_hidden(),
                    );
                }
                let label_style = rune::TextStyle {
                    weight: 500.0,
                    ..font
                };
                current_el = current_el.child(
                    text(item.label)
                        .font(label_style)
                        .color(theme.colors.foreground),
                );
                nav = nav.child(current_el);
            } else {
                let mut link = row()
                    .key(item_key)
                    .role("link")
                    .label(item.label.clone())
                    .center_y()
                    .gap(4.0)
                    .radius(theme.layout.radius_sm())
                    .focusable(!disabled)
                    .disabled(disabled);
                link = apply_focus_ring(k, link, theme.layout.radius_sm(), false);

                if let Some(name) = item.leading_icon {
                    let mut ic = icon(name.to_rune_icon(), icon_px)
                        .color(theme.colors.muted)
                        .a11y_hidden();
                    if !disabled {
                        ic = ic.group_color(theme.colors.foreground);
                    }
                    link = link.child(ic);
                }

                let mut label_el = text(item.label).font(font).color(theme.colors.muted);
                if !disabled {
                    label_el = label_el.group_color(theme.colors.foreground);
                }
                link = link.child(label_el.a11y_hidden());

                if !disabled {
                    link = link.hover_group().cursor(Cursor::Pointer).press_on_return();
                    if let Some(url) = item.href {
                        link = link.href(url);
                    }
                    if let Some(cb) = &self.on_select {
                        let cb = Rc::clone(cb);
                        let id = item.id;
                        link = link.on_press(TxHandler::from_erased(move |s, tx| {
                            cb(s, &id, tx);
                        }));
                    }
                }
                link = disabled_opacity(k, link, disabled);
                nav = nav.child(link);
            }
        }

        nav
    }
}
