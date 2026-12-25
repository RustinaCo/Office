//! Rustina Slides on Android: pure-Rust presentation engine (`deckcraft-engine`)
//! and egui frontend (`deckcraft-ui-egui`), driven by eframe's Android
//! (NativeActivity) backend and `craft::host` platform traits.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, OnceLock};

use craft::host::{
    AppInfo, FileError, FileFilter, Files, Host, PendingPick, PickId, PickKind, PickRequest,
    Picked, Wake, WriteIntent,
};
use craft::platform::clipboard::{
    Clipboard, ClipboardBackend, ClipboardError, ClipboardImage, Flavor, TEXT,
};
use craft::platform::open::{DroppedFile, FileIntake, IntakeSender};
use craft::settings::Location;
use craft::ui::runtime::InstallSpec;
use craft::window::policy::Frame;
use craft::window::system::NoWindows;
use deckcraft_ui_egui::{Platform, SlideApp};

#[cfg(target_os = "android")]
mod bridge;
#[cfg(target_os = "android")]
mod fonts;
#[cfg(target_os = "android")]
#[path = "../../../shared/ime_text.rs"]
mod ime_text;
mod insets;
#[path = "../../../shared/touch_scroll.rs"]
mod touch_scroll;

#[cfg(target_os = "android")]
const TOUCH_UI_SCALE: f32 = 1.35;

#[cfg(target_os = "android")]
static LIB_DIR: OnceLock<PathBuf> = OnceLock::new();
static CTX_WAKE: OnceLock<egui::Context> = OnceLock::new();
#[cfg(target_os = "android")]
static INTAKE_SENDER: OnceLock<IntakeSender> = OnceLock::new();
#[cfg(target_os = "android")]
static EARLY_SHARES: Mutex<Vec<(String, Vec<u8>, Option<String>)>> = Mutex::new(Vec::new());
#[cfg(target_os = "android")]
static SAF_MAP: OnceLock<Mutex<HashMap<PathBuf, String>>> = OnceLock::new();

#[cfg(target_os = "android")]
static OVERLAY: AtomicBool = AtomicBool::new(false);
#[cfg(target_os = "android")]
static BARS_DARK: AtomicBool = AtomicBool::new(false);
#[cfg(target_os = "android")]
static BARS_SET: AtomicBool = AtomicBool::new(false);
#[cfg(target_os = "android")]
static FRAMES: AtomicU64 = AtomicU64::new(0);

#[cfg(target_os = "android")]
static LONG_PRESS: Mutex<Option<(egui::TouchId, egui::Pos2, std::time::Instant)>> =
    Mutex::new(None);
#[cfg(target_os = "android")]
static DOUBLE_CLICK: Mutex<Option<egui::Pos2>> = Mutex::new(None);
#[cfg(target_os = "android")]
static RIGHT_CLICK: Mutex<Option<egui::Pos2>> = Mutex::new(None);
#[cfg(target_os = "android")]
const LONG_PRESS_MS: u128 = 550;
#[cfg(target_os = "android")]
const LONG_PRESS_SLOP: f32 = 12.0;

#[cfg(target_os = "android")]
fn config_dir() -> Option<PathBuf> {
    if std::env::var_os("DECKCRAFT_NO_PREFS").is_some() {
        return None;
    }
    std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config").join("deckcraft"))
}

#[cfg(not(target_os = "android"))]
fn config_dir() -> Option<PathBuf> {
    None
}

#[cfg(target_os = "android")]
fn saf_map_file() -> Option<PathBuf> {
    config_dir().map(|d| d.join("saf_map.json"))
}

#[cfg(target_os = "android")]
fn saf_map() -> &'static Mutex<HashMap<PathBuf, String>> {
    SAF_MAP.get_or_init(|| {
        let map = saf_map_file()
            .and_then(|p| std::fs::read_to_string(p).ok())
            .and_then(|s| serde_json::from_str::<HashMap<String, String>>(&s).ok())
            .map(|raw| {
                raw.into_iter()
                    .map(|(k, v)| (PathBuf::from(k), v))
                    .collect()
            })
            .unwrap_or_default();
        Mutex::new(map)
    })
}

#[cfg(target_os = "android")]
fn record_saf(path: &Path, uri: String) {
    let mut map = saf_map().lock().unwrap_or_else(|e| e.into_inner());
    map.insert(path.to_path_buf(), uri);
    if let Some(p) = saf_map_file() {
        if let Some(parent) = p.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        let raw: HashMap<String, String> = map
            .iter()
            .map(|(k, v)| (k.to_string_lossy().into_owned(), v.clone()))
            .collect();
        if let Ok(json) = serde_json::to_string(&raw) {
            let _ = std::fs::write(p, json);
        }
    }
}

