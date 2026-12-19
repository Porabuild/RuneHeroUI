//! HeroUI v3 `Pagination` with page windowing, ellipsis, and previous/next controls.

use std::rc::Rc;

use crate::core::Size;
use crate::theme::IconName;
use rune::{Current, Cursor, El, StateAccess, TextStyle, Tx, TxHandler, icon, row, text};
use rune_kit::Kit;

use crate::components::common::{
    apply_focus_ring, disabled_opacity, hero_tokens, nonblank, scoped_key,
};

type ChangeHandler = Rc<dyn Fn(StateAccess<'_>, usize, &mut Tx)>;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PageSlot {
    Page(usize),
    Ellipsis,
}

/// Computes the ordered page/ellipsis slots for `page` in `1..=total`.
fn page_slots(page: usize, total: usize, siblings: usize, boundaries: usize) -> Vec<PageSlot> {
    if total == 0 {
        return Vec::new();
    }
    let total_visible = boundaries * 2 + siblings * 2 + 3;
    if total <= total_visible {
        return (1..=total).map(PageSlot::Page).collect();
    }

    let left_sibling = page.saturating_sub(siblings).max(boundaries + 1);
    let right_sibling = (page + siblings).min(total.saturating_sub(boundaries));
    let show_left_ellipsis = left_sibling > boundaries + 2;
    let show_right_ellipsis = right_sibling + 1 < total.saturating_sub(boundaries);

    let mut out = Vec::new();
    for p in 1..=boundaries.min(total) {
        out.push(PageSlot::Page(p));
    }

    if show_left_ellipsis {
        out.push(PageSlot::Ellipsis);
    } else {
        for p in (boundaries + 1)..left_sibling {
            out.push(PageSlot::Page(p));
        }
    }

    let mid_start = left_sibling.max(boundaries + 1);
    let mid_end = right_sibling.min(total.saturating_sub(boundaries));
    for p in mid_start..=mid_end {
        if out.last() != Some(&PageSlot::Page(p)) {
            out.push(PageSlot::Page(p));
        }
    }

    if show_right_ellipsis {
        out.push(PageSlot::Ellipsis);
    } else {
        for p in (mid_end + 1)..total.saturating_sub(boundaries).saturating_add(1) {
            if out.last() != Some(&PageSlot::Page(p)) {
                out.push(PageSlot::Page(p));
            }
        }
    }

    let right_start = total.saturating_sub(boundaries).saturating_add(1);
    for p in right_start..=total {
        if out.last() != Some(&PageSlot::Page(p)) {
            out.push(PageSlot::Page(p));
        }
    }
    out
}

/// Controlled pagination bar with previous/next chevrons, numbered page buttons,
/// ellipsis windowing, and `aria-current="page"` on the active page.
///
/// Keys follow `"{key}/prev"`, `"{key}/next"`, `"{key}/page-{n}"`, and
/// `"{key}/ellipsis-{idx}"`.
pub struct Pagination {
    key: String,
    label: String,
    page: usize,
    total: usize,
    size: Size,
    siblings: usize,
    boundaries: usize,
    show_controls: bool,
    show_links: bool,
    is_disabled: bool,
    full_width: bool,
    summary: Option<String>,
    on_change: Option<ChangeHandler>,
}

impl Pagination {
    /// Creates a pagination control for `page` of `total` pages (clamped to `>= 1`).
    pub fn new(key: impl Into<String>, page: usize, total: usize) -> Self {
        let total = total.max(1);
        Self {
            key: key.into(),
            label: "Pagination".to_owned(),
            page: page.clamp(1, total),
            total,
            size: Size::Md,
            siblings: 1,
            boundaries: 1,
            show_controls: true,
            show_links: true,
            is_disabled: false,
            full_width: false,
            summary: None,
            on_change: None,
        }
    }

    /// Overrides the accessible navigation landmark label (defaults to `"Pagination"`).
    pub fn label(mut self, label: impl Into<String>) -> Self {
        if let Some(non_empty) = nonblank(label) {
            self.label = non_empty;
        }
        self
    }

    /// Sets the button cell [`Size`] (`Sm` 28 pt, `Md` 32 pt, `Lg` 36 pt).
    pub fn size(mut self, size: Size) -> Self {
        self.size = size;
        self
    }

    /// Sets how many sibling pages appear on each side of the current page (default `1`).
    pub fn siblings(mut self, siblings: usize) -> Self {
        self.siblings = siblings;
        self
    }

    /// Sets how many boundary pages stay visible at each end (default `1`).
    pub fn boundaries(mut self, boundaries: usize) -> Self {
        self.boundaries = boundaries;
        self
    }

    /// Shows or hides previous/next chevron buttons (default `true`).
    pub fn show_controls(mut self, show: bool) -> Self {
        self.show_controls = show;
        self
    }

    /// Shows or hides numbered page links and ellipses (default `true`).
    pub fn show_links(mut self, show: bool) -> Self {
        self.show_links = show;
        self
    }

    /// Disables every control in the pagination bar.
    pub fn is_disabled(mut self, disabled: bool) -> Self {
        self.is_disabled = disabled;
        self
    }

    /// Expands the pagination root across its parent's width.
    pub fn full_width(mut self, full_width: bool) -> Self {
        self.full_width = full_width;
        self
    }

    /// Displays an optional summary label (for example `"Page 2 of 10"`) before the controls.
    pub fn summary(mut self, summary: impl Into<String>) -> Self {
        self.summary = nonblank(summary);
        self
    }

