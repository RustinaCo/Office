//! Rustina Tables on Android: `gridcraft-engine` + `gridcraft-ui-egui`
//! running on eframe's NativeActivity backend with Android touch, IME,
//! safe-area/keyboard insets, and Storage Access Framework (SAF) support.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
#[cfg(target_os = "android")]
use std::sync::{Mutex, OnceLock};

use gridcraft_engine::Session;
use gridcraft_ui_egui::{Inbox, Services, SheetApp};

#[cfg(target_os = "android")]
mod bridge;
#[cfg(target_os = "android")]
mod fonts;
#[cfg(target_os = "android")]
#[path = "../../../shared/ime_text.rs"]
mod ime_text;
mod insets;
#[cfg(target_os = "android")]
#[path = "../../../shared/seccomp.rs"]
mod seccomp;
#[path = "../../../shared/touch_scroll.rs"]
mod touch_scroll;

/// Global touch zoom for the phone UI, applied via `framework::install_headless`
/// + `SheetApp::before_input`.
#[cfg(target_os = "android")]
const TOUCH_INTERFACE_SCALE: u16 = 135;
#[cfg(target_os = "android")]
const TABLET_INTERFACE_SCALE: u16 = 105;

#[cfg(target_os = "android")]
static INBOX: OnceLock<Inbox> = OnceLock::new();
#[cfg(target_os = "android")]
static LIB_DIR: OnceLock<PathBuf> = OnceLock::new();
#[cfg(target_os = "android")]
static PENDING: Mutex<Option<Pending>> = Mutex::new(None);
#[cfg(target_os = "android")]
static SAF_MAP: OnceLock<Mutex<HashMap<PathBuf, String>>> = OnceLock::new();
#[cfg(target_os = "android")]
static OVERLAY: AtomicBool = AtomicBool::new(false);
/// A hardware keyboard's Enter or Tab is about to leave the cell being typed in.
#[cfg(target_os = "android")]
static NEXT_CELL: AtomicBool = AtomicBool::new(false);
/// The keyboard is typing into a plain text field, not a cell.
#[cfg(target_os = "android")]
static FIELD: AtomicBool = AtomicBool::new(false);
#[cfg(target_os = "android")]
static LAST_MIRROR_TEXT: Mutex<String> = Mutex::new(String::new());

#[cfg(target_os = "android")]
#[derive(Clone, Copy)]
enum LongPressKind {
    WordSelect,
    ContextMenu,
}

#[cfg(target_os = "android")]
static LONG_PRESS: Mutex<Option<(egui::TouchId, egui::Pos2, std::time::Instant, LongPressKind)>> =
    Mutex::new(None);
#[cfg(target_os = "android")]
static PENDING_SYNTHETIC: Mutex<Option<(egui::Pos2, LongPressKind)>> = Mutex::new(None);
#[cfg(target_os = "android")]
const LONG_PRESS_MS: u128 = 500;
#[cfg(target_os = "android")]
const LONG_PRESS_SLOP: f32 = 14.0;

#[cfg(target_os = "android")]
static BARS_DARK: AtomicBool = AtomicBool::new(false);
#[cfg(target_os = "android")]
static BARS_SET: AtomicBool = AtomicBool::new(false);
#[cfg(target_os = "android")]
static FRAMES: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
#[cfg(target_os = "android")]
static LAST_SAVED: Mutex<Option<Vec<u8>>> = Mutex::new(None);

#[cfg(target_os = "android")]
enum Pending {
    /// Library file to copy to the picked URI (`record_saf = true` for Save/SaveAs).
    WriteUri { library: PathBuf, record_saf: bool },
    /// Open picked: handled once bytes arrive.
    Open,
    /// A picture for the dialog that owns the inbox.
    Picture(gridcraft_ui_egui::Inbox),
    /// A font file for the app's own font folder.
    Font,
}

#[cfg(target_os = "android")]
fn saf_map() -> &'static Mutex<HashMap<PathBuf, String>> {
    SAF_MAP.get_or_init(|| {
        let mut map = HashMap::new();
        if let Some(dir) = config_dir()
            && let Ok(bytes) = std::fs::read(dir.join("saf_map.json"))
            && let Ok(parsed) = serde_json::from_slice::<HashMap<String, String>>(&bytes)
        {
            for (k, v) in parsed {
                map.insert(PathBuf::from(k), v);
            }
        }
        Mutex::new(map)
    })
}