#[cfg(target_os = "android")]
fn get_saf(path: &Path) -> Option<String> {
    let map = saf_map().lock().unwrap_or_else(|e| e.into_inner());
    map.get(path).cloned()
}

#[cfg(target_os = "android")]
fn is_presentation_name(name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    lower.ends_with(".pptx")
        || lower.ends_with(".ppt")
        || lower.ends_with(".ppsx")
        || lower.ends_with(".pps")
        || lower.ends_with(".potx")
        || lower.ends_with(".pot")
        || lower.ends_with(".deckcraft")
        || lower.ends_with(".slidecraft")
}

#[cfg(target_os = "android")]
fn cache_inbound_presentation(name: &str, bytes: &[u8], uri: Option<String>) -> Option<PathBuf> {
    if !is_presentation_name(name) {
        return None;
    }
    let dir = LIB_DIR.get()?;
    let _ = std::fs::create_dir_all(dir);
    let p = Path::new(name);
    let ext = p
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| e.to_ascii_lowercase())
        .unwrap_or_else(|| "pptx".to_string());
    let stem = p
        .file_stem()
        .and_then(|s| s.to_str())
        .map(sanitize_stem)
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "Presentation".to_string());
    let cached = if let Some(u) = uri.as_deref() {
        let existing = {
            let map = saf_map().lock().unwrap_or_else(|e| e.into_inner());
            map.iter()
                .find_map(|(k, v)| (v == u && k.exists()).then(|| k.clone()))
        };
        existing.unwrap_or_else(|| unique_path(dir, &stem, &ext))
    } else {
        unique_path(dir, &stem, &ext)
    };
    std::fs::write(&cached, bytes).ok()?;
    if let Some(u) = uri {
        record_saf(&cached, u);
    }
    Some(cached)
}

enum ActivePick {
    Open {
        id: PickId,
        purpose: String,
    },
    Save {
        id: PickId,
        library: PathBuf,
        record_saf: bool,
    },
}

struct AndroidFilesState {
    next_id: u64,
    answers: HashMap<u64, Picked>,
    active: Option<ActivePick>,
    pending_order: Vec<(PickId, PickRequest)>,
}

impl Default for AndroidFilesState {
    fn default() -> Self {
        Self {
            next_id: 1,
            answers: HashMap::new(),
            active: None,
            pending_order: Vec::new(),
        }
    }
}

struct AndroidFiles {
    state: Arc<Mutex<AndroidFilesState>>,
}

impl AndroidFiles {
    fn new(state: Arc<Mutex<AndroidFilesState>>) -> Self {
        Self { state }
    }

    fn alloc_id(&self, request: &PickRequest) -> PickId {
        let mut st = self.state.lock().unwrap_or_else(|e| e.into_inner());
        let id = PickId(st.next_id);
        st.next_id += 1;
        st.pending_order.push((id, request.clone()));
        id
    }
}

impl Files for AndroidFiles {
    fn pick(&self, request: PickRequest) -> PickId {
        let id = self.alloc_id(&request);
        if matches!(request.kind, PickKind::Folder) {
            let mut st = self.state.lock().unwrap_or_else(|e| e.into_inner());
            st.pending_order.retain(|(pid, _)| *pid != id);
            st.answers.insert(
                id.0,
                Picked::Unavailable("folder picker unavailable on Android".into()),
            );
            return id;
        }
        #[cfg(target_os = "android")]
        {
            let mimes = open_mimes(&request.filters, &request.purpose);
            {
                let mut st = self.state.lock().unwrap_or_else(|e| e.into_inner());
                st.active = Some(ActivePick::Open {
                    id,
                    purpose: request.purpose.clone(),
                });
            }
            bridge::launch_open(&mimes);
        }
        #[cfg(not(target_os = "android"))]
        {
            let _ = request;
            let mut st = self.state.lock().unwrap_or_else(|e| e.into_inner());
            st.pending_order.retain(|(pid, _)| *pid != id);
            st.answers.insert(id.0, Picked::Cancelled);
        }
        id
    }

    fn take_answer(&self, id: PickId) -> Option<Picked> {
        let mut st = self.state.lock().unwrap_or_else(|e| e.into_inner());
        st.answers.remove(&id.0)
    }

    fn forget(&self, id: PickId) {
        let mut st = self.state.lock().unwrap_or_else(|e| e.into_inner());
        st.answers.remove(&id.0);
        st.pending_order.retain(|(pid, _)| *pid != id);
        if matches!(
            st.active,
            Some(ActivePick::Open { id: pid, .. }) | Some(ActivePick::Save { id: pid, .. }) if pid == id
        ) {
            st.active = None;
        }
    }

