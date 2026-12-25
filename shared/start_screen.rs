//! The launch splash and start screen the three Rustina phone apps share (each app's `start.rs`
//! includes this file). It only draws and reports what was tapped; the app acts on it.

use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

use egui::{Align2, Color32, CornerRadius, FontFamily, FontId, Mesh, Painter, Rect, Sense, Shape, Stroke, Ui, pos2, vec2};

/// What makes a screen one app's: the launcher icon's colours and initial, and its words.
pub struct Brand {
    pub name: &'static str,
    pub tagline: &'static str,
    pub letter: &'static str,
    pub top: Color32,
    pub bottom: Color32,
    pub new: &'static str,
    pub new_hint: &'static str,
}

pub enum Pick {
    New,
    Open,
    Settings,
    Recent(String),
}

/// First-paint time (ms bits); `u64::MAX` once the splash is over.
static SPLASH_T0: AtomicU64 = AtomicU64::new(0);
static DONE: AtomicBool = AtomicBool::new(false);
const SPLASH_MS: f64 = 1300.0;

/// Leaves the splash and the start screen: a file is open, or the user picked where to go.
pub fn dismiss() {
    SPLASH_T0.store(u64::MAX, Ordering::Relaxed);
    DONE.store(true, Ordering::Relaxed);
}

pub fn active() -> bool {
    !DONE.load(Ordering::Relaxed)
}

fn font(size: f32) -> FontId {
    FontId::new(size, FontFamily::Proportional)
}

fn gradient(p: &Painter, r: Rect, top: Color32, bottom: Color32) {
    let mut mesh = Mesh::default();
    for (pos, color) in [(r.left_top(), top), (r.right_top(), top), (r.right_bottom(), bottom), (r.left_bottom(), bottom)] {
        mesh.colored_vertex(pos, color);
    }
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(0, 2, 3);
    p.add(Shape::mesh(mesh));
}

/// The launcher icon's mark on the brand gradient: a glassy rounded square with the initial.
fn mark(p: &Painter, c: egui::Pos2, side: f32, letter: &str, alpha: f32) {
    let r = Rect::from_center_size(c, vec2(side, side));
    let radius = CornerRadius::same((side * 0.27) as u8);
    let white = |a: f32| Color32::from_white_alpha((a * alpha * 255.0) as u8);
    p.rect_filled(r, radius, white(0.16));
    p.rect_stroke(r, radius, Stroke::new(1.0, white(0.45)), egui::StrokeKind::Inside);
    p.text(c, Align2::CENTER_CENTER, letter, font(side * 0.58), white(1.0));
}

/// Paints the splash while it lasts; `true` means it covers this frame.
pub fn splash(ui: &Ui, brand: &Brand, now_ms: f64) -> bool {
    let bits = SPLASH_T0.load(Ordering::Relaxed);
    if bits == u64::MAX {
        return false;
    }
    let t0 = if bits == 0 { now_ms.max(1.0) } else { f64::from_bits(bits) };
    if bits == 0 {
        SPLASH_T0.store(t0.to_bits(), Ordering::Relaxed);
    }
    let t = ((now_ms - t0) / SPLASH_MS) as f32;
    if t >= 1.0 || ui.input(|i| i.pointer.any_pressed()) {
        SPLASH_T0.store(u64::MAX, Ordering::Relaxed);
        ui.ctx().request_repaint();
        return false;
    }
    // Settles in the first third: the mark grows the last tenth while everything fades in.
    let ease = 1.0 - (1.0 - (t * 3.0).min(1.0)).powi(3);
    let (p, r) = (ui.painter(), ui.max_rect());
    gradient(p, r, brand.top, brand.bottom);
    let unit = r.width().min(r.height());
    let side = (unit * 0.32).clamp(88.0, 160.0);
    let c = r.center() - vec2(0.0, unit * 0.12);
    let white = |a: f32| Color32::from_white_alpha((a * ease * 255.0) as u8);
    mark(p, c, side * (0.9 + 0.1 * ease), brand.letter, ease);
    p.text(c + vec2(0.0, side * 0.82), Align2::CENTER_CENTER, brand.name, font((unit * 0.075).clamp(20.0, 30.0)), white(1.0));
    p.text(pos2(r.center().x, r.bottom() - 40.0), Align2::CENTER_BOTTOM, "Created by Sina Khanzadeh", font(13.0), white(0.9));
    p.text(pos2(r.center().x, r.bottom() - 22.0), Align2::CENTER_BOTTOM, "Powered by the ArtCraft engine", font(10.5), white(0.65));
    ui.ctx().request_repaint();
    true
}

