//! HeroGPUI pixel-parity tile scenes for the 16 form and selection components.

use rune::{El, TextEdit, col, row, text};
use rune_heroui::components::common::hero_tokens;
use rune_heroui::{
    Button, Checkbox, CheckboxGroup, CheckboxItem, Color, Description, Field, FieldError, Fieldset,
    FieldsetActions, FieldsetFieldGroup, FieldsetLegend, Form, Input, InputGroup, InputOtp, Label,
    Link, ListBox, ListBoxItem, Meter, NumberField, NumberFieldState, ProgressBar, Prominence,
    RadioGroup, RadioItem, SearchField, SelectionMode, Size, Slider, Surface, Switch, TextArea,
    Variant,
};
use rune_kit::Kit;

use crate::state::GalleryState;

/// Renders a bare, centered HeroUI v3 form tile matching HeroGPUI's
/// `.shots/<slug>-tile-{v3|dark-v3}.png` reference.
pub fn render(
    slug: &str,
    s: &GalleryState,
    k: &Kit,
    dark: bool,
    layer: &mut Vec<El>,
) -> Option<El> {
    let _ = (s, dark, layer);
    let el = match slug {
        "checkbox" => col()
            .gap(10.0)
            .items_start()
            .child(
                Checkbox::new(true)
                    .key("tile-cb-1")
                    .label("Accept the terms")
                    .build(k),
            )
            .child(
                Checkbox::new(false)
                    .key("tile-cb-2")
                    .label("Subscribe to updates")
                    .build(k),
            ),
        "checkboxgroup" => CheckboxGroup::new()
            .key("tile-cbg")
            .label("Notifications")
            .item(
                CheckboxItem::new("Email", false)
                    .key("tile-cbg-email")
                    .description("Product news and offers"),
            )
            .item(CheckboxItem::new("SMS", false).key("tile-cbg-sms"))
            .item(
                CheckboxItem::new("Push", false)
                    .key("tile-cbg-push")
                    .is_disabled(true),
            )
            .build(k),
        "fieldset" => {
            let street = TextEdit::new("");
            let city = TextEdit::new("");
            col().w(256.0).child(
                Fieldset::new()
                    .key("tile-fieldset")
                    .label("Shipping address")
                    .child(FieldsetLegend::new("Shipping address").build(k))
                    .child(
                        FieldsetFieldGroup::new()
                            .child(
                                Field::new()
                                    .key("tile-fs-street-field")
                                    .label("Street")
                                    .control(
                                        Input::new(&street)
                                            .key("tile-fs-street")
                                            .placeholder("221B Baker Street")
                                            .build(k),
                                    )
                                    .build(k),
                            )
                            .child(
                                Field::new()
                                    .key("tile-fs-city-field")
                                    .label("City")
                                    .control(
                                        Input::new(&city)
                                            .key("tile-fs-city")
                                            .placeholder("London")
                                            .build(k),
                                    )
                                    .build(k),
                            )
                            .build(k),
                    )
                    .child(
                        FieldsetActions::new()
                            .child(
                                Button::new("Cancel")
                                    .key("tile-fs-cancel")
                                    .variant(Variant::Tertiary)
                                    .build(k),
                            )
                            .child(
                                Button::new("Save")
                                    .key("tile-fs-save")
                                    .variant(Variant::Primary)
                                    .build(k),
                            )
                            .build(k),
                    )
                    .build(k),
            )
        }
        "searchfield" => {
            let empty = TextEdit::new("");
            let tokens = hero_tokens(k);
            col()
                .w(256.0)
                .gap(16.0)
                .items_start()
                .child(
                    SearchField::new(&empty)
                        .key("tile-searchfield")
                        .label("Search docs")
                        .placeholder("Search components")
                        .build(k),
                )
                .child(
                    text("Type to search")
                        .font(k.ty.ui)
                        .color(tokens.theme.colors.foreground),
                )
        }
        "form" => {
            let empty_name = TextEdit::new("");
            let empty_email = TextEdit::new("");
            let tokens = hero_tokens(k);
            col()
                .w(155.0)
                .gap(20.0)
                .items_start()
                .child(
                    Form::new()
                        .key("tile-form")
                        .gap(16.0)
                        .child(
                            Field::new()
                                .key("tile-form-name-field")
                                .label("Name")
                                .is_required(true)
                                .control(
                                    Input::new(&empty_name)
                                        .key("tile-form-name")
                                        .placeholder("Ada Lovelace")
                                        .build(k),
                                )
                                .build(k),
                        )
                        .child(
                            Field::new()
                                .key("tile-form-email-field")
                                .label("Email")
                                .description("We reply within a day.")
                                .control(
                                    Input::new(&empty_email)
                                        .key("tile-form-email")
                                        .placeholder("ada@example.com")
                                        .build(k),
                                )
                                .build(k),
                        )
                        .child(
                            row()
                                .gap(8.0)
                                .center_y()
                                .child(
                                    Button::new("Submit")
                                        .key("tile-form-submit")
                                        .variant(Variant::Primary)
                                        .build(k),
                                )
                                .child(
                                    Button::new("Reset")
                                        .key("tile-form-reset")
                                        .variant(Variant::Tertiary)
                                        .build(k),
                                ),
                        )
                        .build(k),
                )
                .child(
                    text("Nothing submitted yet")
                        .font(k.ty.ui)
                        .color(tokens.theme.colors.foreground),
                )
        }
        "input" => {
            let empty = TextEdit::new("");
            col().w(256.0).child(
                Field::new()
                    .key("tile-input-field")
                    .label("Name")
                    .control(
                        Input::new(&empty)
                            .key("tile-input")
                            .placeholder("Enter your name")
                            .build(k),
                    )
                    .build(k),
            )
        }
        "inputgroup" => {
            let site = TextEdit::new("porabuild.com");
            col().w(256.0).child(
                Field::new()
                    .key("tile-inputgroup-field")
                    .label("Website")
                    .control(
                        InputGroup::new(&site)
                            .key("tile-inputgroup")
                            .label("Website")
                            .prefix_text("https://")
                            .build(k),
                    )
                    .build(k),
            )
        }
        "inputotp" => {
            let tokens = hero_tokens(k);
            let muted = tokens.theme.colors.muted;
            col()
                .gap(12.0)
                .items_start()
                .child(
                    col()
                        .gap(10.0)
                        .items_start()
                        .child(Label::new("Verify account").build(k))
                        .child(
                            text("We've sent a code to a****@gmail.com")
                                .font(k.ty.small)
                                .color(muted),
                        ),
                )
                .child(
                    row()
                        .center_y()
                        .child(
                            InputOtp::new("tile-otp-a", 3, "")
                                .label("Verify account digits 1 to 3")
                                .hide_label(true)
                                .build(k),
                        )
                        .child(
                            row()
                                .w(22.0)
                                .center()
                                .child(text("-").font(k.ty.ui).color(muted)),
                        )
                        .child(
                            InputOtp::new("tile-otp-b", 3, "")
                                .label("Verify account digits 4 to 6")
                                .hide_label(true)
                                .build(k),
                        ),
                )
                .child(
                    row()
                        .gap(5.0)
                        .px(4.0)
                        .center_y()
                        .child(text("Didn't receive a code?").font(k.ty.small).color(muted))
                        .child(Link::new("Resend").size(Size::Sm).build(k)),
                )
        }
        "label-messages" => col()
            .gap(10.0)
            .items_start()
            .child(Label::new("Email").build(k))
            .child(Description::new("We will never share your address.").build(k))
            .child(FieldError::new("Enter a valid email address.").build(k)),
        "listbox" => Surface::new()
            .variant(Prominence::Default)
            .padding(6.0)
            .elevated(true)
            .bordered(1.0)
            .w(224.0)
            .child(
                ListBox::new("tile-listbox")
                    .label("Folders")
                    .selection_mode(SelectionMode::Single)
                    .selected_keys(["inbox"])
                    .item(ListBoxItem::new("inbox", "Inbox"))
                    .item(ListBoxItem::new("sent", "Sent"))
                    .item(ListBoxItem::new("drafts", "Drafts"))
                    .build(k),
            )
            .build(k),
        "meter" => col().w(256.0).child(
            Meter::new(60.0)
                .key("tile-meter")
                .label("Disk usage")
                .color(Color::Accent)
                .show_value_label(true)
                .build(k),
        ),
        "numberfield" => {
            let num = NumberFieldState::new(Some(1024.0));
            col().w(256.0).child(
                Field::new()
                    .key("tile-numberfield-field")
                    .label("Width")
                    .control(
                        NumberField::new(&num)
                            .key("tile-numberfield")
                            .label("Width")
                            .stepper(true)
                            .build(k),
                    )
                    .build(k),
            )
        }
        "progressbar" => col().w(256.0).child(
            ProgressBar::new(65.0)
                .key("tile-progressbar")
                .label("Uploading")
                .color(Color::Accent)
                .show_value_label(true)
                .build(k),
        ),
        "radiogroup" => RadioGroup::new()
            .key("tile-rg")
            .label("Plan selection")
            .description("Choose the plan that suits you best")
            .item(
                RadioItem::new("Free", true)
                    .key("tile-rg-free")
                    .description("Includes 100 messages per month"),
            )
            .item(
                RadioItem::new("Pro", false)
                    .key("tile-rg-pro")
                    .description("Includes 200 messages per month"),
            )
            .item(RadioItem::new("Enterprise", false).key("tile-rg-ent"))
            .build(k),
        "slider" => col().w(320.0).child(
            Slider::new("tile-slider", 30.0)
                .range(0.0..=100.0)
                .step(1.0)
                .label("Volume")
                .show_output(true)
                .color(Color::Accent)
                .build(k),
        ),
        "switch" => col()
            .gap(16.0)
            .items_start()
            .child(
                Switch::new(true)
                    .key("tile-sw-1")
                    .label("Enable notifications")
                    .build(k),
            )
            .child(
                Switch::new(false)
                    .key("tile-sw-2")
                    .label("Share usage data")
                    .build(k),
            ),
        "textarea" => {
            let empty = TextEdit::new("");
            col().w(384.0).child(
                TextArea::new(&empty)
                    .key("tile-textarea")
                    .placeholder("Share a quick project update...")
                    .rows(6)
                    .build(k),
            )
        }
        "textfield" => {
            let empty = TextEdit::new("");
            col().w(256.0).child(
                Field::new()
                    .key("tile-textfield-field")
                    .label("Full name")
                    .description("As it appears on your ID.")
                    .control(
                        Input::new(&empty)
                            .key("tile-textfield")
                            .placeholder("Ada Lovelace")
                            .build(k),
                    )
                    .build(k),
            )
        }
        _ => return None,
    };
    Some(el)
}