    fn pending_pick(&self) -> Option<PendingPick> {
        let st = self.state.lock().unwrap_or_else(|e| e.into_inner());
        let (_, request) = st.pending_order.first()?;
        Some(PendingPick {
            request: request.clone(),
            sheet: false,
        })
    }

    fn read(&self, path: &Path) -> Result<Vec<u8>, FileError> {
        std::fs::read(path).map_err(|e| FileError::Other(e.to_string()))
    }

    fn write(&self, path: &Path, bytes: &[u8], _intent: WriteIntent) -> Result<bool, FileError> {
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        let tmp = path.with_extension(format!(
            "{}.tmp",
            path.extension().and_then(|e| e.to_str()).unwrap_or("")
        ));
        std::fs::write(&tmp, bytes).map_err(|e| FileError::Other(e.to_string()))?;
        std::fs::rename(&tmp, path).map_err(|e| FileError::Other(e.to_string()))?;
        #[cfg(target_os = "android")]
        if let Some(uri) = get_saf(path) {
            let _ = bridge::write_uri(&uri, bytes);
        }
        Ok(false)
    }

    fn exists(&self, path: &Path) -> bool {
        path.exists()
    }

    fn last_folder(&self, _purpose: &str) -> Option<PathBuf> {
        #[cfg(target_os = "android")]
        return LIB_DIR.get().cloned();
        #[cfg(not(target_os = "android"))]
        None
    }

    fn save(&self, request: PickRequest, bytes: Vec<u8>) -> PickId {
        let id = self.alloc_id(&request);
        #[cfg(target_os = "android")]
        {
            if let Some(dir) = LIB_DIR.get() {
                let _ = std::fs::create_dir_all(dir);
                let suggested = request.file_name.as_deref().unwrap_or("Presentation1.pptx");
                let p = Path::new(suggested);
                let ext = p
                    .extension()
                    .and_then(|e| e.to_str())
                    .map(|e| e.to_ascii_lowercase())
                    .or_else(|| request.suggested_extension.clone())
                    .unwrap_or_else(|| "pptx".to_string());
                let stem = p
                    .file_stem()
                    .and_then(|s| s.to_str())
                    .map(sanitize_stem)
                    .filter(|s| !s.is_empty())
                    .unwrap_or_else(|| "Presentation1".to_string());
                let library = unique_path(dir, &stem, &ext);
                if let Err(e) = std::fs::write(&library, &bytes) {
                    let mut st = self.state.lock().unwrap_or_else(|e| e.into_inner());
                    st.pending_order.retain(|(pid, _)| *pid != id);
                    st.answers.insert(id.0, Picked::Failed(e.to_string()));
                    return id;
                }
                let is_export = matches!(ext.as_str(), "pdf" | "png" | "jpg" | "jpeg");
                {
                    let mut st = self.state.lock().unwrap_or_else(|e| e.into_inner());
                    st.active = Some(ActivePick::Save {
                        id,
                        library,
                        record_saf: !is_export,
                    });
                }
                bridge::launch_create(mime_for_ext(&ext), &format!("{stem}.{ext}"));
                return id;
            }
        }
        let _ = (request, bytes);
        let mut st = self.state.lock().unwrap_or_else(|e| e.into_inner());
        st.pending_order.retain(|(pid, _)| *pid != id);
        st.answers.insert(id.0, Picked::Cancelled);
        id
    }

    fn can_pick(&self) -> bool {
        true
    }

    fn browser_saves(&self) -> bool {
        false
    }
}

struct AndroidClipboard;

impl ClipboardBackend for AndroidClipboard {
    fn write(&mut self, flavors: &[Flavor]) -> Result<usize, ClipboardError> {
        let Some((idx, text_flavor)) = flavors.iter().enumerate().find(|(_, f)| f.mime == TEXT)
        else {
            return Err(ClipboardError::NoFormat);
        };
        #[cfg(target_os = "android")]
        {
            let text = String::from_utf8_lossy(&text_flavor.data);
            bridge::put_text(&text);
        }
        #[cfg(not(target_os = "android"))]
        let _ = text_flavor;
        Ok(idx)
    }

