//! Phone launch splash and start screen; the drawing is shared by the three Rustina apps.

#[path = "../../../../../shared/start_screen.rs"]
mod screen;

use egui::{Color32, Ui};
use serde_json::json;

use crate::{SlideApp, backstage::Page};
use screen::{Brand, Pick};
pub use screen::{active, dismiss};

const BRAND: Brand = Brand {
    name: crate::BRAND_FULL,
    tagline: "Presentations, on your phone",
    letter: "S",
    top: Color32::from_rgb(0xD1, 0x68, 0x4E),
    bottom: Color32::from_rgb(0x89, 0x2B, 0x14),
    new: "New presentation",
    new_hint: "Start with a blank slide",
};

/// Shows the splash or the start screen; `true` means it covers this frame.
pub fn show(app: &mut SlideApp, ui: &mut Ui) -> bool {
    if !crate::mobile() || !screen::active() {
        return false;
    }
    if screen::splash(ui, &BRAND, crate::now_ms()) {
        return true;
    }
    let dark = app.ui.brightness == crate::Brightness::Dark;
    match screen::start(ui, &BRAND, dark, &app.ui.recent) {
        // The app opens on a blank presentation, which is the new one.
        Some(Pick::New) if app.session.active().is_some_and(|doc| !doc.is_dirty()) => {}
        Some(Pick::New) => drop(app.run("file.new", json!({}))),
        Some(Pick::Open) => app.open_backstage(Page::Open),
        Some(Pick::Settings) => drop(app.run("app.preferences", json!({}))),
        Some(Pick::Recent(path)) => drop(app.open_path(&path)),
        None => {}
    }
    true
}