#[cfg(target_os = "android")]
fn save_saf_mapping(library: &Path, uri: String) {
    let m = saf_map();
    if let Ok(mut guard) = m.lock() {
        guard.insert(library.to_path_buf(), uri);
        if let Some(dir) = config_dir() {
            std::fs::create_dir_all(&dir).ok();
            let raw: HashMap<String, String> = guard
                .iter()
                .map(|(k, v)| (k.to_string_lossy().into_owned(), v.clone()))
                .collect();
            if let Ok(bytes) = serde_json::to_vec(&raw) {
                let _ = std::fs::write(dir.join("saf_map.json"), bytes);
            }
        }
    }
}

#[cfg(target_os = "android")]
fn saf_uri_for(library: &Path) -> Option<String> {
    saf_map().lock().ok()?.get(library).cloned()
}

#[cfg(target_os = "android")]
fn synced_mtimes() -> &'static Mutex<HashMap<PathBuf, std::time::SystemTime>> {
    static MAP: OnceLock<Mutex<HashMap<PathBuf, std::time::SystemTime>>> = OnceLock::new();
    MAP.get_or_init(|| Mutex::new(HashMap::new()))
}

#[cfg(target_os = "android")]
fn record_mtime(path: &Path) {
    if let Ok(meta) = std::fs::metadata(path)
        && let Ok(t) = meta.modified()
        && let Ok(mut g) = synced_mtimes().lock()
    {
        g.insert(path.to_path_buf(), t);
    }
}

#[cfg(target_os = "android")]
fn config_dir() -> Option<PathBuf> {
    if std::env::var_os("GRIDCRAFT_NO_PREFS").is_some() {
        return None;
    }
    std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config").join("gridcraft"))
}

#[cfg(target_os = "android")]
fn load_prefs(app: &mut SheetApp) -> bool {
    let Some(dir) = config_dir() else {
        return false;
    };
    if let Ok(b) = std::fs::read(dir.join("ui.json"))
        && let Ok(ui) = serde_json::from_slice::<gridcraft_ui_egui::UiState>(&b)
    {
        let saved = serde_json::from_slice(&b)
            .ok()
            .and_then(|v| gridcraft_ui_egui::i18n::saved_language(&v));
        let language = saved.unwrap_or(app.ui.language);
        app.ui = ui;
        app.ui.language = language;
    } else {
        return false;
    }
    if let Ok(b) = std::fs::read(dir.join("prefs.json"))
        && let Ok(p) = serde_json::from_slice(&b)
    {
        app.session.prefs = p;
    }
    true
}

#[cfg(target_os = "android")]
fn save_prefs(app: &SheetApp) {
    let Some(dir) = config_dir() else { return };
    std::fs::create_dir_all(&dir).ok();
    let mut blob = Vec::new();
    if let Ok(b) = serde_json::to_vec(&app.ui) {
        let _ = std::fs::write(dir.join("ui.json"), &b);
        blob.extend_from_slice(&b);
    }
    if let Ok(b) = serde_json::to_vec(&app.session.prefs) {
        let _ = std::fs::write(dir.join("prefs.json"), &b);
        blob.extend_from_slice(&b);
    }
    *LAST_SAVED.lock().unwrap_or_else(|e| e.into_inner()) = Some(blob);
}

fn inbox() -> Inbox {
    #[cfg(target_os = "android")]
    return INBOX.get_or_init(Default::default).clone();
    #[cfg(not(target_os = "android"))]
    return Inbox::default();
}

pub struct GridAndroidApp(SheetApp);

impl GridAndroidApp {
    pub fn new(cc: &eframe::CreationContext) -> Self {
        gridcraft_ui_egui::framework::install_headless(&cc.egui_ctx);
        let mut session = Session::new();
        session.new_workbook();
        #[cfg(target_os = "android")]
        let services = android_services();
        #[cfg(not(target_os = "android"))]
        let services = Services::default();
        let mut app = SheetApp::new(session, services);
        #[cfg(target_os = "android")]
        {
            if !load_prefs(&mut app) {
                if insets::is_tablet() {
                    app.ui.interface_scale = TABLET_INTERFACE_SCALE;
                    app.ui.ribbon_collapsed = false;
                } else {
                    app.ui.interface_scale = TOUCH_INTERFACE_SCALE;
                    // Expanded by default: a collapsed ribbon hides every tool, and on a phone
                    // there is no obvious way back to it.
                    app.ui.ribbon_collapsed = false;
                }
            }
        }
        GridAndroidApp(app)
    }
}

