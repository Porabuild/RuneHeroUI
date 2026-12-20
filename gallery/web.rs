//! Browser (`wasm32`) entrypoint and same-origin `postMessage` bridge for embedding the gallery.

use wasm_bindgen::JsValue;
use wasm_bindgen::prelude::{Closure, wasm_bindgen};

#[wasm_bindgen(inline_js = r#"
export function readQueryParam(name) {
    return new URLSearchParams(window.location.search).get(name) || "";
}

export function installHostBridge(onUpdate, onThemeDoc, onAccent, onState) {
    window.addEventListener("message", (event) => {
        if (event.origin !== window.location.origin) return;
        const data = event.data;
        if (!data || typeof data !== "object") return;
        if (data.type === "runeheroui:set-theme" && typeof data.dark === "boolean") {
            document.documentElement.dataset.theme = data.dark ? "dark" : "light";
            onUpdate(data.dark ? "dark" : "light", "", "", "", "");
        } else if (data.type === "runeheroui:set-theme-doc") {
            if (typeof data.dark === "boolean") {
                document.documentElement.dataset.theme = data.dark ? "dark" : "light";
            }
            const dark = typeof data.dark === "boolean" ? data.dark : undefined;
            const reset = data.reset === true;
            const num = (v) => (typeof v === "number" && Number.isFinite(v) ? v : undefined);
            const vibrant = typeof data.vibrant === "boolean" ? data.vibrant : undefined;
            onThemeDoc(
                dark,
                reset,
                num(data.l),
                num(data.c),
                num(data.h),
                num(data.radius),
                num(data.borderWidth),
                vibrant,
            );
        } else if (data.type === "runeheroui:set-accent" && typeof data.accent === "string") {
            onAccent(data.accent);
        } else if (data.type === "runeheroui:set-state") {
            onState(
                typeof data.disabled === "boolean" ? data.disabled : undefined,
                typeof data.invalid === "boolean" ? data.invalid : undefined,
                typeof data.pending === "boolean" ? data.pending : undefined,
            );
        } else if (data.type === "runeheroui:set-view") {
            if (data.theme === "dark" || data.theme === "light") {
                document.documentElement.dataset.theme = data.theme;
            }
            onUpdate(
                typeof data.theme === "string" ? data.theme : "",
                typeof data.category === "string" ? data.category : "",
                typeof data.tile === "string" ? data.tile : "",
                typeof data.state === "string" ? data.state : "",
                typeof data.component === "string" ? data.component : "",
            );
        }
    });
    if (window.parent && window.parent !== window) {
        window.parent.postMessage({ type: "runeheroui:ready" }, window.location.origin);
    }
}
"#)]
extern "C" {
    #[wasm_bindgen(js_name = readQueryParam)]
    fn read_query_param(name: &str) -> String;

    #[wasm_bindgen(js_name = installHostBridge)]
    fn install_host_bridge(
        on_update: &JsValue,
        on_theme_doc: &JsValue,
        on_accent: &JsValue,
        on_state: &JsValue,
    );
}

#[wasm_bindgen(start)]
pub fn start() {
    let init_theme = read_query_param("theme");
    let init_category = read_query_param("category");
    let init_tile = read_query_param("tile");
    let init_state = read_query_param("state");
    let init_component = read_query_param("component");
    let init_embed = read_query_param("embed");
    let embedded = init_embed == "1" || init_embed == "true";

    let app = crate::build_app();
    let handle = app.handle();

    if embedded
        || !init_theme.is_empty()
        || !init_category.is_empty()
        || !init_tile.is_empty()
        || !init_state.is_empty()
        || !init_component.is_empty()
    {
        handle.update(move |s, _tx| {
            s.embedded = embedded;
            s.apply_query(
                &init_theme,
                &init_category,
                &init_tile,
                &init_state,
                &init_component,
            );
        });
    }

    let update_handle = handle.clone();
    let on_update = Closure::<dyn FnMut(String, String, String, String, String)>::new(
        move |theme: String,
              category: String,
              tile: String,
              state_slug: String,
              component: String| {
            update_handle.update(move |s, _tx| {
                s.apply_query(&theme, &category, &tile, &state_slug, &component);
            });
        },
    );

    let theme_doc_handle = handle.clone();
    let on_theme_doc = Closure::<
        dyn FnMut(
            Option<bool>,
            bool,
            Option<f32>,
            Option<f32>,
            Option<f32>,
            Option<f32>,
            Option<f32>,
            Option<bool>,
        ),
    >::new(
        move |dark: Option<bool>,
              reset: bool,
              l: Option<f32>,
              c: Option<f32>,
              h: Option<f32>,
              radius: Option<f32>,
              border_width: Option<f32>,
              vibrant: Option<bool>| {
            theme_doc_handle.update(move |s, _tx| {
                s.apply_theme_doc(dark, reset, l, c, h, radius, border_width, vibrant);
            });
        },
    );

    let accent_handle = handle.clone();
    let on_accent = Closure::<dyn FnMut(String)>::new(move |accent: String| {
        accent_handle.update(move |s, _tx| {
            s.apply_accent(&accent);
        });
    });

    let state_handle = handle;
    let on_state = Closure::<dyn FnMut(Option<bool>, Option<bool>, Option<bool>)>::new(
        move |disabled: Option<bool>, invalid: Option<bool>, pending: Option<bool>| {
            state_handle.update(move |s, _tx| {
                s.apply_focused_state(disabled, invalid, pending);
            });
        },
    );

    install_host_bridge(
        on_update.as_ref(),
        on_theme_doc.as_ref(),
        on_accent.as_ref(),
        on_state.as_ref(),
    );
    on_update.forget();
    on_theme_doc.forget();
    on_accent.forget();
    on_state.forget();

    app.run();
}
