//! Validated workspace sign-up form showcasing HeroUI v3 form controls and overlays.
//!
//! `cargo run --example form` opens the window;
//! `-- --list-scenes` lists `error`, `filled`, and `submitted`.

use rune::{AppSpec, Cx, El, ScrollSpec, TextEdit, col, row, spacer};
use rune_heroui::{
    Alert, AlertStatus, Button, Card, CardContent, CardDescription, CardFooter, CardHeader,
    CardTitle, Checkbox, Color, Field, Form, Heading, IconName, Input, InputGroup, Select,
    SelectOption, Size, Switch, Text, TextColor, TextSize, ValidationBehavior, ValidationErrors,
    Variant, root, theme,
};

const PLANS: [(&str, &str, &str); 3] = [
    ("starter", "Starter", "For personal projects and prototypes"),
    ("team", "Team", "Shared design tokens and review workflows"),
    (
        "enterprise",
        "Enterprise",
        "SSO, audit logs, and dedicated SLA",
    ),
];

#[derive(Default)]
struct State {
    name: TextEdit,
    email: TextEdit,
    workspace: TextEdit,
    plan: Option<String>,
    plan_open: bool,
    terms: bool,
    updates: bool,
    errors: Option<ValidationErrors>,
    submitted: bool,
    banner_dismissed: bool,
}

impl State {
    fn clear_field_error(&mut self, field: &str) {
        self.submitted = false;
        let Some(existing) = self.errors.take() else {
            return;
        };
        let mut next = ValidationErrors::new();
        for (name, messages) in existing.iter() {
            if name.as_ref() != field {
                next = next.set_many(name.clone(), messages.iter().cloned());
            }
        }
        if !next.is_empty() {
            self.errors = Some(next);
        }
    }

    fn fill_sample(&mut self) {
        self.name = TextEdit::new("Ada Lovelace");
        self.email = TextEdit::new("ada@rune.dev");
        self.workspace = TextEdit::new("analytical-engine");
        self.plan = Some("team".to_owned());
        self.plan_open = false;
        self.terms = true;
        self.updates = true;
        self.errors = None;
        self.submitted = false;
        self.banner_dismissed = false;
    }

    fn submit(&mut self) {
        let mut errs = ValidationErrors::new();
        if self.name.text.trim().is_empty() {
            errs = errs.set("name", "Enter your full name.");
        }
        let email = self.email.text.trim();
        if email.is_empty() || !email.contains('@') || !email.contains('.') {
            errs = errs.set("email", "Enter a valid work email address.");
        }
        let slug = self.workspace.text.trim();
        if slug.is_empty() {
            errs = errs.set("workspace", "Choose a workspace URL slug.");
        } else if !slug.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-') {
            errs = errs.set("workspace", "Use letters, digits, or hyphens only.");
        }
        if self.plan.is_none() {
            errs = errs.set("plan", "Select a workspace plan.");
        }
        if !self.terms {
            errs = errs.set("terms", "Accept the terms of service to continue.");
        }

        self.banner_dismissed = false;
        if errs.is_empty() {
            self.errors = None;
            self.submitted = true;
        } else {
            self.errors = Some(errs);
            self.submitted = false;
        }
    }

    fn reset(&mut self) {
        *self = Self::default();
    }
}

fn error_for(s: &State, field: &str) -> Option<String> {
    s.errors
        .as_ref()
        .and_then(|errs| Form::field_error(errs, field))
}

