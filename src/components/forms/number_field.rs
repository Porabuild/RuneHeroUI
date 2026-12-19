//! HeroUI v3 `NumberField` wrapping `rune_kit::NumberField` with HeroUI
//! `FieldVariant`, `Size`, invalid styling, and flanked `− | value | +` stepper
//! buttons inside a single field shell (`number_field.rs:925-932`).

use std::ops::RangeInclusive;
use std::rc::Rc;

use crate::core::{FieldVariant, Size};
use crate::theme::IconName;
use rune::{El, KeyEvent, StateAccess, Tx, TxHandler, el, icon, row};
use rune_kit::{Kit, State};

pub use rune_kit::NumberFieldState;

use crate::components::common::{control_height, hero_tokens, nonblank};
use crate::components::forms::{apply_field_surface, field_text_style, themed_field_kit};

type NumStepLens = Rc<dyn Fn(StateAccess<'_>, f64, Option<f64>, Option<f64>, Option<u8>, &mut Tx)>;
type NumChangeCb = Rc<dyn Fn(StateAccess<'_>, Option<f64>, &mut Tx)>;

struct StepperCtx {
    key: &'static str,
    label: &'static str,
    glyph: IconName,
    height: f32,
    disabled: bool,
    step_delta: f64,
    min: Option<f64>,
    max: Option<f64>,
    decimals: Option<u8>,
    current: Option<f64>,
    step_lens: Option<NumStepLens>,
    on_change_cbs: Vec<NumChangeCb>,
    on_commit_cbs: Vec<NumChangeCb>,
}

fn clamp_and_round(v: f64, min: Option<f64>, max: Option<f64>, decimals: Option<u8>) -> f64 {
    let mut next = v;
    if let Some(lo) = min {
        next = next.max(lo);
    }
    if let Some(hi) = max {
        next = next.min(hi);
    }
    if let Some(dec) = decimals {
        let factor = 10_f64.powi(i32::from(dec));
        next = (next * factor).round() / factor;
    }
    next
}

/// A numeric spinbutton input wrapping [`rune_kit::NumberField`] with HeroUI
/// [`FieldVariant`], [`Size`], invalid border/ring, and flanked `− | value | +`
/// stepper buttons.
pub struct NumberField {
    key: Option<String>,
    variant: FieldVariant,
    size: Size,
    value_snapshot: Option<f64>,
    min: Option<f64>,
    max: Option<f64>,
    step: f64,
    decimals: Option<u8>,
    is_invalid: bool,
    is_disabled: bool,
    is_read_only: bool,
    show_stepper: bool,
    width: Option<Option<f32>>,
    visual_state: State,
    inner: rune_kit::NumberField,
    step_lens: Option<NumStepLens>,
    on_change_cbs: Vec<NumChangeCb>,
    on_commit_cbs: Vec<NumChangeCb>,
}

impl NumberField {
    /// Creates a number field displaying `state`.
    pub fn new(state: &NumberFieldState) -> Self {
        Self {
            key: None,
            variant: FieldVariant::Primary,
            size: Size::Md,
            value_snapshot: state.value(),
            min: None,
            max: None,
            step: 1.0,
            decimals: None,
            is_invalid: false,
            is_disabled: false,
            is_read_only: false,
            show_stepper: true,
            width: Some(None),
            visual_state: State::Rest,
            inner: rune_kit::NumberField::new(state).stepper(false),
            step_lens: None,
            on_change_cbs: Vec::new(),
            on_commit_cbs: Vec::new(),
        }
    }

    /// Sets an explicit element key on the outer field container (blank keys are ignored).
    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = nonblank(key);
        self
    }

    /// Sets the field emphasis variant (`Primary` or `Secondary`).
    pub fn variant(mut self, variant: FieldVariant) -> Self {
        self.variant = variant;
        self
    }

    /// Sets the HeroUI size scale (`Sm`, `Md`, or `Lg`).
    pub fn size(mut self, size: Size) -> Self {
        self.size = size;
        self
    }

    /// Sets the inclusive minimum value.
    pub fn min(mut self, min: f64) -> Self {
        self.min = Some(min);
        self.inner = self.inner.min(min);
        self
    }

    /// Sets the inclusive maximum value.
    pub fn max(mut self, max: f64) -> Self {
        self.max = Some(max);
        self.inner = self.inner.max(max);
        self
    }

    /// Sets both inclusive minimum and maximum bounds.
    pub fn range(mut self, range: RangeInclusive<f64>) -> Self {
        self.min = Some(*range.start());
        self.max = Some(*range.end());
        self.inner = self.inner.range(range);
        self
    }

    /// Sets the increment step for arrows and stepper buttons (default `1.0`).
    pub fn step(mut self, step: f64) -> Self {
        self.step = step;
        self.inner = self.inner.step(step);
        self
    }

    /// Sets the increment used by `PageUp`/`PageDown`.
    pub fn page_step(mut self, step: f64) -> Self {
        self.inner = self.inner.page_step(step);
        self
    }

    /// Limits fractional precision to `decimals` digits (`0` for integers).
    pub fn decimals(mut self, decimals: u8) -> Self {
        self.decimals = Some(decimals);
        self.inner = self.inner.decimals(decimals);
        self
    }

    /// Restricts input to whole numbers.
    pub fn integer(mut self) -> Self {
        self.decimals = Some(0);
        self.inner = self.inner.integer();
        self
    }

    /// Controls whether clearing the field produces `None` (default `true`).
    pub fn allow_empty(mut self, allow: bool) -> Self {
        self.inner = self.inner.allow_empty(allow);
        self
    }

    /// Sets a muted prefix displayed before the digits (for example `"$"`).
    pub fn prefix(mut self, prefix: impl Into<String>) -> Self {
        self.inner = self.inner.prefix(prefix);
        self
    }

    /// Sets a muted unit suffix displayed after the digits (for example `"px"`).
    pub fn suffix(mut self, suffix: impl Into<String>) -> Self {
        self.inner = self.inner.suffix(suffix);
        self
    }

    /// Shows or hides the flanked `−` / `+` stepper buttons (shown by default).
    pub fn stepper(mut self, show: bool) -> Self {
        self.show_stepper = show;
        self
    }

    /// Sets the placeholder text shown when empty.
    pub fn placeholder(mut self, placeholder: impl Into<String>) -> Self {
        self.inner = self.inner.placeholder(placeholder);
        self
    }

    /// Sets the accessible name (not drawn; wrap in [`crate::components::forms::Field`] for a visible label).
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.inner = self.inner.label(label);
        self
    }

    /// Sets the accessible description (not drawn).
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.inner = self.inner.description(description);
        self
    }

    /// Marks the number field invalid (`aria-invalid` and danger ring).
    pub fn is_invalid(mut self, invalid: bool) -> Self {
        self.is_invalid = invalid;
        self.inner = self.inner.invalid(invalid);
        self
    }

    /// Disables the number field, dimming it and dropping handlers.
    pub fn is_disabled(mut self, disabled: bool) -> Self {
        self.is_disabled = disabled;
        if disabled {
            self.visual_state = State::Disabled;
        } else if self.visual_state == State::Disabled {
            self.visual_state = State::Rest;
        }
        self
    }

    /// Alias for [`Self::is_disabled`].
    pub fn disabled(self, disabled: bool) -> Self {
        self.is_disabled(disabled)
    }

    /// Makes the number field read-only (`aria-readonly`).
    pub fn is_read_only(mut self, read_only: bool) -> Self {
        self.is_read_only = read_only;
        self.inner = self.inner.read_only(read_only);
        self
    }

    /// Marks the number field required (`aria-required`).
    pub fn is_required(mut self, required: bool) -> Self {
        self.inner = self.inner.required(required);
        self
    }

    /// Sets an explicit width in points, or `None` to fill the parent width (default).
    pub fn width(mut self, width: Option<f32>) -> Self {
        self.width = Some(width);
        self
    }

    /// Forces a visual state (`State::Rest` uses live interaction).
    pub fn state(mut self, state: State) -> Self {
        self.visual_state = state;
        self
    }

    /// Connects the mutable [`NumberFieldState`] lens in application state.
    pub fn on_edit<S: 'static>(
        mut self,
        f: impl for<'a> Fn(&'a mut S) -> &'a mut NumberFieldState + 'static,
    ) -> Self {
        let lens = Rc::new(f);
        let lens_inner = Rc::clone(&lens);
        self.inner = self.inner.on_edit(move |s: &mut S| lens_inner(s));
        let step_lens = Rc::clone(&lens);
        self.step_lens = Some(Rc::new(move |s, delta, min, max, decimals, _tx| {
            if let Some(app) = s.cast::<S>() {
                let nf = step_lens(app);
                let base = nf.value().or(min).unwrap_or(0.0);
                let next = clamp_and_round(base + delta, min, max, decimals);
                nf.set_value(Some(next));
            }
        }));
        self
    }

    /// Fallible version of [`Self::on_edit`].
    pub fn on_edit_opt<S: 'static>(
        mut self,
        f: impl for<'a> Fn(&'a mut S) -> Option<&'a mut NumberFieldState> + 'static,
    ) -> Self {
        let lens = Rc::new(f);
        let lens_inner = Rc::clone(&lens);
        self.inner = self.inner.on_edit_opt(move |s: &mut S| lens_inner(s));
        let step_lens = Rc::clone(&lens);
        self.step_lens = Some(Rc::new(move |s, delta, min, max, decimals, _tx| {
            if let Some(app) = s.cast::<S>()
                && let Some(nf) = step_lens(app)
            {
                let base = nf.value().or(min).unwrap_or(0.0);
                let next = clamp_and_round(base + delta, min, max, decimals);
                nf.set_value(Some(next));
            }
        }));
        self
    }

    /// Called whenever the accepted numeric value changes.
    pub fn on_change<S: 'static>(mut self, f: impl Fn(&mut S, Option<f64>) + 'static) -> Self {
        let cb = Rc::new(f);
        let cb_inner = Rc::clone(&cb);
        self.inner = self.inner.on_change(move |s: &mut S, v| cb_inner(s, v));
        self.on_change_cbs.push(Rc::new(move |s, v, _tx| {
            if let Some(app) = s.cast::<S>() {
                cb(app, v);
            }
        }));
        self
    }

    /// [`Self::on_change`] with access to [`Tx`].
    pub fn on_change_tx<S: 'static>(
        mut self,
        f: impl Fn(&mut S, Option<f64>, &mut Tx) + 'static,
    ) -> Self {
        let cb = Rc::new(f);
        let cb_inner = Rc::clone(&cb);
        self.inner = self
            .inner
            .on_change_tx(move |s: &mut S, v, tx| cb_inner(s, v, tx));
        self.on_change_cbs.push(Rc::new(move |s, v, tx| {
            if let Some(app) = s.cast::<S>() {
                cb(app, v, tx);
            }
        }));
        self
    }

    /// Called when the user commits a value via Enter, blur, or stepping.
    pub fn on_commit<S: 'static>(mut self, f: impl Fn(&mut S, Option<f64>) + 'static) -> Self {
        let cb = Rc::new(f);
        let cb_inner = Rc::clone(&cb);
        self.inner = self.inner.on_commit(move |s: &mut S, v| cb_inner(s, v));
        self.on_commit_cbs.push(Rc::new(move |s, v, _tx| {
            if let Some(app) = s.cast::<S>() {
                cb(app, v);
            }
        }));
        self
    }

    /// Called on in-window focus gain (`true`) and loss (`false`).
    pub fn on_focus_change<S: 'static>(
        mut self,
        f: impl Fn(&mut S, bool, &mut Tx) + 'static,
    ) -> Self {
        self.inner = self.inner.on_focus_change(f);
        self
    }

    /// Intercepts key events on the inner editor.
    pub fn on_key<S: 'static>(
        mut self,
        f: impl Fn(&mut S, &KeyEvent, &mut Tx) -> bool + 'static,
    ) -> Self {
        self.inner = self.inner.on_key(f);
        self
    }

    fn build_stepper_button(ctx: StepperCtx, k: &Kit) -> El {
        let tokens = hero_tokens(k);
        let theme = &tokens.theme;
        let icon_ink = if ctx.disabled {
            theme.colors.muted
        } else {
            theme.colors.foreground
        };
        let mut btn = row()
            .key(ctx.key)
            .role("button")
            .label(ctx.label)
            .size(40.0, ctx.height)
            .center()
            .focusable(!ctx.disabled)
            .disabled(ctx.disabled)
            .child(
                icon(ctx.glyph.to_rune_icon(), 16.0)
                    .color(icon_ink)
                    .a11y_hidden(),
            );
        if !ctx.disabled {
            btn = k.interactive_with(
                btn.hit().cursor(theme.layout.cursor_interactive),
                theme.colors.default.color,
                theme.colors.default.hover(),
            );
            if ctx.step_lens.is_some()
                || !ctx.on_change_cbs.is_empty()
                || !ctx.on_commit_cbs.is_empty()
            {
                let step_delta = ctx.step_delta;
                btn = btn.on_press(TxHandler::from_erased(move |mut s, tx| {
                    if let Some(lens) = &ctx.step_lens {
                        lens(s.reborrow(), step_delta, ctx.min, ctx.max, ctx.decimals, tx);
                    }
                    let base = ctx.current.or(ctx.min).unwrap_or(0.0);
                    let next = Some(clamp_and_round(
                        base + step_delta,
                        ctx.min,
                        ctx.max,
                        ctx.decimals,
                    ));
                    for cb in &ctx.on_change_cbs {
                        cb(s.reborrow(), next, tx);
                    }
                    for cb in &ctx.on_commit_cbs {
                        cb(s.reborrow(), next, tx);
                    }
                }));
            }
        }
        btn
    }

    /// Builds the number field element using HeroUI tokens from `k`.
    pub fn build(self, k: &Kit) -> El {
        let tokens = hero_tokens(k);
        let theme = &tokens.theme;
        let disabled = self.is_disabled || self.visual_state == State::Disabled;
        let mut themed = themed_field_kit(k, self.variant, self.size, self.is_invalid);
        let style = field_text_style(&themed, self.size);
        let height = control_height(self.size);
        let radius = theme.layout.capped(theme.layout.field_radius);

        if !self.show_stepper {
            let mut field = self
                .inner
                .text_style(style)
                .stepper(false)
                .width(self.width.flatten())
                .state(if disabled {
                    State::Disabled
                } else {
                    self.visual_state
                });
            if self.size == Size::Lg {
                field = field.large();
            }
            let mut out = field.build(&themed);
            if let Some(key) = self.key {
                out = out.key(key);
            }
            if self.is_invalid {
                out = out.invalid(true);
            }
            return out;
        }

        // Flanked `− | value | +` layout matching HeroUI v3 `number_field.rs:925-932`.
        themed.c.icon_muted = theme.colors.foreground;
        themed.c.icon_faint = theme.colors.muted;
        let mut field = self
            .inner
            .text_style(style)
            .plain()
            .stepper(false)
            .width(None)
            .state(if disabled {
                State::Disabled
            } else {
                self.visual_state
            });
        if self.size == Size::Lg {
            field = field.large();
        }
        let mut input_el = field.build(&themed).grow(1.0).shrink().min_w(0.0);
        if let Some(key) = self.key.clone() {
            input_el = input_el.key(key);
        }

        let dec_disabled = disabled
            || self.is_read_only
            || self
                .min
                .is_some_and(|lo| self.value_snapshot.is_some_and(|v| v <= lo + 1e-9));
        let inc_disabled = disabled
            || self.is_read_only
            || self
                .max
                .is_some_and(|hi| self.value_snapshot.is_some_and(|v| v >= hi - 1e-9));
        let dec_btn = Self::build_stepper_button(
            StepperCtx {
                key: "decrement",
                label: "Decrease",
                glyph: IconName::Minus,
                height,
                disabled: dec_disabled,
                step_delta: -self.step,
                min: self.min,
                max: self.max,
                decimals: self.decimals,
                current: self.value_snapshot,
                step_lens: self.step_lens.clone(),
                on_change_cbs: self.on_change_cbs.clone(),
                on_commit_cbs: self.on_commit_cbs.clone(),
            },
            k,
        );
        let inc_btn = Self::build_stepper_button(
            StepperCtx {
                key: "increment",
                label: "Increase",
                glyph: IconName::Plus,
                height,
                disabled: inc_disabled,
                step_delta: self.step,
                min: self.min,
                max: self.max,
                decimals: self.decimals,
                current: self.value_snapshot,
                step_lens: self.step_lens,
                on_change_cbs: self.on_change_cbs,
                on_commit_cbs: self.on_commit_cbs,
            },
            k,
        );
        let divider = |key: &'static str| {
            el().key(key)
                .w(theme.layout.border_width)
                .h_full()
                .fill(theme.colors.separator)
                .a11y_hidden()
        };

        let inner = row()
            .w_full()
            .h(height)
            .center_y()
            .clip_rounded(radius)
            .child(dec_btn)
            .child(divider("sep-left"))
            .child(input_el)
            .child(divider("sep-right"))
            .child(inc_btn);

        let shell = match self.width.flatten() {
            Some(w) => row().w(w).h(height).child(inner),
            None => row().w_full().h(height).child(inner),
        };
        let mut out = apply_field_surface(
            k,
            shell,
            self.variant,
            radius,
            self.is_invalid,
            false,
            if disabled {
                State::Disabled
            } else {
                self.visual_state
            },
        );
        if self.is_invalid {
            out = out.invalid(true);
        }
        out
    }
}