#[cfg(target_os = "android")]
fn android_services() -> Services {
    Services {
        inbox: Some(inbox()),
        open_async: Some(Box::new(|| {
            *PENDING.lock().unwrap_or_else(|e| e.into_inner()) = Some(Pending::Open);
            bridge::launch_open(OPEN_MIMES);
        })),
        pick_picture_async: Some(Box::new(|inbox| {
            *PENDING.lock().unwrap_or_else(|e| e.into_inner()) = Some(Pending::Picture(inbox));
            bridge::launch_open("image/png,image/jpeg");
        })),
        add_font: Some(Box::new(|| {
            *PENDING.lock().unwrap_or_else(|e| e.into_inner()) = Some(Pending::Font);
            bridge::launch_open(fonts::MIMES);
        })),
        pick_save: Some(Box::new(|suggested| android_pick_save(suggested))),
        download: Some(Box::new(|name, bytes| android_download(name, bytes))),
        copy_html: Some(Box::new(|_html: &str, text: &str| {
            bridge::put_text(text);
            Ok(())
        })),
        paste_text: Some(Box::new(|| bridge::get_text())),
        ..Default::default()
    }
}

#[cfg(target_os = "android")]
const OPEN_MIMES: &str = "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet,application/vnd.ms-excel.sheet.macroEnabled.12,application/vnd.ms-excel,application/vnd.oasis.opendocument.spreadsheet,text/csv,text/comma-separated-values,application/csv,text/tab-separated-values,text/plain,application/zip,application/octet-stream";

#[cfg(target_os = "android")]
fn android_pick_save(suggested: &str) -> Option<String> {
    let dir = LIB_DIR.get()?;
    std::fs::create_dir_all(dir).ok()?;
    let path = Path::new(suggested);
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| e.to_ascii_lowercase())
        .unwrap_or_else(|| "xlsx".to_string());
    let stem = path
        .file_stem()
        .and_then(|s| s.to_str())
        .map(sanitize_stem)
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "Book1".to_string());
    let library = unique_path(dir, &stem, &ext);
    bridge::launch_create(mime_for_ext(&ext), &format!("{stem}.{ext}"));
    *PENDING.lock().unwrap_or_else(|e| e.into_inner()) = Some(Pending::WriteUri {
        library: library.clone(),
        record_saf: true,
    });
    Some(library.to_string_lossy().into_owned())
}

#[cfg(target_os = "android")]
fn sanitize_stem(s: &str) -> String {
    s.chars()
        .map(|c| {
            if c.is_alphanumeric() || matches!(c, '-' | '_' | '.' | ' ') {
                c
            } else {
                '_'
            }
        })
        .collect::<String>()
        .trim()
        .to_string()
}

#[cfg(target_os = "android")]
fn android_download(name: &str, bytes: &[u8]) {
    let Some(dir) = LIB_DIR.get() else { return };
    std::fs::create_dir_all(dir).ok();
    let path = Path::new(name);
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| e.to_ascii_lowercase())
        .unwrap_or_else(|| "bin".to_string());
    let stem = path
        .file_stem()
        .and_then(|s| s.to_str())
        .map(sanitize_stem)
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "Book1".to_string());
    let library = unique_path(dir, &stem, &ext);
    if std::fs::write(&library, bytes).is_err() {
        return;
    }
    bridge::launch_create(mime_for_ext(&ext), &format!("{stem}.{ext}"));
    *PENDING.lock().unwrap_or_else(|e| e.into_inner()) = Some(Pending::WriteUri {
        library,
        record_saf: false,
    });
}

#[cfg(target_os = "android")]
fn unique_path(dir: &Path, stem: &str, ext: &str) -> PathBuf {
    let mut candidate = dir.join(format!("{stem}.{ext}"));
    for n in 2..1000 {
        if !candidate.exists() {
            break;
        }
        candidate = dir.join(format!("{stem} ({n}).{ext}"));
    }
    candidate
}

#[cfg(target_os = "android")]
fn mime_for_ext(ext: &str) -> &'static str {
    match ext {
        "pdf" => "application/pdf",
        "csv" => "text/csv",
        "html" | "htm" => "text/html",
        "txt" | "tsv" => "text/plain",
        "xlsx" => "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
        "xlsm" => "application/vnd.ms-excel.sheet.macroEnabled.12",
        "xls" => "application/vnd.ms-excel",
        "ods" => "application/vnd.oasis.opendocument.spreadsheet",
        _ => "application/octet-stream",
    }
}

