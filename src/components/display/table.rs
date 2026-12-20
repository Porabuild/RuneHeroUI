//! Table — HeroUI v3 data table with rounded tray header, inset body card,
//! row hairlines, sorting headers, row selection, and custom cell elements.

use std::collections::HashSet;
use std::rc::Rc;

use crate::core::{Color, SelectionMode};
use crate::theme::IconName;
use rune::{El, StateAccess, TextStyle, Tx, TxHandler, col, icon, row, text};
use rune_kit::Kit;

use crate::components::common::{hero_tokens, nonblank, soft_bg_for_role};
use crate::components::display::surface::apply_shadows;

type KeyHandler = Rc<dyn Fn(StateAccess<'_>, &str, &mut Tx)>;

/// Visual container style for [`Table`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum TableVariant {
    /// Outer `surface_secondary` rounded tray housing an inset elevated body card
    /// (HeroUI v3 default).
    #[default]
    Primary,
    /// Flat header strip above borderless rows separated by hairlines.
    Secondary,
}

impl TableVariant {
    /// Every table variant, in declaration order.
    pub const ALL: [TableVariant; 2] = [TableVariant::Primary, TableVariant::Secondary];

    /// A human-readable label for this variant.
    pub fn label(self) -> &'static str {
        match self {
            TableVariant::Primary => "Primary",
            TableVariant::Secondary => "Secondary",
        }
    }
}

/// Horizontal alignment for a [`TableColumn`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum TableAlign {
    /// Leading edge (left in LTR).
    #[default]
    Start,
    /// Horizontally centered.
    Center,
    /// Trailing edge (right in LTR).
    End,
}

impl TableAlign {
    fn apply(self, el: El) -> El {
        match self {
            TableAlign::Start => el.justify_start(),
            TableAlign::Center => el.justify_center(),
            TableAlign::End => el.justify_end(),
        }
    }
}

/// Sort direction for a [`Table`] column.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum TableSortDirection {
    /// Ascending (`A -> Z`, `0 -> 9`).
    #[default]
    Ascending,
    /// Descending (`Z -> A`, `9 -> 0`).
    Descending,
}

/// Active sort state for a [`Table`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TableSort {
    /// Key of the currently sorted column.
    pub column: String,
    /// Direction of sorting.
    pub direction: TableSortDirection,
}

impl TableSort {
    /// Creates a sort descriptor for `column` and `direction`.
    pub fn new(column: impl Into<String>, direction: TableSortDirection) -> Self {
        Self {
            column: column.into(),
            direction,
        }
    }
}

/// Column definition for [`Table`].
pub struct TableColumn {
    key: String,
    label: String,
    width: Option<f32>,
    align: TableAlign,
    header_align: Option<TableAlign>,
    sortable: bool,
}

impl TableColumn {
    /// Creates a column whose default key is the lowercased `label`.
    pub fn new(label: impl Into<String>) -> Self {
        let label = label.into();
        let key = label.to_lowercase();
        Self {
            key,
            label,
            width: None,
            align: TableAlign::Start,
            header_align: None,
            sortable: false,
        }
    }

    /// Overrides the stable column key reported by [`Table::on_sort`].
    pub fn key(mut self, key: impl Into<String>) -> Self {
        if let Some(k) = nonblank(key) {
            self.key = k;
        }
        self
    }

    /// Fixes the column width in logical points (equal flexible share when unset).
    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(if width.is_finite() {
            width.max(0.0)
        } else {
            0.0
        });
        self
    }

    /// Sets horizontal alignment for body cells (and header unless overridden).
    pub fn align(mut self, align: TableAlign) -> Self {
        self.align = align;
        self
    }

    /// Overrides horizontal alignment for the header cell independently of body cells.
    pub fn header_align(mut self, align: TableAlign) -> Self {
        self.header_align = Some(align);
        self
    }

    /// Marks the column header as sortable and clickable.
    pub fn sortable(mut self, sortable: bool) -> Self {
        self.sortable = sortable;
        self
    }
}