    fn read(&mut self, mimes: &[&str], limit: u64) -> Result<Option<Flavor>, ClipboardError> {
        if !mimes.contains(&TEXT) {
            return Ok(None);
        }
        #[cfg(target_os = "android")]
        {
            let Some(text) = bridge::get_text() else {
                return Ok(None);
            };
            if text.is_empty() {
                return Ok(None);
            }
            if (text.len() as u64) > limit {
                return Err(ClipboardError::TooLarge { limit });
            }
            return Ok(Some(Flavor::new(TEXT, text.into_bytes())));
        }
        #[cfg(not(target_os = "android"))]
        {
            let _ = limit;
            Ok(None)
        }
    }

    fn read_image(&mut self, _limit: u64) -> Result<Option<ClipboardImage>, ClipboardError> {
        Ok(None)
    }

    fn read_files(&mut self, _limit: usize) -> Result<Option<Vec<PathBuf>>, ClipboardError> {
        Ok(None)
    }

    fn has(&mut self, mimes: &[&str]) -> bool {
        if !mimes.contains(&TEXT) {
            return false;
        }
        #[cfg(target_os = "android")]
        return bridge::get_text().is_some_and(|t| !t.is_empty());
        #[cfg(not(target_os = "android"))]
        false
    }
}

#[cfg(target_os = "android")]
fn open_mimes(filters: &[FileFilter], purpose: &str) -> String {
    if purpose.contains("picture") || purpose.contains("image") {
        return "image/png,image/jpeg,image/gif,image/webp,image/bmp".into();
    }
    if purpose.contains("font") {
        // Straight to the phone's storage with font types only — no extra chooser steps.
        return "font/ttf,font/otf,font/collection,application/x-font-ttf,application/x-font-otf,application/font-sfnt,application/octet-stream".into();
    }
    if purpose.contains("audio") {
        return "audio/*".into();
    }
    if purpose.contains("video") {
        return "video/*".into();
    }
    if filters.iter().any(|f| {
        f.extensions
            .iter()
            .any(|e| e == "png" || e == "jpg" || e == "jpeg")
    }) {
        return "image/*".into();
    }
    "application/vnd.openxmlformats-officedocument.presentationml.presentation,application/vnd.openxmlformats-officedocument.presentationml.slideshow,application/vnd.openxmlformats-officedocument.presentationml.template,application/vnd.ms-powerpoint,application/zip,application/octet-stream,text/plain,image/png,image/jpeg".into()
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
        "pptx" => "application/vnd.openxmlformats-officedocument.presentationml.presentation",
        "ppsx" => "application/vnd.openxmlformats-officedocument.presentationml.slideshow",
        "potx" => "application/vnd.openxmlformats-officedocument.presentationml.template",
        "ppt" => "application/vnd.ms-powerpoint",
        "deckcraft" => "application/zip",
        "txt" => "text/plain",
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        _ => "application/octet-stream",
    }
}

pub struct DeckAndroidApp {
    app: SlideApp,
    files_state: Arc<Mutex<AndroidFilesState>>,
    #[cfg_attr(not(target_os = "android"), allow(dead_code))]
    intake_sender: IntakeSender,
    /// This pass began on the start screen.
    #[cfg_attr(not(target_os = "android"), allow(dead_code))]
    on_start: std::cell::Cell<bool>,
}