impl eframe::App for GridAndroidApp {
    fn raw_input_hook(&mut self, ctx: &egui::Context, raw: &mut egui::RawInput) {
        #[cfg(target_os = "android")]
        {
            // Translate Android Back button into Escape so open dialogs/Backstage/edits close naturally.
            for ev in &mut raw.events {
                if let egui::Event::Key { key, .. } = ev
                    && *key == egui::Key::BrowserBack
                {
                    *key = egui::Key::Escape;
                }
            }
            inject_pending_events(raw);
            let next = |e: &egui::Event| matches!(e, egui::Event::Key { key: egui::Key::Enter | egui::Key::Tab, pressed: true, .. });
            if self.0.editor.is_some() && raw.events.iter().any(next) {
                NEXT_CELL.store(true, Ordering::SeqCst);
            }
            let covered = self.0.backstage.is_some();
            let row = gridcraft_ui_egui::phone_ribbon::row();
            let started = !gridcraft_ui_egui::start::active();
            if touch_scroll::feed(raw, |pos| {
                touch_scroll::axis_at(ctx, pos, row, covered).filter(|_| started)
            }) {
                ctx.request_repaint();
            }
            if FIELD.load(Ordering::SeqCst) {
                let mut sent = LAST_MIRROR_TEXT.lock().unwrap_or_else(|e| e.into_inner());
                raw.events.extend(ime_text::events(
                    &mut sent,
                    &bridge::ime_poll(),
                    bridge::ime_take_deletes(),
                ));
            }
        }
        #[cfg(target_os = "android")]
        insets::cover(ctx, raw);
        self.0.before_input(ctx);
        self.0.raw_input_hook(ctx, raw);
        for f in std::mem::take(&mut raw.dropped_files) {
            if let Some(p) = f
                .path()
                .to_str()
                .map(str::to_string)
                .filter(|p| !p.is_empty())
            {
                self.0.open_path(&p);
            }
        }
    }

    fn logic(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.0.logic(ctx);
        self.0.poll_printing(ctx);
        #[cfg(target_os = "android")]
        {
            self.poll_inbound();
            self.sync_saf_on_save();
        }
        if ctx.input(|input| input.viewport().close_requested()) && self.0.printing.busy() {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
        }
        self.0.close_path(ctx);
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        // The ribbon says again where its row is, if it shows at all this pass.
        gridcraft_ui_egui::phone_ribbon::set_row(None);
        self.apply_mobile_chrome(&ctx, ui);
        #[cfg(target_os = "android")]
        {
            let dark = ui.style().visuals.dark_mode;
            if !BARS_SET.load(Ordering::SeqCst) || BARS_DARK.load(Ordering::SeqCst) != dark {
                bridge::style_bars(dark);
                BARS_DARK.store(dark, Ordering::SeqCst);
                BARS_SET.store(true, Ordering::SeqCst);
            }
            let closed = insets::poll(&ctx, OVERLAY.load(Ordering::SeqCst) || FIELD.load(Ordering::SeqCst))
                | gridcraft_ui_egui::phone_ribbon::take_hide_keyboard();
            gridcraft_ui_egui::set_ime_up(insets::current_all().4 > 0.0);
            self.poll_picker();
            self.field_pump(&ctx, closed);
            self.ime_pump(closed);
            self.track_long_press(&ctx);
            let cur = (
                serde_json::to_vec(&self.0.ui).ok(),
                serde_json::to_vec(&self.0.session.prefs).ok(),
            );
            let changed = LAST_SAVED
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .as_ref()
                .is_none_or(|last| {
                    let mut blob = Vec::new();
                    if let Some(b) = &cur.0 {
                        blob.extend_from_slice(b);
                    }
                    if let Some(b) = &cur.1 {
                        blob.extend_from_slice(b);
                    }
                    *last != blob
                });
            if changed {
                save_prefs(&self.0);
            }
        }
        // `SheetApp::ui` already runs the framework dialogs once per frame (app.rs).
        // `egui::Panel` only moves the parent's cursor, but the shell lays out from
        // `ui.max_rect()`, so the app must be handed the safe rect explicitly.
        let safe = self.safe_rect(ui);
        if safe.width() > 1.0 && safe.height() > 1.0 {
            let mut inner = ui.new_child(egui::UiBuilder::new().max_rect(safe));
            self.0.ui(&mut inner);
        } else {
            self.0.ui(ui);
        }
        // The overlay is the one way to the keyboard; what the grid just wrote makes winit raise it too.
        #[cfg(target_os = "android")]
        ctx.output_mut(|o| o.ime = None);
        // Enter on a hardware keyboard reaches the sheet itself; the next cell opens as it does for the phone's.
        #[cfg(target_os = "android")]
        if NEXT_CELL.swap(false, Ordering::SeqCst) && self.0.editor.is_none() && self.0.message.is_none() {
            self.0.begin_edit(None, false);
        }
    }
}