fn view(s: &State, cx: &mut Cx<State>) -> El {
    let k = theme::kit(cx.system_dark());
    let mut layer = Vec::new();

    let name_err = error_for(s, "name");
    let email_err = error_for(s, "email");
    let workspace_err = error_for(s, "workspace");
    let plan_err = error_for(s, "plan");
    let terms_err = error_for(s, "terms");

    let header = CardHeader::new()
        .gap(4.0)
        .child(
            CardTitle::empty()
                .child(Heading::h4("Create workspace").build(k))
                .build(k),
        )
        .child(
            CardDescription::new("Configure your team workspace and review HeroUI validation.")
                .build(k),
        )
        .build(k);

    let mut content = CardContent::new().gap(14.0);

    if !s.banner_dismissed {
        if let Some(ref errs) = s.errors {
            let count = errs.names().count();
            let desc = if count == 1 {
                "1 field needs attention before continuing.".to_owned()
            } else {
                format!("{count} fields need attention before continuing.")
            };
            content = content.child(
                Alert::new("Please fix the highlighted fields")
                    .key("form-alert")
                    .status(AlertStatus::Danger)
                    .description(desc)
                    .on_dismiss(|s: &mut State| s.banner_dismissed = true)
                    .build(k),
            );
        } else if s.submitted {
            let slug = s.workspace.text.trim();
            let plan = s.plan.as_deref().unwrap_or("starter");
            content = content.child(
                Alert::new("Workspace created")
                    .key("form-alert")
                    .status(AlertStatus::Success)
                    .description(format!(
                        "Provisioned https://{slug}.rune.dev on the {plan} plan."
                    ))
                    .on_dismiss(|s: &mut State| s.banner_dismissed = true)
                    .build(k),
            );
        }
    }

    let name_field = Field::new()
        .key("name-field")
        .label("Full name")
        .is_required(true)
        .error_opt(name_err.as_deref())
        .control(
            Input::new(&s.name)
                .key("name-input")
                .label("Full name")
                .placeholder("Ada Lovelace")
                .leading_icon(IconName::User.to_rune_icon())
                .is_required(true)
                .is_invalid(name_err.is_some())
                .on_edit(|s: &mut State| &mut s.name)
                .on_change(|s: &mut State, _| s.clear_field_error("name"))
                .build(k),
        )
        .build(k);

    let email_field = Field::new()
        .key("email-field")
        .label("Work email")
        .is_required(true)
        .description("Used for workspace invitations and billing receipts.")
        .error_opt(email_err.as_deref())
        .control(
            Input::new(&s.email)
                .key("email-input")
                .label("Work email")
                .placeholder("ada@rune.dev")
                .leading_icon(IconName::Mail.to_rune_icon())
                .is_required(true)
                .is_invalid(email_err.is_some())
                .on_edit(|s: &mut State| &mut s.email)
                .on_change(|s: &mut State, _| s.clear_field_error("email"))
                .build(k),
        )
        .build(k);

    let workspace_field = Field::new()
        .key("workspace-field")
        .label("Workspace URL")
        .is_required(true)
        .error_opt(workspace_err.as_deref())
        .control(
            InputGroup::new(&s.workspace)
                .key("workspace-group")
                .label("Workspace URL")
                .prefix_text("https://")
                .suffix_text(".rune.dev")
                .placeholder("my-team")
                .is_required(true)
                .is_invalid(workspace_err.is_some())
                .on_edit(|s: &mut State| &mut s.workspace)
                .on_change(|s: &mut State, _| s.clear_field_error("workspace"))
                .build(k),
        )
        .build(k);

    let plan_select = Select::new("plan")
        .label("Plan")
        .placeholder("Choose a plan")
        .description("You can upgrade or downgrade anytime.")
        .options(
            PLANS
                .iter()
                .map(|&(val, label, desc)| SelectOption::new(val, label).description(desc)),
        )
        .selected(s.plan.as_deref())
        .open(s.plan_open)
        .full_width(true)
        .is_required(true)
        .invalid(plan_err.is_some())
        .error_message(plan_err.unwrap_or_default())
        .on_toggle(|s: &mut State| s.plan_open = !s.plan_open)
        .on_close(|s: &mut State| s.plan_open = false)
        .on_select(|s: &mut State, val| {
            s.plan = Some(val.to_owned());
            s.clear_field_error("plan");
        })
        .build(k, &mut layer);

    let terms_control = Checkbox::new(s.terms)
        .key("terms-cb")
        .label("I agree to the terms of service")
        .color(Color::Accent)
        .is_invalid(terms_err.is_some())
        .wrap()
        .on_change(|s: &mut State, next| {
            s.terms = next;
            s.clear_field_error("terms");
        })
        .build(k);

    let terms_field = Field::new()
        .key("terms-field")
        .error_opt(terms_err.as_deref())
        .control(terms_control)
        .build(k);

    let updates_switch = Switch::new(s.updates)
        .key("updates-sw")
        .label("Product updates")
        .description("Receive release notes for RuneHeroUI.")
        .color(Color::Success)
        .on_change(|s: &mut State, next| s.updates = next)
        .build(k);

    let form = Form::new()
        .key("signup-form")
        .gap(14.0)
        .validation_errors_opt(s.errors.clone())
        .validation_behavior(ValidationBehavior::Allow)
        .show_error_summary(false)
        .on_submit(State::submit)
        .child(name_field)
        .child(email_field)
        .child(workspace_field)
        .child(plan_select)
        .child(terms_field)
        .child(updates_switch)
        .build(k);

    content = content.child(form);

    let footer = CardFooter::new()
        .gap(10.0)
        .child(
            Text::new("Press Enter or submit to validate.")
                .size(TextSize::Xs)
                .color(TextColor::Muted)
                .build(k),
        )
        .child(spacer())
        .child(
            Button::new("Reset")
                .key("reset-btn")
                .variant(Variant::Secondary)
                .size(Size::Md)
                .leading_icon(IconName::RotateCcw)
                .on_press(State::reset)
                .build(k),
        )
        .child(
            Button::new("Create workspace")
                .key("submit-btn")
                .variant(Variant::Primary)
                .size(Size::Md)
                .leading_icon(IconName::Send)
                .on_press(State::submit)
                .build(k),
        )
        .build(k);

    let card = Card::new()
        .key("form-card")
        .w_full()
        .padding(24.0)
        .gap(18.0)
        .header(header)
        .content(content.build(k))
        .footer(footer)
        .build(k);

    let scroller = col()
        .w_full()
        .h_full()
        .min_h(0.0)
        .scroll(ScrollSpec {
            stick_bottom: false,
        })
        .items_center()
        .padding(24.0)
        .fill(k.c.page)
        .child(row().w_full().max_w(520.0).child(card));

    root(scroller, layer)
}

