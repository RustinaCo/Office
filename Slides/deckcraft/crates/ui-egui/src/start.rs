//! Mobile launch splash + start screen (new / import / settings + credits).
//!
//! Desktop rendering is untouched: everything here early-outs unless this is
//! an Android build showing its first frames.

use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

use egui::{Align2, Color32, Ui, vec2};
use serde_json::json;

use crate::{BRAND_FULL, mobile, SlideApp};

/// Brand red background for the splash.
pub const BRAND_BG: Color32 = Color32::from_rgb(0xC4, 0x3E, 0x1C);

/// First-paint time (ms bits); `u64::MAX` once the splash is done.
static SPLASH_T0: AtomicU64 = AtomicU64::new(0);
/// The start screen goes away once the user picks a destination.
static START_DONE: AtomicBool = AtomicBool::new(false);

const SPLASH_MS: f64 = 1600.0;

/// Whether the splash covers this frame (first ~1.6 s on phones, or until
/// the first tap). Call at the very top of `ui()`: `true` means "painted,
/// skip everything else".
pub fn splash(ui: &mut egui::Ui) -> bool {
    if !mobile() {
        return false;
    }
    let now = crate::now_ms();
    let t0bits = SPLASH_T0.load(Ordering::Relaxed);
    if t0bits == u64::MAX {
        return false;
    }
    if t0bits == 0 {
        SPLASH_T0.store(now.max(1.0).to_bits(), Ordering::Relaxed);
        ui.ctx().request_repaint();
        return true;
    }
    if now - f64::from_bits(t0bits) >= SPLASH_MS || ui.input(|i| i.pointer.any_pressed()) {
        SPLASH_T0.store(u64::MAX, Ordering::Relaxed);
        return false;
    }
    let r = ui.max_rect();
    ui.painter().rect_filled(r, 0.0, BRAND_BG);
    // Everything scales off the narrow side so nothing runs off a phone screen.
    let unit = r.width().min(r.height());
    let mark = (unit * 0.34).clamp(96.0, 180.0);
    let c = r.center() + vec2(0.0, -unit * 0.10);
    brand_mark(ui.painter(), egui::Rect::from_center_size(c, vec2(mark, mark)));
    ui.painter().text(
        c + vec2(0.0, mark * 0.78),
        Align2::CENTER_CENTER,
        BRAND_FULL,
        egui::FontId::new((unit * 0.062).clamp(18.0, 28.0), egui::FontFamily::Proportional),
        Color32::WHITE,
    );
    // Centred, not right-aligned: the long credit line used to run off the left edge.
    let foot = (unit * 0.030).clamp(10.0, 13.0);
    ui.painter().text(
        egui::pos2(r.center().x, r.bottom() - foot * 3.2),
        Align2::CENTER_BOTTOM,
        "created by sina khanzadeh",
        egui::FontId::new(foot, egui::FontFamily::Proportional),
        Color32::from_white_alpha(200),
    );
    ui.painter().text(
        egui::pos2(r.center().x, r.bottom() - foot * 1.4),
        Align2::CENTER_BOTTOM,
        "Using ArtCraft \u{2014} the ArtCraft team's design system",
        egui::FontId::new(foot * 0.86, egui::FontFamily::Proportional),
        Color32::from_white_alpha(160),
    );
    ui.ctx().request_repaint();
    true
}

/// Whether the start screen replaces the main UI this frame.
pub fn start_active() -> bool {
    mobile() && !START_DONE.load(Ordering::Relaxed)
}

/// Leave the start screen for the main UI.
pub fn dismiss() {
    START_DONE.store(true, Ordering::Relaxed);
}

/// Developer credits, shared by the start screen and About.
pub fn credits(ui: &mut egui::Ui) {
    let t = crate::theme::Tokens::get(ui.ctx());
    ui.label(egui::RichText::new("Developer: Sina Khanzadeh").strong().color(t.text));
    ui.label(egui::RichText::new("Discord · Telegram · Instagram: @programmer_1998").small().color(t.text_dim));
    ui.label(egui::RichText::new("GitHub: @programmer-1998").small().color(t.text_dim));
    ui.label(egui::RichText::new("Email: khanzadeh.1377@gmail.com").small().color(t.text_dim));
    ui.hyperlink_to("sina-khanzadeh.ir", "https://sina-khanzadeh.ir");
}