impl DeckAndroidApp {
    pub fn new(cc: &eframe::CreationContext) -> Self {
        let ctx = cc.egui_ctx.clone();
        let _ = CTX_WAKE.set(ctx.clone());

        let install = InstallSpec::new(
            craft::host::target::ShellInfo::current(),
            Arc::new(NoWindows),
        )
        .app_id(deckcraft_ui_egui::os_window::app_id())
        .clipboard(Clipboard::new(AndroidClipboard));

        let files_state = Arc::new(Mutex::new(AndroidFilesState::default()));
        let files: Arc<dyn Files> = Arc::new(AndroidFiles::new(files_state.clone()));

        let host = Host::builder(AppInfo {
            id: "deckcraft",
            name: "Rustina Slides",
            version: env!("CARGO_PKG_VERSION"),
        })
        .files(files)
        .i18n(deckcraft_ui_egui::i18n::host_i18n())
        .build();

        let (intake, sender) = FileIntake::new(Wake::new(|| {
            if let Some(c) = CTX_WAKE.get() {
                c.request_repaint();
            }
        }));
        #[allow(unused_mut)]
        let mut has_inbound = false;
        #[cfg(target_os = "android")]
        {
            let _ = INTAKE_SENDER.set(sender.clone());
            let mut shares = EARLY_SHARES.lock().unwrap_or_else(|e| e.into_inner());
            if !shares.is_empty() {
                has_inbound = true;
                deckcraft_ui_egui::start::dismiss();
                let mut open_paths = Vec::new();
                let mut dropped = Vec::new();
                for (name, bytes, uri) in shares.drain(..) {
                    if let Some(cached) = cache_inbound_presentation(&name, &bytes, uri) {
                        open_paths.push(cached);
                    } else {
                        dropped.push(DroppedFile {
                            path: None,
                            name,
                            bytes: Some(Arc::from(bytes)),
                        });
                    }
                }
                if !open_paths.is_empty() {
                    sender.open(open_paths);
                }
                if !dropped.is_empty() {
                    sender.dropped(dropped);
                }
            }
        }

        let settings = match config_dir() {
            Some(dir) => Location::Dir(dir),
            None => Location::Memory,
        };
        let platform = Platform {
            install,
            host,
            settings,
            intake: Some(intake),
            audio_out: None,
            control: None,
            frame: Frame::Native,
            at_exit: None,
        };

        let mut app = SlideApp::new(&ctx, platform)
            .unwrap_or_else(|e| panic!("deck-android: SlideApp::new failed: {e}"));
        #[cfg(target_os = "android")]
        ctx.add_plugin(ime_text::TakeRequest);
        app.disable_presenter_view();
        app.hide_about_community_link();

        #[cfg(target_os = "android")]
        {
            let has_prefs = config_dir()
                .is_some_and(|d| d.join("settings.json").exists() || d.join("ui.json").exists());
            if !has_prefs {
                if insets::is_tablet() {
                    app.ui.ui_scale = 1.05;
                    app.ui.ribbon_collapsed = false;
                    app.ui.notes = true;
                } else {
                    app.ui.ui_scale = TOUCH_UI_SCALE;
                    // Expanded by default: a collapsed ribbon hides every tool, and on a phone
                    // there is no obvious way back to it.
                    app.ui.ribbon_collapsed = false;
                    app.ui.notes = false;
                }
            }
        }
        if !has_inbound {
            let _ = app.run("file.new", serde_json::json!({}));
        }

        Self {
            app,
            files_state,
            intake_sender: sender,
            on_start: Default::default(),
        }
    }
}

impl eframe::App for DeckAndroidApp {
    fn logic(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        #[cfg(target_os = "android")]
        self.poll_picker();
        self.app.logic(ctx);
    }

    fn raw_input_hook(&mut self, ctx: &egui::Context, raw: &mut egui::RawInput) {
        #[cfg(target_os = "android")]
        {
            for event in &mut raw.events {
                if let egui::Event::Key {
                    key: key @ egui::Key::BrowserBack,
                    ..
                } = event
                {
                    *key = egui::Key::Escape;
                }
            }
        }
        #[cfg(target_os = "android")]
        insets::cover(ctx, raw);
        self.app.raw_input_hook(ctx, raw);
        #[cfg(target_os = "android")]
        {
            drain_ime_queue(raw);
            let covered = self.app.backstage.is_some();
            let row = deckcraft_ui_egui::phone_ribbon::row();
            let started = !deckcraft_ui_egui::start::active() && self.app.show.is_none();
            if touch_scroll::feed(raw, |pos| {
                touch_scroll::axis_at(ctx, pos, row, covered).filter(|_| started)
            }) {
                ctx.request_repaint();
            }
            inject_double_click(raw);
            inject_right_click(raw);
        }
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        // The tap that leaves the start screen is not one on the text behind it.
        // (The pass may run twice on one input.)
        if ctx.current_pass_index() == 0 {
            self.on_start.set(deckcraft_ui_egui::start::active());
        }
        self.apply_mobile_chrome(&ctx, ui);
        // `egui::Panel` only moves the parent's cursor, but `AppShell` lays out from
        // `ui.max_rect()`, so the app must be given the safe rect explicitly.
        let safe = self.safe_rect(ui);
        if safe.width() > 1.0 && safe.height() > 1.0 {
            let mut inner = ui.new_child(egui::UiBuilder::new().max_rect(safe));
            self.app.ui(&mut inner);
        } else {
            self.app.ui(ui);
        }
        #[cfg(target_os = "android")]
        {
            let dark = ui.style().visuals.dark_mode;
            let n = FRAMES.fetch_add(1, Ordering::Relaxed);
            if !BARS_SET.load(Ordering::SeqCst)
                || BARS_DARK.load(Ordering::SeqCst) != dark
                || n % 60 == 0
            {
                bridge::style_bars(dark);
                BARS_DARK.store(dark, Ordering::SeqCst);
                BARS_SET.store(true, Ordering::SeqCst);
            }
            let closed = insets::poll(&ctx, OVERLAY.load(Ordering::SeqCst))
                | deckcraft_ui_egui::phone_ribbon::take_hide_keyboard();
            if n % 30 == 0
                && let Some((name, bytes, uri)) = bridge::inbound_share()
            {
                deckcraft_ui_egui::start::dismiss();
                if let Some(cached) = cache_inbound_presentation(&name, &bytes, uri) {
                    self.intake_sender.open(vec![cached]);
                } else {
                    self.intake_sender.dropped(vec![DroppedFile {
                        path: None,
                        name,
                        bytes: Some(Arc::from(bytes)),
                    }]);
                }
            }
            self.ime_poll_overlay(&ctx, closed);
            self.track_long_press(&ctx);
        }
    }
}

