use wasm_bindgen::prelude::*;
use web_sys::{Event, HtmlElement};

pub fn window() -> web_sys::Window {
    web_sys::window().unwrap_throw()
}

pub fn el(id: &str) -> HtmlElement {
    window()
        .document()
        .unwrap_throw()
        .get_element_by_id(id)
        .unwrap_or_else(|| wasm_bindgen::throw_str(&format!("Thiếu phần tử #{id}")))
        .unchecked_into()
}

pub fn value(id: &str) -> String {
    field_value(&el(id))
}

pub fn field_value(field: &web_sys::Element) -> String {
    if let Some(input) = field.dyn_ref::<web_sys::HtmlInputElement>() {
        input.value()
    } else if let Some(select) = field.dyn_ref::<web_sys::HtmlSelectElement>() {
        select.value()
    } else {
        field
            .unchecked_ref::<web_sys::HtmlTextAreaElement>()
            .value()
    }
}

pub fn num(id: &str) -> f64 {
    value(id)
        .parse::<f64>()
        .ok()
        .filter(|n| n.is_finite())
        .unwrap_or_default()
}

pub fn text(id: &str, content: impl AsRef<str>) {
    el(id).set_text_content(Some(content.as_ref()));
}

/// One listener per control, kept for the page's lifetime. Dynamic rows use delegation.
pub fn on(id: &str, event: &str, handler: impl FnMut(Event) + 'static) {
    let callback = Closure::<dyn FnMut(Event)>::new(handler);
    el(id)
        .add_event_listener_with_callback(event, callback.as_ref().unchecked_ref())
        .unwrap_throw();
    callback.forget();
}

pub fn vnd(amount: f64) -> String {
    // Math.round rounds halfway values toward +infinity, including losses.
    let rounded = js_sys::Math::round(amount);
    let whole = if rounded == 0.0 { 0.0 } else { rounded };
    let localized = js_sys::Number::from(whole).to_locale_string("vi-VN");
    format!("{}₫", String::from(localized))
}

pub fn toast(message: impl AsRef<str>) {
    let node = el("toast");
    node.set_text_content(Some(message.as_ref()));
    node.set_class_name("toast");
    // Restart the CSS timer when actions happen in quick succession.
    let _ = node.offset_width();
    node.set_class_name("toast show");
}

pub fn copy(message: String) {
    use wasm_bindgen_futures::{JsFuture, spawn_local};
    let clipboard = window().navigator().clipboard();
    const MANUAL: &str = "Không copy tự động được — hãy bôi đen và copy thủ công";
    if clipboard.is_undefined() || clipboard.is_null() {
        toast(MANUAL);
        return;
    }
    let pending = clipboard.write_text(&message);
    spawn_local(async move {
        if JsFuture::from(pending).await.is_ok() {
            toast("Đã copy!");
        } else {
            toast(MANUAL);
        }
    });
}
