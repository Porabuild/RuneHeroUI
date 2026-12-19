//! HeroUI v3 `Accordion` with single or multiple expansion and rotating chevron.

use std::f32::consts::PI;
use std::rc::Rc;

use crate::theme::IconName;
use rune::{Cursor, El, StateAccess, TextStyle, Tx, TxHandler, col, icon, row, text};
use rune_kit::Kit;

use crate::components::common::{
    apply_focus_ring, disabled_opacity, hero_tokens, nonblank, scoped_key,
};

type ToggleHandler = Rc<dyn Fn(StateAccess<'_>, &str, &mut Tx)>;

/// Visual container style of an [`Accordion`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum AccordionVariant {
    /// Clean stacked rows separated by hairline dividers.
    #[default]
    Default,
    /// Grouped elevated card using `surface` background and optional shadow.
    Surface,
}

impl AccordionVariant {
    /// Every accordion variant in declaration order.
    pub const ALL: [AccordionVariant; 2] = [AccordionVariant::Default, AccordionVariant::Surface];

    /// Human-readable label for this variant.
    pub const fn label(self) -> &'static str {
        match self {
            AccordionVariant::Default => "Default",
            AccordionVariant::Surface => "Surface",
        }
    }
}

/// One expandable section inside an [`Accordion`].
pub struct AccordionItem {
    id: String,
    title: String,
    subtitle: Option<String>,
    leading: Option<El>,
    leading_icon: Option<IconName>,
    trailing: Option<El>,
    content: Vec<El>,
    is_disabled: bool,
    is_expanded: Option<bool>,
}

impl AccordionItem {
    /// Creates a collapsed accordion item with stable `id` and heading `title`.
    pub fn new(id: impl Into<String>, title: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            subtitle: None,
            leading: None,
            leading_icon: None,
            trailing: None,
            content: Vec::new(),
            is_disabled: false,
            is_expanded: None,
        }
    }

    /// Sets an optional muted subtitle beneath the item title.
    pub fn subtitle(mut self, subtitle: impl Into<String>) -> Self {
        self.subtitle = nonblank(subtitle);
        self
    }

    /// Places a leading Lucide [`IconName`] inside the trigger row.
    pub fn leading_icon(mut self, icon: IconName) -> Self {
        self.leading_icon = Some(icon);
        self
    }

    /// Places a custom leading [`El`] inside the trigger row.
    pub fn leading(mut self, el: El) -> Self {
        self.leading = Some(el);
        self
    }

    /// Places trailing content beside the trigger (outside the button to avoid nesting).
    pub fn trailing(mut self, el: El) -> Self {
        self.trailing = Some(el);
        self
    }

    /// Appends body content shown when expanded.
    pub fn content(mut self, content: El) -> Self {
        self.content.push(content);
        self
    }

    /// Alias for [`Self::content`].
    pub fn child(self, child: El) -> Self {
        self.content(child)
    }

    /// Disables toggling for this item.
    pub fn is_disabled(mut self, disabled: bool) -> Self {
        self.is_disabled = disabled;
        self
    }

    /// Explicitly marks this item expanded or collapsed, overriding [`Accordion::expanded_keys`].
    pub fn is_expanded(mut self, expanded: bool) -> Self {
        self.is_expanded = Some(expanded);
        self
    }
}

/// Vertically stacked expandable sections exposing `role="button"`,
/// `aria-expanded`, `aria-controls`, rotating Lucide chevrons, and animated height.
///
/// Trigger keys follow `"{key}/item-{id}/trigger"` and region keys follow
/// `"{key}/item-{id}/content"`.
pub struct Accordion {
    key: String,
    variant: AccordionVariant,
    multiple: bool,
    hide_divider: bool,
    is_disabled: bool,
    heading_level: u32,
    width: Option<f32>,
    expanded_keys: Vec<String>,
    items: Vec<AccordionItem>,
    on_toggle: Option<ToggleHandler>,
}

