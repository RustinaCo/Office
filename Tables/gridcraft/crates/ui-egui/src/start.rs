//! Phone launch splash and start screen; the drawing is shared by the three Rustina apps.

#[path = "../../../../../shared/start_screen.rs"]
mod screen;

use egui::{Color32, Ui};
use serde_json::json;

use crate::{SheetApp, backstage::Page};
use screen::{Brand, Pick};
pub use screen::{active, dismiss};

const BRAND: Brand = Brand {
    name: crate::BRAND_FULL,
    tagline: "Spreadsheets, on your phone",
    letter: "T",
    top: Color32::from_rgb(0x50, 0x97, 0x67),
    bottom: Color32::from_rgb(0x15, 0x55, 0x2A),
    new: "New workbook",
    new_hint: "Start with an empty sheet",
};

/// Shows the splash or the start screen; `true` means it covers this frame.
pub fn show(app: &mut SheetApp, ui: &mut Ui) -> bool {
    if !crate::mobile() || !screen::active() {
        return false;
    }
    if screen::splash(ui, &BRAND, crate::now_ms()) {
        return true;
    }
    match screen::start(ui, &BRAND, app.ui.dark, &app.ui.recent) {
        Some(Pick::New) => app.run_or_alert("file.new", json!({})),
        Some(Pick::Open) => app.open_backstage(Page::Open),
        Some(Pick::Settings) => app.open_backstage(Page::Options),
        Some(Pick::Recent(path)) => app.open_path(&path),
        None => {}
    }
    true
}
