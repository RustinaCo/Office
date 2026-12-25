//! The window title, Quick Access Toolbar and presentation actions.

use craft::behavior::IconId;
use craft::keymap::CommandRef;
use craft::theme::Variant;
use craft::ui::buttons::{Button, IconButton, ToggleButton};
use craft::ui::contract::{BodyCx, Props as _, Show as _};
use craft::ui::shell::{Title, TitleBar, UnsavedMark};
use serde_json::json;

use crate::SlideApp;
use crate::icons::Icon;

/// Shows the document title and command bars using the host's window frame.
pub fn title_bar(app: &mut SlideApp, ui: &mut egui::Ui, _cx: &mut BodyCx<'_>) {
    let fallback = if cfg!(target_os = "android") { "Rustina Slides" } else { "DeckCraft" };
    let text = app.session.active().map(|doc| doc.title().to_string()).unwrap_or_else(|| fallback.into());
    let dirty = app.session.active().is_some_and(|doc| doc.is_dirty());
    let title = if dirty { Title::unsaved(text).mark(UnsavedMark::Edited) } else { Title::new(text) };
    let dark = app.ui.brightness == crate::state::Brightness::Dark;
    let mut switch_appearance = false;
    let look = super::phone_look(app);
    // The bar under the OS frame still carries the document's title, centred.
    TitleBar::new().title_when_native().show_titled(
        ui,
        title,
        |ui, _| super::qat::bar(app, ui),
        |ui, _| {
            // Keep the appearance control visually quiet while exposing its current state and action to assistive technology.
            let appearance_label = if dark { tl!("Dark appearance, switch to light") } else { tl!("Light appearance, switch to dark") };
            switch_appearance = IconButton::new(IconId::new("contrast")).label(appearance_label).show(ui).clicked();
            ToggleButton::command(CommandRef::with_params("view.pane", json!({"pane": "comments", "toggle": true})))
                .label(tl!("Comments"))
                .icon(Icon::CommentsBubble.id())
                .icon_only()
                .show(ui);
            if crate::is_mobile_narrow(ui) {
                IconButton::command(Icon::ViewShowSmall.id(), "show.fromCurrent")
                    .label(tl!("Present"))
                    .variant(Variant::PRIMARY)
                    .show(ui);
            } else {
                Button::command(CommandRef::new("show.fromCurrent"))
                    .label(tl!("  Present  ").trim())
                    .variant(Variant::PRIMARY)
                    .show(ui);
            }
            IconButton::command(Icon::Search.id(), "app.palette").label(tl!("Search commands")).show(ui);
            if crate::phone_ribbon::on_phone() {
                crate::phone_ribbon::toggle_button(ui, &look);
            }
        },
    );
    if switch_appearance {
        let _ = app.run("view.dark", json!({}));
    }
}

/// Vertical scrollable title rail in phone Landscape: Home, Save, New Slide, Contrast (Theme), Undo, Redo, Comments, Present, Search.
pub fn title_rail(app: &mut SlideApp, ui: &mut egui::Ui) {
    let dark = app.ui.brightness == crate::state::Brightness::Dark;
    let appearance_label = if dark { tl!("Dark appearance, switch to light") } else { tl!("Light appearance, switch to dark") };
    let mut switch_appearance = false;
    let look = super::phone_look(app);
    ui.vertical_centered(|ui| {
        ui.add_space(4.0);
        crate::phone_ribbon::toggle_button(ui, &look);
    });
    egui::ScrollArea::vertical()
        .id_salt("slides_title_rail_scroll")
        .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden)
        .show(ui, |ui| {
            ui.vertical_centered(|ui| {
                ui.add_space(4.0);
                IconButton::command(Icon::Home.id(), "app.home").label(tl!("Home")).show(ui);
                IconButton::command(Icon::Save.id(), "file.save").label(tl!("Save")).show(ui);
                IconButton::command(Icon::NewSlide.id(), "slide.new").label(tl!("New Slide")).show(ui);
                switch_appearance = IconButton::new(IconId::new("contrast")).label(appearance_label).show(ui).clicked();
                IconButton::command(Icon::Undo.id(), "edit.undo").label(tl!("Undo")).show(ui);
                IconButton::command(Icon::Redo.id(), "edit.redo").label(tl!("Redo")).show(ui);
                ToggleButton::command(CommandRef::with_params("view.pane", json!({"pane": "comments", "toggle": true})))
                    .label(tl!("Comments"))
                    .icon(Icon::CommentsBubble.id())
                    .icon_only()
                    .show(ui);
                IconButton::command(Icon::ViewShowSmall.id(), "show.fromCurrent")
                    .label(tl!("Present"))
                    .variant(Variant::PRIMARY)
                    .show(ui);
                IconButton::command(Icon::Search.id(), "app.palette").label(tl!("Search commands")).show(ui);
                ui.add_space(4.0);
            });
        });
    if switch_appearance {
        let _ = app.run("view.dark", json!({}));
    }
}