impl Accordion {
    /// Creates an accordion keyed `key` allowing single expansion by default.
    pub fn new(key: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            variant: AccordionVariant::Default,
            multiple: false,
            hide_divider: false,
            is_disabled: false,
            heading_level: 3,
            width: None,
            expanded_keys: Vec::new(),
            items: Vec::new(),
            on_toggle: None,
        }
    }

    /// Sets the visual [`AccordionVariant`].
    pub fn variant(mut self, variant: AccordionVariant) -> Self {
        self.variant = variant;
        self
    }

    /// Declares whether multiple items may remain expanded simultaneously.
    ///
    /// Because [`Accordion`] is controlled via [`Self::expanded_keys`], pass
    /// `multiple(true)` when your [`Self::on_toggle`] handler maintains a set of
    /// open keys rather than replacing a single open key.
    pub fn multiple(mut self, multiple: bool) -> Self {
        self.multiple = multiple;
        self
    }

    /// Returns whether this accordion allows multiple expanded items.
    pub const fn allows_multiple(&self) -> bool {
        self.multiple
    }

    /// Hides the hairline separators drawn between items.
    pub fn hide_divider(mut self, hide: bool) -> Self {
        self.hide_divider = hide;
        self
    }

    /// Disables every accordion item.
    pub fn is_disabled(mut self, disabled: bool) -> Self {
        self.is_disabled = disabled;
        self
    }

    /// Sets the ARIA heading level wrapping each trigger (defaults to `3`).
    pub fn heading_level(mut self, level: u32) -> Self {
        self.heading_level = level.clamp(1, 6);
        self
    }

    /// Fixes the accordion's width in logical points (defaults to full width).
    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width.max(0.0));
        self
    }

    /// Marks a single item `id` expanded (clearing previous keys).
    pub fn expanded(mut self, id: impl Into<String>) -> Self {
        self.expanded_keys = vec![id.into()];
        self
    }

    /// Marks every item whose id appears in `keys` expanded.
    pub fn expanded_keys<I, S>(mut self, keys: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        self.expanded_keys = keys.into_iter().map(Into::into).collect();
        self
    }

    /// Appends an [`AccordionItem`].
    pub fn item(mut self, item: AccordionItem) -> Self {
        self.items.push(item);
        self
    }

    /// Appends an iterator of [`AccordionItem`]s.
    pub fn items(mut self, items: impl IntoIterator<Item = AccordionItem>) -> Self {
        self.items.extend(items);
        self
    }

    /// Attaches a toggle callback receiving the activated item's `id`.
    pub fn on_toggle<S: 'static>(mut self, f: impl Fn(&mut S, &str) + 'static) -> Self {
        self.on_toggle = Some(Rc::new(move |s, id, _tx| f(s.downcast::<S>(), id)));
        self
    }

    /// Attaches a toggle callback receiving `&mut S`, the item's `id`, and `&mut Tx`.
    pub fn on_toggle_tx<S: 'static>(mut self, f: impl Fn(&mut S, &str, &mut Tx) + 'static) -> Self {
        self.on_toggle = Some(Rc::new(move |s, id, tx| f(s.downcast::<S>(), id, tx)));
        self
    }

    /// Builds the accordion element using HeroUI v3 tokens from `k`.
    pub fn build(self, k: &Kit) -> El {
        let tokens = hero_tokens(k);
        let theme = &tokens.theme;
        let radius = theme.layout.capped(theme.layout.radius_xl());
        let border_w = theme.layout.border_width.max(1.0);
        let count = self.items.len();

        let mut root = col().key(self.key.clone()).role("group").items_stretch();
        root = match self.width {
            Some(w) => root.w(w),
            None => root.w_full(),
        };

        if self.variant == AccordionVariant::Surface {
            root = root
                .radius(radius)
                .fill(theme.colors.surface.background)
                .clip_rounded(radius);
            root = k.elevate(root, &theme.layout.surface_shadow);
        }

        let title_style = TextStyle::new(14.0, 500.0).lh(20.0);
        let subtitle_style = TextStyle::new(12.0, 400.0).lh(16.0);

        for (index, item) in self.items.into_iter().enumerate() {
            let expanded = item
                .is_expanded
                .unwrap_or_else(|| self.expanded_keys.iter().any(|k| k == &item.id));
            let disabled = self.is_disabled || item.is_disabled;
            let item_key = scoped_key(&self.key, &format!("item-{}", item.id));
            let trigger_key = scoped_key(&item_key, "trigger");
            let content_key = scoped_key(&item_key, "content");

            let divider_base = if self.variant == AccordionVariant::Surface {
                theme.colors.surface.background
            } else {
                theme.colors.background
            };
            let divider_color = if theme.is_dark() {
                rune::theme::for_blend(theme.colors.separator.alpha(0.65), divider_base)
            } else {
                theme.colors.separator
            };
            let mut item_el = col().key(item_key.clone()).items_stretch();
            if index > 0 && !self.hide_divider {
                item_el = item_el.border_sides([border_w, 0.0, 0.0, 0.0], divider_color);
            }

            let mut trigger_content = row().center_y().gap(10.0).grow(1.0).min_w(0.0);
            if let Some(name) = item.leading_icon {
                trigger_content = trigger_content.child(
                    icon(name.to_rune_icon(), 16.0)
                        .color(theme.colors.muted)
                        .a11y_hidden(),
                );
            } else if let Some(leading) = item.leading {
                trigger_content = trigger_content.child(leading.a11y_hidden());
            }

            let mut title_col = col().gap(2.0).grow(1.0).min_w(0.0);
            title_col = title_col.child(
                text(item.title.clone())
                    .font(title_style)
                    .color(theme.colors.foreground)
                    .wrap(),
            );
            if let Some(subtitle) = item.subtitle {
                title_col = title_col.child(
                    text(subtitle)
                        .font(subtitle_style)
                        .color(theme.colors.muted)
                        .wrap(),
                );
            }
            trigger_content = trigger_content.child(title_col.a11y_hidden());

            let chevron = icon(IconName::ChevronDown.to_rune_icon(), 16.0)
                .key(scoped_key(&item_key, "chevron"))
                .color(theme.colors.muted)
                .icon_rotation(if expanded { PI } else { 0.0 })
                .token_motion(k.motion.disclosure)
                .a11y_hidden();

            let trigger = row()
                .key(trigger_key.clone())
                .role("button")
                .label(item.title)
                .expanded(expanded)
                .controls(content_key.clone())
                .min_h(44.0)
                .px(16.0)
                .py(16.0)
                .gap(12.0)
                .center_y()
                .justify_between()
                .focusable(!disabled)
                .disabled(disabled)
                .child(trigger_content);

            let hover_base = if self.variant == AccordionVariant::Surface {
                theme.colors.surface.background
            } else {
                theme.colors.background
            };
            let focus_radius = if self.variant == AccordionVariant::Surface && count == 1 {
                radius
            } else {
                theme.layout.radius_sm()
            };
            let on_toggle = self.on_toggle.clone();
            let id = item.id;
            let finalize_trigger = |mut el: El| {
                if !disabled {
                    let hover =
                        rune::theme::for_blend(theme.colors.foreground.alpha(0.04), hover_base);
                    el = k
                        .apply_hover_motion(el.hover(hover))
                        .cursor(Cursor::Pointer)
                        .press_on_return();
                    if let Some(cb) = on_toggle {
                        el = el.on_press(TxHandler::from_erased(move |s, tx| {
                            cb(s, &id, tx);
                        }));
                    }
                }
                apply_focus_ring(k, el, focus_radius, false)
            };

            let header = match item.trailing {
                Some(trailing) => {
                    let trigger = finalize_trigger(trigger);
                    row()
                        .w_full()
                        .center_y()
                        .gap(8.0)
                        .pr(16.0)
                        .child(
                            col()
                                .role("heading")
                                .level(self.heading_level)
                                .grow(1.0)
                                .min_w(0.0)
                                .items_stretch()
                                .child(trigger),
                        )
                        .child(trailing)
                        .child(chevron)
                }
                None => {
                    let trigger = finalize_trigger(trigger.child(chevron));
                    col()
                        .role("heading")
                        .level(self.heading_level)
                        .items_stretch()
                        .child(trigger)
                }
            };

            let mut body_inner = col().px(16.0).pb(16.0).gap(8.0);
            for child in item.content {
                body_inner = body_inner.child(child);
            }

            let mut body = col()
                .key(content_key)
                .role("region")
                .labelled_by(trigger_key)
                .animated_height_auto(expanded, k.motion.disclosure)
                .opacity(if expanded { 1.0 } else { 0.0 })
                .token_motion(k.motion.disclosure)
                .child(body_inner);
            if !expanded {
                body = body.a11y_hidden().inert();
            }

            item_el = item_el.child(header).child(body);
            item_el = disabled_opacity(k, item_el, disabled);
            root = root.child(item_el);
        }

        root
    }
}