/// The open system picker is for a font, not a presentation.
#[cfg(target_os = "android")]
static FONT_PICK: AtomicBool = AtomicBool::new(false);
#[cfg(target_os = "android")]
static IME_TEXT: Mutex<String> = Mutex::new(String::new());
#[cfg(target_os = "android")]
static IME_COMMIT: AtomicBool = AtomicBool::new(false);

#[cfg(target_os = "android")]
impl DeckAndroidApp {
    fn ime_poll_overlay(&self, ctx: &egui::Context, closed: bool) {
        static GATE: Mutex<ime_text::Gate> = Mutex::new(ime_text::Gate::new());
        let field = ime_text::field();
        let ime_active = field.is_some();
        deckcraft_ui_egui::set_ime_up(insets::current().4 > 0.0);
        let (tap, now) = ctx.input(|i| {
            let tap = i.pointer.any_click().then(|| i.pointer.interact_pos()).flatten();
            (tap.filter(|_| !self.on_start.get()), i.time)
        });
        let wanted = GATE
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .wants(field, tap, closed, now);
        if wanted && !OVERLAY.load(Ordering::SeqCst) {
            bridge::ime_focus("");
            *IME_TEXT.lock().unwrap_or_else(|e| e.into_inner()) = String::new();
            IME_COMMIT.store(false, Ordering::SeqCst);
            OVERLAY.store(true, Ordering::SeqCst);
            return;
        }
        if !OVERLAY.load(Ordering::SeqCst) {
            return;
        }
        if closed || bridge::ime_take_done() {
            IME_COMMIT.store(true, Ordering::SeqCst);
            bridge::ime_hide();
            OVERLAY.store(false, Ordering::SeqCst);
            return;
        }
        static IDLE: AtomicU64 = AtomicU64::new(0);
        if ime_active {
            IDLE.store(0, Ordering::Relaxed);
            return;
        }
        if IDLE.fetch_add(1, Ordering::Relaxed) >= 10 {
            IDLE.store(0, Ordering::Relaxed);
            IME_COMMIT.store(true, Ordering::SeqCst);
            bridge::ime_hide();
            OVERLAY.store(false, Ordering::SeqCst);
        }
    }