    /// Attaches a callback invoked with the newly requested 1-based page number.
    pub fn on_change<S: 'static>(mut self, f: impl Fn(&mut S, usize) + 'static) -> Self {
        self.on_change = Some(Rc::new(move |s, page, _tx| f(s.downcast::<S>(), page)));
        self
    }

    /// Attaches a callback receiving `&mut S`, the requested page number, and `&mut Tx`.
    pub fn on_change_tx<S: 'static>(
        mut self,
        f: impl Fn(&mut S, usize, &mut Tx) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(move |s, page, tx| f(s.downcast::<S>(), page, tx)));
        self
    }

    /// Builds the pagination navigation bar using HeroUI v3 tokens from `k`.
    pub fn build(self, k: &Kit) -> El {
        let tokens = hero_tokens(k);
        let theme = &tokens.theme;
        let (cell, font_size, icon_px) = match self.size {
            Size::Sm => (28.0, 12.0, 14.0),
            Size::Md => (32.0, 14.0, 15.0),
            Size::Lg => (36.0, 15.0, 16.0),
        };
        let font = TextStyle::new(font_size, 500.0).lh(cell);
        let radius = 999.0;

        let mut controls = row().center_y().gap(4.0);

        if self.show_controls {
            let prev_enabled = !self.is_disabled && self.page > 1;
            let mut prev = row()
                .key(scoped_key(&self.key, "prev"))
                .role("button")
                .label("Previous page")
                .size(cell, cell)
                .center()
                .radius(radius)
                .focusable(prev_enabled)
                .disabled(!prev_enabled)
                .child(
                    icon(IconName::ChevronLeft.to_rune_icon(), icon_px)
                        .color(theme.colors.foreground)
                        .a11y_hidden(),
                );
            prev = apply_focus_ring(k, prev, radius, false);
            if prev_enabled {
                prev = k
                    .apply_hover_motion(prev.hover(theme.colors.default.color))
                    .cursor(Cursor::Pointer)
                    .press_on_return();
                if let Some(cb) = &self.on_change {
                    let cb = Rc::clone(cb);
                    let target = self.page - 1;
                    prev = prev.on_press(TxHandler::from_erased(move |s, tx| {
                        cb(s, target, tx);
                    }));
                }
            }
            prev = disabled_opacity(k, prev, !prev_enabled);
            controls = controls.child(prev);
        }

        if self.show_links {
            let slots = page_slots(self.page, self.total, self.siblings, self.boundaries);
            let mut ellipsis_idx = 0usize;
            for slot in slots {
                match slot {
                    PageSlot::Ellipsis => {
                        ellipsis_idx += 1;
                        controls = controls.child(
                            row()
                                .key(scoped_key(&self.key, &format!("ellipsis-{ellipsis_idx}")))
                                .size(cell, cell)
                                .center()
                                .a11y_hidden()
                                .child(text("…").font(font).color(theme.colors.muted)),
                        );
                    }
                    PageSlot::Page(num) => {
                        let active = num == self.page;
                        let enabled = !self.is_disabled;
                        let bg = if active {
                            theme.colors.default.color
                        } else {
                            rune::Color::TRANSPARENT
                        };
                        let fg = theme.colors.foreground;
                        let mut cell_el = row()
                            .key(scoped_key(&self.key, &format!("page-{num}")))
                            .role("button")
                            .label(format!("Page {num}"))
                            .min_w(cell)
                            .h(cell)
                            .px(6.0)
                            .center()
                            .radius(radius)
                            .fill(bg)
                            .focusable(enabled)
                            .disabled(!enabled)
                            .child(text(num.to_string()).font(font).color(fg).a11y_hidden());
                        if active {
                            cell_el = cell_el.current(Current::Page);
                        }
                        cell_el = apply_focus_ring(k, cell_el, radius, false);
                        if enabled {
                            let hover = if active {
                                theme.colors.default.hover()
                            } else {
                                theme.colors.default.color
                            };
                            cell_el = k
                                .apply_hover_motion(cell_el.hover(hover))
                                .cursor(Cursor::Pointer)
                                .press_on_return();
                            if !active && let Some(cb) = &self.on_change {
                                let cb = Rc::clone(cb);
                                cell_el = cell_el.on_press(TxHandler::from_erased(move |s, tx| {
                                    cb(s, num, tx);
                                }));
                            }
                        }
                        cell_el = disabled_opacity(k, cell_el, !enabled);
                        controls = controls.child(cell_el);
                    }
                }
            }
        }

        if self.show_controls {
            let next_enabled = !self.is_disabled && self.page < self.total;
            let mut next = row()
                .key(scoped_key(&self.key, "next"))
                .role("button")
                .label("Next page")
                .size(cell, cell)
                .center()
                .radius(radius)
                .focusable(next_enabled)
                .disabled(!next_enabled)
                .child(
                    icon(IconName::ChevronRight.to_rune_icon(), icon_px)
                        .color(theme.colors.foreground)
                        .a11y_hidden(),
                );
            next = apply_focus_ring(k, next, radius, false);
            if next_enabled {
                next = k
                    .apply_hover_motion(next.hover(theme.colors.default.color))
                    .cursor(Cursor::Pointer)
                    .press_on_return();
                if let Some(cb) = &self.on_change {
                    let cb = Rc::clone(cb);
                    let target = self.page + 1;
                    next = next.on_press(TxHandler::from_erased(move |s, tx| {
                        cb(s, target, tx);
                    }));
                }
            }
            next = disabled_opacity(k, next, !next_enabled);
            controls = controls.child(next);
        }

        let mut root = row()
            .key(self.key)
            .role("navigation")
            .label(self.label)
            .center_y()
            .gap(12.0);
        if self.full_width {
            root = root.w_full().justify_between();
        }
        if let Some(summary) = self.summary {
            root = root.child(
                text(summary)
                    .font(TextStyle::new(font_size, 400.0).lh(cell))
                    .color(theme.colors.muted),
            );
        }
        root.child(controls)
    }
}