#[cfg(target_os = "android")]
impl GridAndroidApp {
    /// Poll for inbound VIEW / SEND files even when the activity receives a new intent.
    fn poll_inbound(&mut self) {
        if let Some((name, saf_uri, bytes)) = bridge::inbound_share() {
            gridcraft_ui_egui::start::dismiss();
            let Some(dir) = LIB_DIR.get() else { return };
            std::fs::create_dir_all(dir).ok();
            let stem = Path::new(&name)
                .file_stem()
                .and_then(|s| s.to_str())
                .map(sanitize_stem)
                .filter(|s| !s.is_empty())
                .unwrap_or_else(|| "Book1".to_string());
            let ext = Path::new(&name)
                .extension()
                .and_then(|e| e.to_str())
                .unwrap_or("xlsx");
            let library = unique_path(dir, &stem, ext);
            if std::fs::write(&library, &bytes).is_ok() {
                if let Some(uri) = saf_uri {
                    save_saf_mapping(&library, uri);
                }
                record_mtime(&library);
                self.0.open_path(&library.to_string_lossy());
            }
        }
    }

    /// Whenever a workbook backed by a SAF URI has been written to its staging
    /// file (via Save or AutoSave), push the updated bytes back to the SAF URI.
    fn sync_saf_on_save(&mut self) {
        let Some(doc) = self.0.session.active() else {
            return;
        };
        let Some(path_str) = doc.path.as_deref() else {
            return;
        };
        let path = PathBuf::from(path_str);
        let Some(uri) = saf_uri_for(&path) else {
            return;
        };
        let Ok(meta) = std::fs::metadata(&path) else {
            return;
        };
        let Ok(mtime) = meta.modified() else { return };
        let needs_sync = synced_mtimes()
            .lock()
            .ok()
            .is_some_and(|g| g.get(&path) != Some(&mtime));
        if !needs_sync {
            return;
        }
        record_mtime(&path);
        match std::fs::read(&path) {
            Ok(bytes) if bridge::write_uri(&uri, &bytes) => {
                eprintln!("grid-android: synced {} back to SAF URI", path.display());
            }
            _ => {
                self.0.message = Some((
                    "Rustina Tables".into(),
                    "Could not write changes back to the original file location. Use Save As to save a new copy.".into(),
                ));
            }
        }
    }

    /// Long-press: when typing inside a cell editor -> selects word (double click);
    /// when browsing cells/headers/objects/tabs -> opens context menu (secondary click).
    fn track_long_press(&self, ctx: &egui::Context) {
        let editing = self.0.editor.is_some() && ctx.memory(|m| m.focused().is_some());
        let kind = if editing {
            LongPressKind::WordSelect
        } else {
            LongPressKind::ContextMenu
        };
        let mut tracked = LONG_PRESS.lock().unwrap_or_else(|e| e.into_inner());
        ctx.input(|i| {
            for e in &i.events {
                if let egui::Event::Touch { id, phase, pos, .. } = e {
                    match phase {
                        egui::TouchPhase::Start => {
                            *tracked = Some((*id, *pos, std::time::Instant::now(), kind));
                        }
                        egui::TouchPhase::Move => {
                            if let Some((tid, start, _, _)) = tracked.as_ref()
                                && tid == id
                                && start.distance(*pos) > LONG_PRESS_SLOP
                            {
                                *tracked = None;
                            }
                        }
                        egui::TouchPhase::End | egui::TouchPhase::Cancel => {
                            *tracked = None;
                        }
                    }
                }
            }
        });
        if let Some((_, pos, t0, k)) = tracked.as_ref()
            && t0.elapsed().as_millis() >= LONG_PRESS_MS
        {
            *PENDING_SYNTHETIC.lock().unwrap_or_else(|e| e.into_inner()) = Some((*pos, *k));
            *tracked = None;
        } else if let Some((_, _, t0, _)) = tracked.as_ref() {
            // A motionless finger emits no further touch events, so ask for the frame that will
            // cross the long-press deadline; without it the press never fires.
            let left = LONG_PRESS_MS.saturating_sub(t0.elapsed().as_millis());
            ctx.request_repaint_after(std::time::Duration::from_millis(left as u64 + 8));
        }
    }
}