fn main() {
    rune::run(AppSpec::<State> {
        scenes: &[
            ("error", State::submit),
            ("filled", State::fill_sample),
            ("submitted", |s| {
                s.fill_sample();
                s.submit();
            }),
        ],
        ..AppSpec::new("Form — RuneHeroUI", (580.0, 760.0), State::default, view)
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use rune::{Env, Key, KeyEvent, Mods, Runtime};

    fn settle<S: 'static>(rt: &mut Runtime<S>) {
        rt.frame(0.0);
        rt.settle_all();
        rt.frame(1.0 / 60.0);
    }

    fn click_key<S: 'static>(rt: &mut Runtime<S>, key: &str) {
        let (x, y) = rt
            .find(key)
            .unwrap_or_else(|| panic!("element `{key}` not found"));
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        settle(rt);
    }

    fn type_text<S: 'static>(rt: &mut Runtime<S>, text: &str) {
        for ch in text.chars() {
            rt.key(KeyEvent {
                key: Key::Text(ch.to_string()),
                mods: Mods::default(),
            });
            rt.frame(1.0 / 60.0);
        }
    }

    #[test]
    fn submitting_empty_displays_validation_errors_and_danger_alert() {
        let mut rt = Runtime::new(State::default(), view, (580.0, 760.0), Env::new(false, 1.0));
        settle(&mut rt);

        click_key(&mut rt, "submit-btn");
        assert!(!rt.state.submitted);
        let errs = rt.state.errors.as_ref().expect("validation errors set");
        assert!(errs.get("name").is_some());
        assert!(errs.get("email").is_some());
        assert!(errs.get("workspace").is_some());
        assert!(errs.get("plan").is_some());
        assert!(errs.get("terms").is_some());

        let alert = rt
            .elements()
            .into_iter()
            .find(|e| e.key.as_deref() == Some("form-alert"))
            .expect("danger alert rendered");
        assert_eq!(alert.role, "alert");
    }

    #[test]
    fn select_opens_and_picks_an_option() {
        let mut rt = Runtime::new(State::default(), view, (580.0, 760.0), Env::new(false, 1.0));
        settle(&mut rt);

        click_key(&mut rt, "plan-field");
        assert!(rt.state.plan_open);
        let listbox = rt
            .elements()
            .into_iter()
            .find(|e| e.key.as_deref() == Some("plan-content"))
            .expect("select listbox mounted");
        assert_eq!(listbox.role, "listbox");

        click_key(&mut rt, "plan-option-team");
        assert_eq!(rt.state.plan.as_deref(), Some("team"));
        assert!(!rt.state.plan_open);
    }

    fn click_input<S: 'static>(rt: &mut Runtime<S>, parent_key: &str) {
        let el = rt
            .elements()
            .into_iter()
            .find(|e| e.key.as_deref() == Some("input") && e.path.contains(parent_key))
            .unwrap_or_else(|| panic!("inner input under `{parent_key}` not found"));
        let x = el.rect[0] + el.rect[2] * 0.5;
        let y = el.rect[1] + el.rect[3] * 0.5;
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        settle(rt);
    }

    #[test]
    fn valid_submission_succeeds_and_reset_clears_state() {
        let mut rt = Runtime::new(State::default(), view, (580.0, 760.0), Env::new(false, 1.0));
        settle(&mut rt);

        click_input(&mut rt, "name-input");
        type_text(&mut rt, "Grace Hopper");
        assert_eq!(rt.state.name.text, "Grace Hopper");

        click_input(&mut rt, "email-input");
        type_text(&mut rt, "grace@rune.dev");
        assert_eq!(rt.state.email.text, "grace@rune.dev");

        click_input(&mut rt, "workspace-group");
        type_text(&mut rt, "compiler-lab");
        assert_eq!(rt.state.workspace.text, "compiler-lab");

        click_key(&mut rt, "plan-field");
        click_key(&mut rt, "plan-option-enterprise");
        assert_eq!(rt.state.plan.as_deref(), Some("enterprise"));

        click_key(&mut rt, "terms-cb");
        assert!(rt.state.terms);
        click_key(&mut rt, "updates-sw");
        assert!(rt.state.updates);

        click_key(&mut rt, "submit-btn");
        assert!(
            rt.state.submitted,
            "expected valid submit, got errors: {:?}",
            rt.state.errors
        );
        assert!(rt.state.errors.is_none());
        assert!(rt.find("form-alert").is_some());

        click_key(&mut rt, "reset-btn");
        assert!(!rt.state.submitted);
        assert!(rt.state.name.text.is_empty());
        assert!(rt.state.plan.is_none());
        assert!(!rt.state.terms);
    }
}
