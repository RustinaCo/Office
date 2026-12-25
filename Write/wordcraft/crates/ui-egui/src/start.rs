//! Phone launch splash and start screen; the drawing is shared by the three Rustina apps.

#[path = "../../../../../shared/start_screen.rs"]
mod screen;

use egui::{Color32, Ui};
use serde_json::json;

use crate::WordApp;
use screen::{Brand, Pick};
pub use screen::dismiss;

const BRAND: Brand = Brand {
    name: crate::BRAND_FULL,
    tagline: "Documents, on your phone",
    letter: "W",
    top: Color32::from_rgb(0x5A, 0x7C, 0xB0),
    bottom: Color32::from_rgb(0x1E, 0x3D, 0x6C),
    new: "New document",
    new_hint: "Start with a blank page",
};

/// Shows the splash or the start screen; `true` means it covers this frame.
pub fn show(app: &mut WordApp, ui: &mut Ui) -> bool {
    if !crate::mobile() || !screen::active() {
        return false;
    }
    if screen::splash(ui, &BRAND, crate::now_ms()) {
        return true;
    }
    let page = |app: &mut WordApp, id: &str| drop(app.run("ui.backstage", json!({"value": true, "page": id})));
    match screen::start(ui, &BRAND, ui.style().visuals.dark_mode, &app.ui.recent) {
        Some(Pick::New) => drop(app.run("file.new", json!({}))),
        Some(Pick::Open) => page(app, "open"),
        Some(Pick::Settings) => page(app, "options"),
        Some(Pick::Recent(path)) => drop(app.run("file.open", json!({"path": path}))),
        None => {}
    }
    true
}