    fn track_long_press(&self, ctx: &egui::Context) {
        let editing = ime_text::field().is_some();
        let mut tracked = LONG_PRESS.lock().unwrap_or_else(|e| e.into_inner());
        ctx.input(|i| {
            for e in &i.events {
                if let egui::Event::Touch { id, phase, pos, .. } = e {
                    match phase {
                        egui::TouchPhase::Start => {
                            *tracked = Some((*id, *pos, std::time::Instant::now()));
                        }
                        egui::TouchPhase::Move => {
                            if let Some((tid, start, _)) = tracked.as_ref()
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
        if let Some((_, pos, t0)) = tracked.as_ref()
            && t0.elapsed().as_millis() >= LONG_PRESS_MS
        {
            if editing {
                *DOUBLE_CLICK.lock().unwrap_or_else(|e| e.into_inner()) = Some(*pos);
            } else {
                *RIGHT_CLICK.lock().unwrap_or_else(|e| e.into_inner()) = Some(*pos);
            }
            *tracked = None;
        } else if let Some((_, _, t0)) = tracked.as_ref() {
            // A motionless finger emits no further touch events, so ask for the frame that will
            // cross the long-press deadline; without it the press never fires.
            let left = LONG_PRESS_MS.saturating_sub(t0.elapsed().as_millis());
            ctx.request_repaint_after(std::time::Duration::from_millis(left as u64 + 8));
        }
    }

    fn poll_picker(&mut self) {
        if bridge::take_cancelled() {
            FONT_PICK.store(false, Ordering::SeqCst);
            let mut st = self.files_state.lock().unwrap_or_else(|e| e.into_inner());
            if let Some(active) = st.active.take() {
                let id = match active {
                    ActivePick::Open { id, .. } | ActivePick::Save { id, .. } => id,
                };
                st.pending_order.retain(|(pid, _)| *pid != id);
                st.answers.insert(id.0, Picked::Cancelled);
            }
            return;
        }
        if let Some((name, bytes, uri)) = bridge::take_open() {
            if FONT_PICK.swap(false, Ordering::SeqCst) {
                let done = fonts::add(&name, &bytes)
                    .map(|()| self.app.run("font.rescan", serde_json::json!({})));
                self.app.notify(match done {
                    Ok(_) => format!("Added {name}"),
                    Err(e) => e,
                });
                return;
            }
            let mut st = self.files_state.lock().unwrap_or_else(|e| e.into_inner());
            if let Some(ActivePick::Open { id, purpose }) = st.active.take() {
                st.pending_order.retain(|(pid, _)| *pid != id);
                let is_media = purpose.contains("picture")
                    || purpose.contains("image")
                    || purpose.contains("audio")
                    || purpose.contains("video");
                if !is_media && let Some(cached) = cache_inbound_presentation(&name, &bytes, uri) {
                    st.answers.insert(id.0, Picked::Paths(vec![cached]));
                } else {
                    st.answers
                        .insert(id.0, Picked::Contents(vec![(name, bytes)]));
                }
            } else {
                drop(st);
                if let Some(cached) = cache_inbound_presentation(&name, &bytes, uri) {
                    self.intake_sender.open(vec![cached]);
                } else {
                    self.intake_sender.dropped(vec![DroppedFile {
                        path: None,
                        name,
                        bytes: Some(Arc::from(bytes)),
                    }]);
                }
            }
            return;
        }
        if let Some(uri) = bridge::take_create_uri() {
            let mut st = self.files_state.lock().unwrap_or_else(|e| e.into_inner());
            if let Some(ActivePick::Save {
                id,
                library,
                record_saf: save_saf,
            }) = st.active.take()
            {
                st.pending_order.retain(|(pid, _)| *pid != id);
                match std::fs::read(&library) {
                    Ok(bytes) if bridge::write_uri(&uri, &bytes) => {
                        if save_saf {
                            record_saf(&library, uri);
                        }
                        st.answers.insert(
                            id.0,
                            Picked::Saved {
                                path: library,
                                file_type: None,
                            },
                        );
                    }
                    _ => {
                        st.answers.insert(
                            id.0,
                            Picked::Failed("write to picked location failed".into()),
                        );
                    }
                }
            }
        }
    }

    fn apply_mobile_chrome(&self, _ctx: &egui::Context, ui: &mut egui::Ui) {
        let bar = if ui.style().visuals.dark_mode {
            egui::Color32::BLACK
        } else {
            egui::Color32::WHITE
        };
        let (left_dp, top_dp, right_dp, bottom_dp, ime_dp) = insets::current();
        // dp -> egui points. Never divide by the app's own theme scale (`ui_scale`) or by the
        // user's interface-size preference: neither describes display density.
        let scale = (ui.ctx().pixels_per_point() / insets::display_scale().unwrap_or(1.0)).max(0.1);
        let (l, t, r, b) = (
            left_dp / scale,
            top_dp / scale,
            right_dp / scale,
            (bottom_dp + ime_dp) / scale,
        );
        // `egui::Panel` only advances the parent's cursor; `AppShell` lays out from
        // `ui.max_rect()`, so panels alone left the system bars overlapping the UI. Paint the
        // safe areas, then hand the app the rect that is actually free.
        let full = ui.max_rect();
        let safe = egui::Rect::from_min_max(
            egui::pos2(full.min.x + l, full.min.y + t),
            egui::pos2(full.max.x - r, full.max.y - b),
        );
        if safe.width() <= 1.0 || safe.height() <= 1.0 {
            return;
        }
        let painter = ui.painter();
        if t > 0.0 {
            painter.rect_filled(
                egui::Rect::from_min_max(full.min, egui::pos2(full.max.x, safe.min.y)),
                0.0,
                bar,
            );
        }
        if b > 0.0 {
            painter.rect_filled(
                egui::Rect::from_min_max(egui::pos2(full.min.x, safe.max.y), full.max),
                0.0,
                bar,
            );
        }
        if l > 0.0 {
            painter.rect_filled(
                egui::Rect::from_min_max(full.min, egui::pos2(safe.min.x, full.max.y)),
                0.0,
                bar,
            );
        }
        if r > 0.0 {
            painter.rect_filled(
                egui::Rect::from_min_max(egui::pos2(safe.max.x, full.min.y), full.max),
                0.0,
                bar,
            );
        }
        ui.set_clip_rect(safe);
    }

    /// The rect left free by the system bars, in egui points.
    fn safe_rect(&self, ui: &egui::Ui) -> egui::Rect {
        let (left_dp, top_dp, right_dp, bottom_dp, ime_dp) = insets::current();
        let scale = (ui.ctx().pixels_per_point() / insets::display_scale().unwrap_or(1.0)).max(0.1);
        let full = ui.max_rect();
        egui::Rect::from_min_max(
            egui::pos2(full.min.x + left_dp / scale, full.min.y + top_dp / scale),
            egui::pos2(
                full.max.x - right_dp / scale,
                full.max.y - (bottom_dp + ime_dp) / scale,
            ),
        )
    }
}

#[cfg(not(target_os = "android"))]
impl DeckAndroidApp {
    fn apply_mobile_chrome(&self, _ctx: &egui::Context, _ui: &mut egui::Ui) {}

    fn safe_rect(&self, ui: &egui::Ui) -> egui::Rect {
        ui.max_rect()
    }
}

#[cfg(target_os = "android")]
fn drain_ime_queue(raw: &mut egui::RawInput) {
    if !OVERLAY.load(Ordering::SeqCst) && !IME_COMMIT.load(Ordering::SeqCst) {
        return;
    }
    if IME_COMMIT.load(Ordering::SeqCst) {
        let overlay = bridge::ime_poll();
        commit_diff(raw, &overlay);
        IME_COMMIT.store(false, Ordering::SeqCst);
        return;
    }
    let overlay = bridge::ime_poll();
    commit_diff(raw, &overlay);
}

#[cfg(target_os = "android")]
fn commit_diff(raw: &mut egui::RawInput, overlay: &str) {
    let mut sent = IME_TEXT.lock().unwrap_or_else(|e| e.into_inner());
    raw.events
        .extend(ime_text::events(&mut sent, overlay, bridge::ime_take_deletes()));
}

#[cfg(target_os = "android")]
fn inject_double_click(raw: &mut egui::RawInput) {
    let Some(pos) = DOUBLE_CLICK
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .take()
    else {
        return;
    };
    use egui::{Event, Modifiers, PointerButton};
    raw.events.push(Event::PointerMoved(pos));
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

#[cfg(target_os = "android")]
fn inject_right_click(raw: &mut egui::RawInput) {
    let Some(pos) = RIGHT_CLICK.lock().unwrap_or_else(|e| e.into_inner()).take() else {
        return;
    };
    use egui::{Event, Modifiers, PointerButton};
    raw.events.push(Event::PointerMoved(pos));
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

#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
fn android_main(app: winit::platform::android::activity::AndroidApp) {
    static STARTED: AtomicBool = AtomicBool::new(false);
    if STARTED.swap(true, Ordering::SeqCst) {
        std::process::exit(0);
    }
    insets::init(&app);
    deckcraft_ui_egui::set_touch_ui(true);
    let _ = deckcraft_ui_egui::ribbon::fonts::ADD_FONT.set(|| {
        FONT_PICK.store(true, Ordering::SeqCst);
        bridge::launch_open(fonts::MIMES);
    });
    deckcraft_ui_egui::set_tablet_ui(insets::is_tablet());
    bridge::init(&app);
    if let Some(home) = app.internal_data_path() {
        unsafe { std::env::set_var("HOME", &home) };
        fonts::install();
    }
    let lib = app
        .external_data_path()
        .or_else(|| app.internal_data_path())
        .map(|p| p.join("presentations"));
    if let Some(dir) = lib {
        std::fs::create_dir_all(&dir).ok();
        LIB_DIR.set(dir).ok();
    }
    if let Some((name, bytes, uri)) = bridge::inbound_share() {
        EARLY_SHARES
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .push((name, bytes, uri));
    }
    let options = eframe::NativeOptions {
        android_app: Some(app),
        // wgpu by default; RUSTINA_GLES=1 forces GLES for devices whose Vulkan driver is broken
        // (also how the app runs on emulators, which have no working Vulkan).
        renderer: if std::env::var_os("RUSTINA_GLES").is_some() || bridge::prop_gles() {
            eframe::Renderer::Glow
        } else {
            eframe::Renderer::Wgpu
        },
        ..Default::default()
    };
    // Logged, not discarded: a failed start otherwise exits 0 and looks like a clean quit.
    let started = eframe::run_native(
        "Rustina Slides",
        options,
        Box::new(|cc| Ok(Box::new(DeckAndroidApp::new(cc)))),
    );
    if let Err(e) = started {
        log::error!("run_native failed: {e}");
    }
    std::process::exit(0);
}
