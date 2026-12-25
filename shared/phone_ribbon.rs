//! The ribbon's phone parts, shared by the three apps: one button in the window's corner that folds
//! and unfolds it, and a tab strip the finger slides. Nothing else folds the ribbon: tabs that
//! toggled it on a double tap, and a keyboard that did, made it jump under the user's finger.

use std::sync::atomic::{AtomicBool, Ordering::Relaxed};

use egui::{Align2, Color32, FontFamily, FontId, Rect, Sense, Stroke, Ui, pos2, vec2};

static IME_UP: AtomicBool = AtomicBool::new(false);
static HIDE_KEYBOARD: AtomicBool = AtomicBool::new(false);
/// Folded in portrait, and in landscape, where the open ribbon takes a third of the height.
static SHUT: [AtomicBool; 2] = [AtomicBool::new(false), AtomicBool::new(true)];

pub fn set_ime_up(on: bool) {
    IME_UP.store(on, Relaxed);
}

/// True while the soft keyboard is up; bars that only inform then leave their room to the document.
pub fn is_ime_up() -> bool {
    IME_UP.load(Relaxed)
}

/// Whether the ribbon asked for the keyboard's room since the last call; the host then hides it.
pub fn take_hide_keyboard() -> bool {
    HIDE_KEYBOARD.swap(false, Relaxed)
}

/// Whether this window lays its ribbon out for a phone.
pub fn on_phone() -> bool {
    crate::mobile() && !crate::is_tablet_ui()
}

/// Where the row of tools shows, for the host's finger scrolling.
static ROW: std::sync::Mutex<Option<Rect>> = std::sync::Mutex::new(None);

pub fn set_row(row: Option<Rect>) {
    *ROW.lock().unwrap_or_else(|e| e.into_inner()) = row;
}

pub fn row() -> Option<Rect> {
    *ROW.lock().unwrap_or_else(|e| e.into_inner())
}

fn landscape(ui: &Ui) -> bool {
    let size = ui.ctx().viewport_rect().size();
    size.x > size.y
}

fn folded(landscape: bool, ime: bool) -> bool {
    // Landscape has no room for the ribbon and the keyboard together.
    SHUT[usize::from(landscape)].load(Relaxed) || (landscape && ime)
}

fn fold(landscape: bool, ime: bool, shut: bool) {
    if !shut && landscape && ime {
        HIDE_KEYBOARD.store(true, Relaxed);
    }
    SHUT[usize::from(landscape)].store(shut, Relaxed);
}

pub fn is_shut(ui: &Ui) -> bool {
    folded(landscape(ui), is_ime_up())
}

/// The colours of the app that shows the parts.
pub struct Look {
    pub text: Color32,
    pub dim: Color32,
    pub accent: Color32,
}

/// The corner button: a window with its ribbon band, and an arrow the way the band will move.
pub fn toggle_button(ui: &mut Ui, look: &Look) -> egui::Response {
    let shut = is_shut(ui);
    // As tall as the bar gives, so it centres as the bar's own controls do.
    let (r, resp) = ui.allocate_exact_size(vec2(36.0, ui.available_height().clamp(30.0, 38.0)), Sense::click());
    let r = Rect::from_center_size(r.center(), vec2(36.0, 30.0));
    let name = if shut { "Show the ribbon" } else { "Hide the ribbon" };
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, name));
    let p = ui.painter();
    p.rect_filled(r, 8.0, look.accent.gamma_multiply(if resp.is_pointer_button_down_on() { 0.34 } else { 0.16 }));
    let win = Rect::from_center_size(r.center(), vec2(20.0, 17.0));
    let line = Stroke::new(1.6, look.accent);
    p.rect_stroke(win, 3.0, line, egui::StrokeKind::Inside);
    p.line_segment([pos2(win.left(), win.top() + 5.0), pos2(win.right(), win.top() + 5.0)], line);
    let (c, dy) = (pos2(win.center().x, win.top() + 10.5), if shut { 2.0 } else { -2.0 });
    p.line_segment([pos2(c.x - 4.0, c.y - dy), pos2(c.x, c.y + dy)], line);
    p.line_segment([pos2(c.x, c.y + dy), pos2(c.x + 4.0, c.y - dy)], line);
    if resp.clicked() {
        fold(landscape(ui), is_ime_up(), !shut);
        ui.ctx().request_repaint();
    }
    resp
}

/// One row of tabs, every one of them on it, that a finger slides. `tabs` are the labels and whether
/// each stands out (File, and the tabs of the selected object). Returns the tab tapped, which also
/// unfolds the ribbon and never folds it.
pub fn tabs(ui: &mut Ui, look: &Look, tabs: &[(String, bool)], current: usize) -> Option<usize> {
    let mut picked = None;
    let last_id = ui.id().with("phone_ribbon_tab");
    let moved = ui.data_mut(|d| d.get_temp::<usize>(last_id) != Some(current));
    ui.data_mut(|d| d.insert_temp(last_id, current));
    egui::ScrollArea::horizontal()
        .id_salt("phone_ribbon_tabs")
        .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden)
        .auto_shrink([false, true])
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 0.0;
                ui.add_space(6.0);
                for (k, (label, lead)) in tabs.iter().enumerate() {
                    let color = if *lead || k == current { look.accent } else { look.text };
                    let text = ui.painter().layout_no_wrap(label.clone(), FontId::new(14.0, FontFamily::Proportional), color);
                    let (r, resp) = ui.allocate_exact_size(vec2(text.size().x + 24.0, 34.0), Sense::click());
                    resp.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::RadioButton, true, k == current, label));
                    if resp.is_pointer_button_down_on() {
                        ui.painter().rect_filled(r.shrink2(vec2(3.0, 4.0)), 6.0, look.dim.gamma_multiply(0.2));
                    }
                    let width = text.size().x;
                    ui.painter().galley(Align2::CENTER_CENTER.anchor_size(r.center(), text.size()).min, text, color);
                    if k == current {
                        let bar = Rect::from_center_size(pos2(r.center().x, r.bottom() - 2.0), vec2(width, 3.0));
                        ui.painter().rect_filled(bar, 1.5, look.accent);
                        if moved {
                            resp.scroll_to_me(Some(egui::Align::Center));
                        }
                    }
                    if resp.clicked() {
                        picked = Some(k);
                    }
                }
                ui.add_space(6.0);
            });
        });
    if picked.is_some() && is_shut(ui) && !(landscape(ui) && is_ime_up()) {
        fold(landscape(ui), false, false);
    }
    picked
}

#[cfg(test)]
#[test]
fn only_the_button_folds_and_each_orientation_remembers() {
    assert!(!folded(false, false) && !folded(false, true), "the keyboard must not fold a portrait ribbon");
    assert!(folded(true, false));
    fold(true, true, false);
    assert!(take_hide_keyboard() && !take_hide_keyboard(), "opening it there asks for the keyboard's room, once");
    assert!(folded(true, true) && !folded(true, false) && !folded(false, false));
    fold(false, false, true);
    assert!(folded(false, false) && !folded(true, false));
}
