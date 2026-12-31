use crate::{Split, dom::*, split};
use wasm_bindgen::prelude::*;

fn bill() -> Split {
    let checked = el("round")
        .unchecked_into::<web_sys::HtmlInputElement>()
        .checked();
    split(
        num("total"),
        num("people"),
        num("tip"),
        num("extra"),
        checked,
    )
}

fn render() {
    let s = bill();
    text("each", vnd(s.each));
    let mut detail = format!(
        "Tổng phải trả: {} · {} người · tip {}",
        vnd(s.total),
        s.people,
        vnd(s.tip)
    );
    if s.extra > 0. {
        detail.push_str(&format!(" · phụ phí {}", vnd(s.extra)));
    }
    text("detail", detail);
}

#[wasm_bindgen(start)]
pub fn start() {
    on("app", "input", |_| render());
    on("round", "change", |_| render());
    on("btn-copy", "click", |_| {
        let s = bill();
        copy(format!(
            "Tổng bill: {} chia {} người → mỗi người {}",
            vnd(s.total),
            s.people,
            vnd(s.each)
        ));
    });
    render();
}