/// Single cell value inside a [`TableRow`].
pub enum TableCell {
    /// Plain text cell rendered in `14/20` foreground typography.
    Text(String),
    /// Custom element content (such as a status `Chip` or action button).
    Element(El),
}

impl TableCell {
    /// Creates a text cell.
    pub fn text(value: impl Into<String>) -> Self {
        Self::Text(value.into())
    }

    /// Creates a cell holding a custom element.
    pub fn el(element: El) -> Self {
        Self::Element(element)
    }
}

/// Row definition for [`Table`].
pub struct TableRow {
    key: String,
    cells: Vec<TableCell>,
    text_value: Option<String>,
    disabled: bool,
}

impl TableRow {
    /// Creates an empty row identified by `key`.
    pub fn new(key: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            cells: Vec::new(),
            text_value: None,
            disabled: false,
        }
    }

    /// Appends a [`TableCell`].
    pub fn cell(mut self, cell: TableCell) -> Self {
        self.cells.push(cell);
        self
    }

    /// Appends a plain text cell.
    pub fn text_cell(mut self, value: impl Into<String>) -> Self {
        self.cells.push(TableCell::text(value));
        self
    }

    /// Appends a custom element cell.
    pub fn el_cell(mut self, element: El) -> Self {
        self.cells.push(TableCell::el(element));
        self
    }

    /// Sets the accessible label summarizing this row.
    pub fn text_value(mut self, value: impl Into<String>) -> Self {
        self.text_value = nonblank(value);
        self
    }

    /// Marks the row disabled so selection and press callbacks are suppressed.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

/// HeroUI v3 data table (`role="grid"`).
pub struct Table {
    key: Option<String>,
    variant: TableVariant,
    label: Option<String>,
    width: Option<f32>,
    full_width: bool,
    columns: Vec<TableColumn>,
    rows: Vec<TableRow>,
    sort: Option<TableSort>,
    on_sort: Option<KeyHandler>,
    selection_mode: SelectionMode,
    selected_keys: HashSet<String>,
    on_selection_change: Option<KeyHandler>,
    on_row_press: Option<KeyHandler>,
    empty_content: Option<El>,
}

impl Table {
    /// Creates an empty [`TableVariant::Primary`] table.
    pub fn new() -> Self {
        Self {
            key: None,
            variant: TableVariant::Primary,
            label: None,
            width: None,
            full_width: false,
            columns: Vec::new(),
            rows: Vec::new(),
            sort: None,
            on_sort: None,
            selection_mode: SelectionMode::None,
            selected_keys: HashSet::new(),
            on_selection_change: None,
            on_row_press: None,
            empty_content: None,
        }
    }