#[cfg(target_os = "android")]
fn inject_pending_events(raw: &mut egui::RawInput) {
    let Some((pos, kind)) = PENDING_SYNTHETIC
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .take()
    else {
        return;
    };
    use egui::{Event, Modifiers, PointerButton};
    raw.events.push(Event::PointerMoved(pos));
    match kind {
        LongPressKind::WordSelect => {
            for _ in 0..2 {
                raw.events.push(Event::PointerButton {
                    pos,
                    button: PointerButton::Primary,
                    pressed: true,
                    modifiers: Modifiers::default(),
                });
                raw.events.push(Event::PointerButton {
                    pos,
                    button: PointerButton::Primary,
                    pressed: false,
                    modifiers: Modifiers::default(),
                });
            }
        }
        LongPressKind::ContextMenu => {
            raw.events.push(Event::PointerButton {
                pos,
                button: PointerButton::Secondary,
                pressed: true,
                modifiers: Modifiers::default(),
            });
            raw.events.push(Event::PointerButton {
                pos,
                button: PointerButton::Secondary,
                pressed: false,
                modifiers: Modifiers::default(),
            });
        }
    }
}

/// Mirror the Android IME overlay into the cell/formula editor cleanly in both
/// directions (overlay -> editor for typing, editor -> overlay when formulas
/// insert cell references from Point mode or AutoSum).
#[cfg(target_os = "android")]
impl GridAndroidApp {
    /// The keyboard for every text field but the cell editor: names, search, dialogs.
    fn field_pump(&mut self, ctx: &egui::Context, closed: bool) {
        static CLOSED: AtomicBool = AtomicBool::new(false);
        let typing = self.0.editor.is_none() && ctx.text_edit_focused();
        let open = FIELD.load(Ordering::SeqCst);
        if !typing || ctx.input(|i| i.pointer.any_click()) {
            CLOSED.store(false, Ordering::SeqCst);
        }
        if open && (closed || !typing || bridge::ime_take_done()) {
            CLOSED.store(typing, Ordering::SeqCst);
            FIELD.store(false, Ordering::SeqCst);
            bridge::ime_hide();
        } else if !open && typing && !CLOSED.load(Ordering::SeqCst) {
            LAST_MIRROR_TEXT.lock().unwrap_or_else(|e| e.into_inner()).clear();
            FIELD.store(true, Ordering::SeqCst);
            bridge::ime_focus("");
        }
    }

    fn ime_pump(&mut self, closed: bool) {
        let editing = self.0.editor.is_some();
        if editing && !OVERLAY.load(Ordering::SeqCst) {
            let seed = self
                .0
                .editor
                .as_ref()
                .map(|ed| ed.text.clone())
                .unwrap_or_default();
            *LAST_MIRROR_TEXT.lock().unwrap_or_else(|e| e.into_inner()) = seed.clone();
            bridge::ime_focus(&seed);
            OVERLAY.store(true, Ordering::SeqCst);
            return;
        }
        if !OVERLAY.load(Ordering::SeqCst) {
            return;
        }
        if !editing {
            bridge::ime_hide();
            OVERLAY.store(false, Ordering::SeqCst);
            return;
        }
        if closed || bridge::ime_take_done() {
            self.0.commit_edit(0, 0, false, false);
            bridge::ime_hide();
            OVERLAY.store(false, Ordering::SeqCst);
            return;
        }
        let overlay = bridge::ime_poll();
        let mut last = LAST_MIRROR_TEXT.lock().unwrap_or_else(|e| e.into_inner());
        // Enter commits and goes on to the cell below, keyboard up, as in Excel. The next cell
        // opens on what it holds: an empty draft would wipe it when the user just moves on.
        if overlay.matches('\n').count() > last.matches('\n').count() {
            if let Some(ed) = self.0.editor.as_mut() {
                ed.text = overlay.trim_end_matches('\n').to_string();
            }
            if self.0.commit_edit(1, 0, false, false) {
                self.0.begin_edit(None, false);
            }
            let text = self.0.editor.as_ref().map(|ed| ed.text.clone()).unwrap_or_default();
            bridge::ime_set_text(&text);
            *last = text;
            return;
        }
        if let Some(ed) = self.0.editor.as_mut() {
            if overlay != *last {
                // User typed/edited in Android IME.
                let grew = overlay.chars().count() >= ed.text.chars().count();
                ed.text = overlay.clone();
                *last = overlay;
                if grew {
                    ed.caret = ed.text.chars().count();
                    ed.sync_caret = true;
                    ed.caret_to_end = true;
                }
            } else if ed.text != *last {
                // Rust side modified ed.text (e.g., formula Point-mode cell tap / AutoSum).
                *last = ed.text.clone();
                bridge::ime_set_text(&ed.text);
            }
        }
    }
}

