//! HeroUI v3 `Form` container routing `ValidationErrors` summaries and
//! handling form submission triggers cleanly.

use crate::core::{Color, ValidationBehavior, ValidationErrors};
use crate::theme::IconName;
use rune::{El, Key, KeyEvent, KeyHandler, LiveRegion, Tx, TxHandler, col, icon, row, text};
use rune_kit::Kit;

use crate::components::common::{
    border_color_for_role, hero_tokens, nonblank, scoped_key, soft_bg_for_role, soft_fg_for_role,
};

/// A HeroUI v3 form layout container that accepts server-side
/// [`ValidationErrors`], optionally renders an assertive validation summary,
/// and invokes [`Self::on_submit`] on unhandled `Enter` / primary+`Enter` keys
/// when submission is allowed.
pub struct Form {
    key: Option<String>,
    gap: f32,
    validation_errors: Option<ValidationErrors>,
    validation_behavior: ValidationBehavior,
    show_error_summary: bool,
    is_disabled: bool,
    children: Vec<El>,
    on_submit: Option<TxHandler>,
}

impl Form {
    /// Creates an empty form container with default `16 pt` vertical spacing.
    pub fn new() -> Self {
        Self {
            key: None,
            gap: 16.0,
            validation_errors: None,
            validation_behavior: ValidationBehavior::Native,
            show_error_summary: true,
            is_disabled: false,
            children: Vec::new(),
            on_submit: None,
        }
    }

    /// Looks up and joins all server validation messages for `field_name` with
    /// a single space, ready to pass to `Field::error_opt` and `Input::is_invalid`.
    pub fn field_error(errors: &ValidationErrors, field_name: &str) -> Option<String> {
        let msgs = errors.get(field_name)?;
        if msgs.is_empty() {
            return None;
        }
        let joined = msgs.iter().map(|m| &m[..]).collect::<Vec<&str>>().join(" ");
        nonblank(joined)
    }

    /// Sets an explicit element key on the form container (blank keys are ignored).
    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = nonblank(key);
        self
    }

    /// Sets the vertical spacing in logical points between form rows (default `16.0`).
    pub fn gap(mut self, gap: f32) -> Self {
        self.gap = gap;
        self
    }

    /// Supplies field-keyed [`ValidationErrors`] for summary rendering and
    /// submit gating under [`ValidationBehavior::Native`].
    pub fn validation_errors(mut self, errors: ValidationErrors) -> Self {
        self.validation_errors = Some(errors);
        self
    }

    /// Sets or clears [`ValidationErrors`] from an `Option`.
    pub fn validation_errors_opt(mut self, errors: Option<ValidationErrors>) -> Self {
        self.validation_errors = errors;
        self
    }

    /// Controls whether invalid [`ValidationErrors`] block keyboard submission
    /// (`Native`, default) or allow submission (`Allow`).
    pub fn validation_behavior(mut self, behavior: ValidationBehavior) -> Self {
        self.validation_behavior = behavior;
        self
    }

    /// Controls whether an assertive error summary callout is rendered when
    /// [`Self::validation_errors`] is non-empty (default `true`).
    pub fn show_error_summary(mut self, show: bool) -> Self {
        self.show_error_summary = show;
        self
    }

    /// Disables keyboard submission for the form.
    pub fn is_disabled(mut self, disabled: bool) -> Self {
        self.is_disabled = disabled;
        self
    }

    /// Appends a child element (typically a [`crate::components::forms::Field`] or action row).
    pub fn child(mut self, child: El) -> Self {
        self.children.push(child);
        self
    }

    /// Appends multiple child elements to the form.
    pub fn children(mut self, children: impl IntoIterator<Item = El>) -> Self {
        self.children.extend(children);
        self
    }

    /// Called when the user submits the form via keyboard (`Enter` or `Cmd/Ctrl+Enter`).
    pub fn on_submit<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.on_submit = Some(TxHandler::new(move |s: &mut S, _tx: &mut Tx| f(s)));
        self
    }

    /// [`Self::on_submit`] with access to [`Tx`].
    pub fn on_submit_tx<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.on_submit = Some(TxHandler::new(f));
        self
    }

    /// Builds the form container element using HeroUI tokens from `k`.
    pub fn build(self, k: &Kit) -> El {
        let tokens = hero_tokens(k);
        let theme = &tokens.theme;
        let base_key = self.key.as_deref().unwrap_or("form");
        let has_errors = self
            .validation_errors
            .as_ref()
            .is_some_and(|e| !e.is_empty());
        let summary_fg = soft_fg_for_role(theme, Color::Danger);

        let mut root = col().role("form").w_full();
        if let Some(key) = &self.key {
            root = root.key(key.clone());
        }
        if has_errors {
            root = root.invalid(true);
        }

        // Keep the error summary and field body inside stable keyed slots so
        // inserting/clearing the banner never shifts unkeyed child identities.
        if self.show_error_summary
            && let Some(errors) = &self.validation_errors
            && !errors.is_empty()
        {
            let mut summary_lines = col().gap(4.0).grow(1.0).shrink().min_w(0.0);
            for (name, messages) in errors.iter() {
                if messages.is_empty() {
                    continue;
                }
                let joined = messages
                    .iter()
                    .map(|m| &m[..])
                    .collect::<Vec<&str>>()
                    .join(" ");
                summary_lines = summary_lines.child(
                    text(format!("{name}: {joined}"))
                        .font(k.ty.small_medium)
                        .color(summary_fg)
                        .wrap(),
                );
            }
            let summary = row()
                .key(scoped_key(base_key, "errors"))
                .role("alert")
                .live_region(LiveRegion::Assertive)
                .w_full()
                .padding(12.0)
                .gap(8.0)
                .items_start()
                .radius(theme.layout.capped(theme.layout.field_radius))
                .fill(soft_bg_for_role(theme, Color::Danger))
                .border_layout()
                .border(
                    theme.layout.border_width,
                    border_color_for_role(theme, Color::Danger),
                )
                .child(
                    icon(IconName::CircleAlert.to_rune_icon(), 16.0)
                        .color(summary_fg)
                        .a11y_hidden(),
                )
                .child(summary_lines);
            root = root.child(
                col()
                    .key(scoped_key(base_key, "summary-slot"))
                    .w_full()
                    .pb(self.gap)
                    .child(summary),
            );
        }

        let fields = col()
            .key(scoped_key(base_key, "fields"))
            .w_full()
            .gap(self.gap)
            .children(self.children);
        root = root.child(fields);

        let blocked = has_errors && self.validation_behavior == ValidationBehavior::Native;
        if !self.is_disabled
            && !blocked
            && let Some(submit) = self.on_submit
        {
            root = root.on_key_handler(KeyHandler::from_erased(move |s, ev: &KeyEvent, tx| {
                if ev.key == Key::Enter {
                    submit.call(s, tx);
                    return true;
                }
                false
            }));
        }

        root
    }
}

impl Default for Form {
    fn default() -> Self {
        Self::new()
    }
}