/// Full-screen launch menu: new presentation, import, settings, recents, credits.
pub fn show_start(app: &mut SlideApp, ui: &mut Ui) {
    let t = crate::theme::Tokens::get(ui.ctx());
    // Drawn straight into the given Ui: the rest of this app lays out with AppShell, and a
    // CentralPanel nested in a child Ui renders nothing.
    ui.painter().rect_filled(ui.max_rect(), 0.0, t.chrome);
    {
        egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
            ui.add_space(48.0);
            ui.vertical_centered(|ui| {
                // `theme::bold` names a family the Android build never registers, which renders as tofu.
                ui.label(egui::RichText::new(BRAND_FULL).font(crate::theme::font(22.0)).strong().color(t.text));
                ui.add_space(4.0);
                ui.label(egui::RichText::new("Presentations, rebuilt in Rust").font(crate::theme::font(14.0)).color(t.text_dim));
            });
            ui.add_space(28.0);
            let w = (ui.available_width() - 64.0).clamp(220.0, 420.0);
            ui.vertical_centered(|ui| {
                if ui.add(egui::Button::new("  New presentation  ").fill(t.card).stroke(egui::Stroke::new(1.0, t.card_border)).min_size(vec2(w, 56.0))).clicked() {
                    let _ = app.run("file.new", json!({}));
                    dismiss();
                }
                ui.add_space(10.0);
                if ui.add(egui::Button::new("  Import / Open…  ").fill(t.card).stroke(egui::Stroke::new(1.0, t.card_border)).min_size(vec2(w, 56.0))).clicked() {
                    app.open_backstage(crate::backstage::Page::Open);
                    dismiss();
                }
                ui.add_space(10.0);
                if ui.add(egui::Button::new("  Settings  ").fill(t.card).stroke(egui::Stroke::new(1.0, t.card_border)).min_size(vec2(w, 56.0))).clicked() {
                    app.open_backstage(crate::backstage::Page::About);
                    dismiss();
                }
            });
            let recent: Vec<String> = app.ui.recent.iter().take(5).cloned().collect();
            if !recent.is_empty() {
                ui.add_space(24.0);
                ui.vertical_centered(|ui| {
                    ui.label(egui::RichText::new("Recent").strong().color(t.text));
                });
                ui.add_space(6.0);
                for path in recent {
                    let short = path.rsplit('/').next().unwrap_or(path.as_str()).to_string();
                    if ui.add(egui::Button::new(short).fill(t.card).stroke(egui::Stroke::new(1.0, t.card_border)).min_size(vec2(w, 48.0))).clicked() {
                        let _ = app.open_path(&path);
                        dismiss();
                    }
                    ui.add_space(4.0);
                }
            }
            ui.add_space(32.0);
            ui.vertical_centered(|ui| {
                credits(ui);
            });
            ui.add_space(24.0);
        });
    }
}

/// The Rustina Slides mark: a screen with a play triangle and a stand. Ours, drawn in code — shared
/// by the launch splash, the launcher icon and About.
/// The Rustina Slides mark: the app's colour square with its initial, exactly like the launcher
/// icon. Ours, drawn in code (shared by the launch splash and About).
/// The Rustina Slides mark: the app's colour square with its initial, exactly like the launcher
/// icon. Ours, drawn in code (shared by the launch splash and About).
fn brand_mark(p: &egui::Painter, r: egui::Rect) {
    let tinted = Color32::from_rgb(0xCD, 0x5D, 0x40);
    let letter = Color32::from_rgb(0xFF, 0xFF, 0xFF);
    p.rect_filled(r, egui::CornerRadius::ZERO, tinted);
    p.text(
        r.center(),
        Align2::CENTER_CENTER,
        "S",
        egui::FontId::new(r.width() * 0.62, egui::FontFamily::Proportional),
        letter,
    );
}