struct Look {
    page: Color32,
    card: Color32,
    line: Color32,
    text: Color32,
    dim: Color32,
}

impl Look {
    fn new(dark: bool) -> Self {
        let g = Color32::from_gray;
        if dark {
            Look { page: g(24), card: g(38), line: g(58), text: g(240), dim: g(165) }
        } else {
            Look { page: g(246), card: g(255), line: g(222), text: g(32), dim: g(100) }
        }
    }
}

/// One tappable card: a tinted tile with a drawn glyph, a title and a hint, each cut to the room it has.
fn card(ui: &mut Ui, look: &Look, tint: Color32, size: egui::Vec2, title: &str, hint: &str, glyph: impl FnOnce(&Painter, Rect, Color32)) -> bool {
    let (r, resp) = ui.allocate_exact_size(size, Sense::click());
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, title));
    let p = ui.painter();
    let held = resp.is_pointer_button_down_on();
    p.rect_filled(r, 14.0, if held { look.line } else { look.card });
    p.rect_stroke(r, 14.0, Stroke::new(1.0, look.line), egui::StrokeKind::Inside);
    let small = size.x < 170.0;
    let (hint, side) = if small { ("", 30.0) } else { (hint, 36.0) };
    let tile = Rect::from_center_size(pos2(r.left() + side / 2.0 + if small { 10.0 } else { 14.0 }, r.center().y), vec2(side, side));
    p.rect_filled(tile, 10.0, tint);
    glyph(p, tile.shrink(side * 0.28), Color32::WHITE);
    let line = |text: &str, size: f32, color: Color32| {
        let mut job = egui::text::LayoutJob::simple_singleline(text.to_owned(), font(size), color);
        job.wrap = egui::text::TextWrapping::truncate_at_width(r.right() - 6.0 - tile.right() - 10.0);
        p.layout_job(job)
    };
    let (x, mid) = (tile.right() + 10.0, r.center().y);
    let title = line(title, 15.0, look.text);
    if hint.is_empty() {
        p.galley(pos2(x, mid - title.size().y / 2.0), title, look.text);
    } else {
        let hint = line(hint, 11.5, look.dim);
        let top = mid - (title.size().y + hint.size().y + 2.0) / 2.0;
        let below = top + title.size().y + 2.0;
        p.galley(pos2(x, top), title, look.text);
        p.galley(pos2(x, below), hint, look.dim);
    }
    resp.clicked()
}

fn plus(p: &Painter, r: Rect, c: Color32) {
    p.line_segment([r.center_top(), r.center_bottom()], Stroke::new(2.2, c));
    p.line_segment([r.left_center(), r.right_center()], Stroke::new(2.2, c));
}

fn folder(p: &Painter, r: Rect, c: Color32) {
    p.rect_filled(Rect::from_min_max(pos2(r.left(), r.top() + 1.0), pos2(r.center().x, r.top() + 6.0)), 1.5, c);
    p.rect_filled(Rect::from_min_max(pos2(r.left(), r.top() + 4.0), pos2(r.right(), r.bottom() - 1.0)), 2.0, c);
}

fn sliders(p: &Painter, r: Rect, c: Color32) {
    for (k, at) in [(0.12, 0.7), (0.5, 0.3), (0.88, 0.6)] {
        let y = egui::lerp(r.y_range(), k);
        p.line_segment([pos2(r.left(), y), pos2(r.right(), y)], Stroke::new(1.6, c));
        p.circle_filled(pos2(egui::lerp(r.x_range(), at), y), 2.8, c);
    }
}