    /// Sets the element key.
    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = nonblank(key);
        self
    }

    /// Selects the outer table styling (`Primary` tray or `Secondary` flat).
    pub fn variant(mut self, variant: TableVariant) -> Self {
        self.variant = variant;
        self
    }

    /// Sets the accessible grid name (`aria-label`).
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = nonblank(label);
        self
    }

    /// Fixes the table width in logical points.
    pub fn w(mut self, width: f32) -> Self {
        self.width = Some(if width.is_finite() {
            width.max(0.0)
        } else {
            0.0
        });
        self.full_width = false;
        self
    }

    /// Stretches the table to fill its parent's width.
    pub fn w_full(mut self) -> Self {
        self.full_width = true;
        self.width = None;
        self
    }

    /// Appends a [`TableColumn`].
    pub fn column(mut self, column: TableColumn) -> Self {
        self.columns.push(column);
        self
    }

    /// Appends multiple [`TableColumn`] definitions.
    pub fn columns(mut self, columns: impl IntoIterator<Item = TableColumn>) -> Self {
        self.columns.extend(columns);
        self
    }

    /// Appends a [`TableRow`].
    pub fn row(mut self, row: TableRow) -> Self {
        self.rows.push(row);
        self
    }

    /// Appends multiple [`TableRow`] entries.
    pub fn rows(mut self, rows: impl IntoIterator<Item = TableRow>) -> Self {
        self.rows.extend(rows);
        self
    }

    /// Sets the active sort column and direction indicator.
    pub fn sort(mut self, sort: TableSort) -> Self {
        self.sort = Some(sort);
        self
    }

    /// Invoked with the clicked column key when a sortable header is activated.
    pub fn on_sort<S: 'static>(mut self, f: impl Fn(&mut S, &str) + 'static) -> Self {
        self.on_sort = Some(Rc::new(move |s, col_key, _tx| {
            f(s.downcast::<S>(), col_key);
        }));
        self
    }

    /// Configures row selection mode (`None`, `Single`, or `Multiple`).
    pub fn selection_mode(mut self, mode: SelectionMode) -> Self {
        self.selection_mode = mode;
        self
    }

    /// Sets the currently selected row keys.
    pub fn selected_keys(mut self, keys: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.selected_keys = keys.into_iter().map(Into::into).collect();
        self
    }

    /// Invoked with the toggled row key when selection mode is enabled.
    pub fn on_selection_change<S: 'static>(mut self, f: impl Fn(&mut S, &str) + 'static) -> Self {
        self.on_selection_change = Some(Rc::new(move |s, row_key, _tx| {
            f(s.downcast::<S>(), row_key);
        }));
        self
    }

    /// Invoked with the row key when a non-disabled row is pressed.
    pub fn on_row_press<S: 'static>(mut self, f: impl Fn(&mut S, &str) + 'static) -> Self {
        self.on_row_press = Some(Rc::new(move |s, row_key, _tx| {
            f(s.downcast::<S>(), row_key);
        }));
        self
    }

    /// Supplies custom content shown inside the body when there are zero rows.
    pub fn empty_content(mut self, content: El) -> Self {
        self.empty_content = Some(content);
        self
    }

    /// Builds the table element using HeroUI tokens from `k`.
    pub fn build(self, k: &Kit) -> El {
        let tokens = hero_tokens(k);
        let theme = &tokens.theme;
        let radius = theme.layout.capped(theme.layout.radius_2xl());
        let sep_color = theme.colors.separator_tertiary().alpha(0.5);
        let selected_bg = soft_bg_for_role(theme, Color::Accent);
        let hover_bg = theme.colors.default.color.alpha(0.5);
        let row_count = self.rows.len();

        let mut header_row = row().key("header").w_full().role("row");
        if self.variant == TableVariant::Secondary {
            header_row = header_row
                .fill(theme.colors.surface_secondary)
                .radius(radius);
        }

        for (col_idx, column) in self.columns.iter().enumerate() {
            let h_align = column.header_align.unwrap_or(TableAlign::Start);
            let mut cell = h_align.apply(
                row()
                    .key(format!("col-{}", column.key))
                    .role("columnheader")
                    .column_index(col_idx)
                    .items_center()
                    .gap(4.0)
                    .px(16.0)
                    .py(9.0),
            );
            cell = match column.width {
                Some(w) => cell.w(w),
                None => cell.grow(1.0).shrink().min_w(0.0),
            };
            cell = cell.child(
                text(column.label.clone())
                    .font(TextStyle::new(12.0, 500.0).lh(16.0))
                    .color(theme.colors.muted),
            );
            if let Some(sort) = &self.sort
                && sort.column == column.key
            {
                let chevron = match sort.direction {
                    TableSortDirection::Ascending => IconName::ChevronUp,
                    TableSortDirection::Descending => IconName::ChevronDown,
                };
                cell = cell.child(
                    icon(chevron.to_rune_icon(), 12.0)
                        .color(theme.colors.muted)
                        .a11y_hidden(),
                );
            }
            if column.sortable
                && let Some(on_sort) = &self.on_sort
            {
                let handler = Rc::clone(on_sort);
                let col_key = column.key.clone();
                cell = cell
                    .focusable(true)
                    .press_on_return()
                    .cursor(theme.layout.cursor_interactive)
                    .on_press(TxHandler::from_erased(move |s, tx| {
                        handler(s, &col_key, tx);
                    }));
            }
            header_row = header_row.child(cell);
        }

        let mut body = col().key("body").w_full();
        if self.variant == TableVariant::Primary {
            body = body
                .radius(radius)
                .fill(theme.colors.surface.background)
                .clip_rounded(radius);
            if !theme.layout.surface_shadow.is_empty() {
                body = apply_shadows(
                    body,
                    &theme.layout.surface_shadow,
                    theme.colors.surface.background,
                );
            } else {
                body = body.border(theme.layout.border_width, theme.colors.border);
            }
        }

        if self.rows.is_empty() {
            let empty = self.empty_content.unwrap_or_else(|| {
                text("No rows")
                    .font(TextStyle::new(14.0, 400.0).lh(20.0))
                    .color(theme.colors.muted)
            });
            body = body.child(row().key("empty").w_full().py(24.0).center().child(empty));
        } else {
            let last_idx = self.rows.len() - 1;
            let selectable = self.selection_mode != SelectionMode::None;

            for (row_idx, table_row) in self.rows.into_iter().enumerate() {
                let is_selected = selectable && self.selected_keys.contains(&table_row.key);
                let interactive = !table_row.disabled
                    && ((selectable && self.on_selection_change.is_some())
                        || self.on_row_press.is_some());

                let mut r = row()
                    .key(format!("row-{}", table_row.key))
                    .w_full()
                    .min_h(44.0)
                    .role("row")
                    .row_index(row_idx)
                    .items_center();
                if let Some(tv) = table_row.text_value {
                    r = r.label(tv);
                }
                if is_selected {
                    r = r.fill(selected_bg).a11y_selected(true);
                } else if self.variant == TableVariant::Primary {
                    r = r.fill(theme.colors.surface.background);
                }
                if row_idx < last_idx {
                    r = r.border_sides([0.0, 0.0, 1.0, 0.0], sep_color);
                }
                if table_row.disabled {
                    r = r.disabled(true).layer_opacity(0.5);
                } else if interactive {
                    let sel_cb = selectable
                        .then_some(self.on_selection_change.as_ref())
                        .flatten()
                        .cloned();
                    let press_cb = self.on_row_press.clone();
                    let row_key = table_row.key.clone();
                    r = r
                        .focusable(true)
                        .press_on_return()
                        .cursor(theme.layout.cursor_interactive)
                        .hover_fill(hover_bg)
                        .on_press(TxHandler::from_erased(move |mut s, tx| {
                            if let Some(cb) = &sel_cb {
                                cb(s.reborrow(), &row_key, tx);
                            }
                            if let Some(cb) = &press_cb {
                                cb(s.reborrow(), &row_key, tx);
                            }
                        }));
                }

                for (col_idx, cell_val) in table_row.cells.into_iter().enumerate() {
                    let col_meta = self.columns.get(col_idx);
                    let align = col_meta.map_or(TableAlign::Start, |c| c.align);
                    let mut c = align.apply(
                        row()
                            .role("gridcell")
                            .column_index(col_idx)
                            .items_center()
                            .px(16.0)
                            .py(10.0),
                    );
                    c = match col_meta.and_then(|m| m.width) {
                        Some(w) => c.w(w),
                        None => c.grow(1.0).shrink().min_w(0.0),
                    };
                    c = match cell_val {
                        TableCell::Text(s) => c.child(
                            text(s)
                                .font(TextStyle::new(14.0, 400.0).lh(20.0))
                                .color(theme.colors.foreground),
                        ),
                        TableCell::Element(el) => c.child(el),
                    };
                    r = r.child(c);
                }
                body = body.child(r);
            }
        }

        let mut root = col()
            .role("grid")
            .row_count(row_count)
            .column_count(self.columns.len());
        if let Some(key) = self.key {
            root = root.key(key);
        }
        if let Some(label) = self.label {
            root = root.label(label);
        }
        if let Some(w) = self.width {
            root = root.w(w);
        } else if self.full_width {
            root = root.w_full();
        }
        if self.variant == TableVariant::Primary {
            root = root
                .radius(radius)
                .fill(theme.colors.surface_secondary)
                .px(4.0)
                .pb(4.0);
        }
        root.child(header_row).child(body)
    }
}

impl Default for Table {
    fn default() -> Self {
        Self::new()
    }
}