#[cfg(target_os = "android")]
impl GridAndroidApp {
    /// Gives the app's copy of the open workbook the name the user chose in the system's save screen.
    fn renamed(&mut self, library: PathBuf, chosen: &str) -> PathBuf {
        let name = Path::new(chosen);
        let stem = name.file_stem().and_then(|s| s.to_str()).map(sanitize_stem).unwrap_or_default();
        let (Some(dir), Some(ext)) = (library.parent(), library.extension().and_then(|e| e.to_str())) else { return library };
        if stem.is_empty() || library.file_stem().and_then(|s| s.to_str()) == Some(&stem) {
            return library;
        }
        let new = unique_path(dir, &stem, ext);
        let Some(doc) = self.0.session.active_mut().filter(|d| d.path.as_deref() == Some(library.to_string_lossy().as_ref())) else {
            return library;
        };
        if std::fs::rename(&library, &new).is_err() {
            return library;
        }
        doc.path = Some(new.to_string_lossy().into_owned());
        new
    }

    fn poll_picker(&mut self) {
        if bridge::take_cancelled() {
            let pending = PENDING.lock().unwrap_or_else(|e| e.into_inner()).take();
            if let Some(Pending::WriteUri {
                library,
                record_saf: true,
            }) = pending
            {
                // User cancelled Save As: remove provisional path so workbook remains dirty/unnamed if unbacked.
                let _ = std::fs::remove_file(&library);
                if let Some(doc) = self.0.session.active_mut()
                    && doc.path.as_deref() == Some(library.to_string_lossy().as_ref())
                {
                    doc.path = None;
                }
            }
            return;
        }
        if let Some((name, saf_uri, bytes)) = bridge::take_open() {
            match PENDING.lock().unwrap_or_else(|e| e.into_inner()).take() {
                Some(Pending::Picture(inbox)) => {
                    inbox
                        .lock()
                        .unwrap_or_else(|e| e.into_inner())
                        .push((name, bytes));
                    return;
                }
                Some(Pending::Font) => {
                    match fonts::add(&name, &bytes) {
                        Ok(()) => self.0.fonts_added(),
                        Err(e) => self.0.message = Some(("Rustina Tables".into(), e)),
                    }
                    return;
                }
                _ => {}
            }
            let Some(dir) = LIB_DIR.get() else { return };
            std::fs::create_dir_all(dir).ok();
            let stem = Path::new(&name)
                .file_stem()
                .and_then(|s| s.to_str())
                .map(sanitize_stem)
                .filter(|s| !s.is_empty())
                .unwrap_or_else(|| "Book1".to_string());
            let ext = Path::new(&name)
                .extension()
                .and_then(|e| e.to_str())
                .unwrap_or("xlsx");
            let library = unique_path(dir, &stem, ext);
            match std::fs::write(&library, &bytes) {
                Ok(()) => {
                    if let Some(uri) = saf_uri {
                        save_saf_mapping(&library, uri);
                    }
                    record_mtime(&library);
                    self.0.open_path(&library.to_string_lossy());
                }
                Err(e) => {
                    self.0.message = Some((
                        "Rustina Tables".into(),
                        format!("Could not open {name}: {e}"),
                    ));
                }
            }
            return;
        }
        if let Some((uri, chosen)) = bridge::take_create_uri() {
            let pending = PENDING.lock().unwrap_or_else(|e| e.into_inner()).take();
            if let Some(Pending::WriteUri {
                library,
                record_saf,
            }) = pending
            {
                match std::fs::read(&library) {
                    Ok(bytes) if bridge::write_uri(&uri, &bytes) => {
                        if record_saf {
                            let library = self.renamed(library, &chosen);
                            save_saf_mapping(&library, uri);
                            record_mtime(&library);
                            self.0.note_recent(&library.to_string_lossy());
                        }
                    }
                    _ => {
                        self.0.message = Some((
                            "Rustina Tables".into(),
                            "Failed to save file to the selected destination.".into(),
                        ));
                    }
                }
            }
        }
    }
}

#[cfg(target_os = "android")]
impl GridAndroidApp {
    /// Safe-area and keyboard spacers scaled by the active `ui.zoom_factor()` so
    /// physical bar sizes stay exact regardless of phone/tablet interface scale.
    /// The rect left free by the system bars, in egui points.
    fn safe_rect(&self, ui: &egui::Ui) -> egui::Rect {
        let (l, t, r, b, ime) = insets::current_all();
        let scale = (ui.ctx().pixels_per_point() / insets::display_scale().unwrap_or(1.0)).max(0.1);
        let full = ui.max_rect();
        egui::Rect::from_min_max(
            egui::pos2(full.min.x + l / scale, full.min.y + t / scale),
            egui::pos2(full.max.x - r / scale, full.max.y - (b + ime) / scale),
        )
    }