/// The start screen: brand header, New, Open, Settings, recent files and the credits. In landscape
/// the header stands at the left, so the short height is left to the actions.
pub fn start(ui: &mut Ui, brand: &Brand, dark: bool, recent: &[String]) -> Option<Pick> {
    let look = Look::new(dark);
    let full = ui.max_rect();
    let wide = full.width() > full.height();
    ui.painter().rect_filled(full, 0.0, look.page);
    let (hero, body) = if wide {
        full.split_left_right_at_fraction(0.36)
    } else {
        full.split_top_bottom_at_y(full.top() + (full.height() * 0.27).clamp(130.0, 210.0))
    };
    let p = ui.painter();
    gradient(p, hero, brand.top, brand.bottom);
    let side = (hero.height().min(hero.width()) * 0.38).clamp(52.0, 84.0);
    let c = hero.center() - vec2(0.0, 26.0);
    mark(p, c, side, brand.letter, 1.0);
    p.text(c + vec2(0.0, side / 2.0 + 20.0), Align2::CENTER_CENTER, brand.name, font(21.0), Color32::WHITE);
    p.text(c + vec2(0.0, side / 2.0 + 42.0), Align2::CENTER_CENTER, brand.tagline, font(12.0), Color32::from_white_alpha(210));

    let mut pick = None;
    let mut ui = ui.new_child(egui::UiBuilder::new().max_rect(body.shrink2(vec2(16.0, 0.0))));
    egui::ScrollArea::vertical().auto_shrink([false, false]).show(&mut ui, |ui| {
        ui.spacing_mut().item_spacing = vec2(10.0, 10.0);
        ui.add_space(8.0);
        let w = ui.available_width();
        if card(ui, &look, brand.bottom, vec2(w, 68.0), brand.new, brand.new_hint, plus) {
            pick = Some(Pick::New);
        }
        ui.horizontal(|ui| {
            let half = vec2((w - 10.0) / 2.0, 60.0);
            if card(ui, &look, brand.top, half, "Open", "From your phone", folder) {
                pick = Some(Pick::Open);
            }
            if card(ui, &look, look.dim, half, "Settings", "Look, language", sliders) {
                pick = Some(Pick::Settings);
            }
        });
        if !recent.is_empty() {
            ui.add_space(4.0);
            ui.label(egui::RichText::new("Recent").font(font(13.0)).color(look.dim));
        }
        for path in recent.iter().take(8) {
            let path_ref = std::path::Path::new(path);
            let name = path_ref.file_stem().unwrap_or_default().to_string_lossy();
            let kind = path_ref.extension().unwrap_or_default().to_string_lossy().to_uppercase();
            let row = card(ui, &look, brand.top, vec2(w, 54.0), &name, &kind, |p, r, c| {
                p.text(r.center(), Align2::CENTER_CENTER, brand.letter, font(17.0), c);
            });
            if row {
                pick = Some(Pick::Recent(path.clone()));
            }
        }
        ui.add_space(12.0);
        ui.vertical_centered(|ui| {
            ui.spacing_mut().item_spacing.y = 3.0;
            credits(ui, look.text, look.dim);
        });
        ui.add_space(20.0);
    });
    if pick.is_some() {
        dismiss();
    }
    pick
}

/// Developer credits.
pub fn credits(ui: &mut Ui, text: Color32, dim: Color32) {
    ui.label(egui::RichText::new("Sina Khanzadeh").font(font(14.0)).color(text));
    ui.label(egui::RichText::new("Telegram · Instagram · Discord  @programmer_1998").font(font(11.0)).color(dim));
    ui.label(egui::RichText::new("GitHub  @programmer-1998").font(font(11.0)).color(dim));
    ui.hyperlink_to(egui::RichText::new("sina-khanzadeh.ir").font(font(12.0)), "https://sina-khanzadeh.ir");
}