    fn apply_mobile_chrome(&self, ctx: &egui::Context, ui: &mut egui::Ui) {
        use gridcraft_ui_egui::theme::Tokens;
        let bar = if Tokens::get(ctx).dark {
            egui::Color32::BLACK
        } else {
            egui::Color32::WHITE
        };
        let (left_dp, top_dp, right_dp, bottom_dp, ime_bottom_dp) = insets::current_all();
        // dp -> egui points. `zoom_factor()` is the user's interface-size preference and must
        // NOT be used here: dividing by it mis-sized the safe areas under the system bars.
        let zoom = (ui.ctx().pixels_per_point() / insets::display_scale().unwrap_or(1.0)).max(0.1);
        let frame = egui::Frame::NONE.fill(bar);
        egui::Panel::top("grid_android_safe_top")
            .exact_size(top_dp / zoom)
            .frame(frame)
            .show_separator_line(false)
            .resizable(false)
            .show(ui, |_ui| {});
        let effective_bottom = (bottom_dp + ime_bottom_dp) / zoom;
        egui::Panel::bottom("grid_android_safe_bottom")
            .exact_size(effective_bottom)
            .frame(frame)
            .show_separator_line(false)
            .resizable(false)
            .show(ui, |_ui| {});
        if left_dp > 0.5 {
            egui::Panel::left("grid_android_safe_left")
                .exact_size(left_dp / zoom)
                .frame(frame)
                .show_separator_line(false)
                .resizable(false)
                .show(ui, |_ui| {});
        }
        if right_dp > 0.5 {
            egui::Panel::right("grid_android_safe_right")
                .exact_size(right_dp / zoom)
                .frame(frame)
                .show_separator_line(false)
                .resizable(false)
                .show(ui, |_ui| {});
        }
    }
}

#[cfg(not(target_os = "android"))]
impl GridAndroidApp {
    fn apply_mobile_chrome(&self, _ctx: &egui::Context, _ui: &mut egui::Ui) {}

    fn safe_rect(&self, ui: &egui::Ui) -> egui::Rect {
        ui.max_rect()
    }
}

#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
fn android_main(app: winit::platform::android::activity::AndroidApp) {
    static STARTED: AtomicBool = AtomicBool::new(false);
    if STARTED.swap(true, Ordering::SeqCst) {
        std::process::exit(0);
    }
    seccomp::install();
    insets::init(&app);
    gridcraft_ui_egui::set_tablet_ui(insets::is_tablet());
    bridge::init(&app);
    if let Some(home) = app.internal_data_path() {
        unsafe { std::env::set_var("HOME", &home) };
        fonts::install();
        // Nothing else starts the scan here; without it no Persian face and no bundled family is found.
        gridcraft_ui_egui::fonts::catalog();
    }
    let lib = app
        .external_data_path()
        .or_else(|| app.internal_data_path())
        .map(|p| p.join("workbooks"));
    if let Some(dir) = lib {
        std::fs::create_dir_all(&dir).ok();
        LIB_DIR.set(dir).ok();
    }
    if let Some((name, saf_uri, bytes)) = bridge::inbound_share() {
        gridcraft_ui_egui::start::dismiss();
        eprintln!("grid-android: inbound file {name} ({} bytes)", bytes.len());
        if let Some(dir) = LIB_DIR.get() {
            let stem = Path::new(&name)
                .file_stem()
                .and_then(|s| s.to_str())
                .map(sanitize_stem)
                .filter(|s| !s.is_empty())
                .unwrap_or_else(|| "Book1".to_string());
            let ext = Path::new(&name)
                .extension()
                .and_then(|e| e.to_str())
                .unwrap_or("xlsx");
            let library = unique_path(dir, &stem, ext);
            if let Some(uri) = saf_uri
                && std::fs::write(&library, &bytes).is_ok()
            {
                save_saf_mapping(&library, uri);
            }
        }
        inbox().lock().map(|mut i| i.push((name, bytes))).ok();
    }
    let options = eframe::NativeOptions {
        android_app: Some(app),
        // wgpu by default; RUSTINA_GLES=1 or `setprop debug.rustina.gles 1` forces GLES for
        // devices whose Vulkan driver is broken (and for emulators, which have no working one).
        renderer: if std::env::var_os("RUSTINA_GLES").is_some() || bridge::prop_gles() {
            eframe::Renderer::Glow
        } else {
            eframe::Renderer::Wgpu
        },
        ..Default::default()
    };
    // Logged, not discarded: a failed start otherwise exits 0 and looks like a clean quit.
    let started = eframe::run_native(
        "Rustina Tables",
        options,
        Box::new(|cc| Ok(Box::new(GridAndroidApp::new(cc)))),
    );
    if let Err(e) = started {
        log::error!("run_native failed: {e}");
    }
    std::process::exit(0);
}
