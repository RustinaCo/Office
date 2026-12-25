//! WordCraft on Android: the same engine (`wordcraft-engine`) and the same egui
//! frontend (`wordcraft-ui-egui`) as the desktop app, driven by eframe's Android
//! (NativeActivity) backend and `craft::host` platform traits.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, LazyLock, Mutex, OnceLock};

use craft::host::{
    FileError, FileFilter, Files, Host, PendingPick, PickId, PickKind, PickRequest, Picked, Wake,
    WriteIntent,
};
use craft::platform::clipboard::{
    Clipboard, ClipboardBackend, ClipboardError, ClipboardImage, Flavor, TEXT,
};
use craft::platform::open::{DroppedFile, FileIntake, IntakeSender};
use craft::settings::{LegacyFile, Location, OpenOptions, SettingsStore, SharedSettings, Source};
use craft::ui::InstallSpec;
use craft::ui::shell::embed;
use craft::window::system::NoWindows;
use wordcraft_engine::Session;
use wordcraft_ui_egui::prefs::{Prefs, legacy_ui_json_slots};
use wordcraft_ui_egui::{Services, WordApp};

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

/// The phone's touch interface size: 135 % of display scale so touch controls match the sibling apps.
#[cfg(target_os = "android")]
const TOUCH_INTERFACE_SCALE_PERCENT: u16 = 135;
#[cfg(target_os = "android")]
const TOUCH_DISPLAY_SCALE: f32 = 2.0;

#[cfg(target_os = "android")]
static LIB_DIR: OnceLock<PathBuf> = OnceLock::new();
static CTX_WAKE: OnceLock<egui::Context> = OnceLock::new();
#[cfg(target_os = "android")]
static INTAKE_SENDER: OnceLock<IntakeSender> = OnceLock::new();
#[cfg(target_os = "android")]
static EARLY_SHARES: Mutex<Vec<(String, Vec<u8>)>> = Mutex::new(Vec::new());

/// The IME overlay is focused for the document.
#[cfg(target_os = "android")]
static OVERLAY: AtomicBool = AtomicBool::new(false);
/// Last applied system-bar theme + whether it was applied yet.
#[cfg(target_os = "android")]
static BARS_DARK: AtomicBool = AtomicBool::new(false);
#[cfg(target_os = "android")]
static BARS_SET: AtomicBool = AtomicBool::new(false);
#[cfg(target_os = "android")]
static FRAMES: AtomicU64 = AtomicU64::new(0);

/// Long-press-to-select-word tracking: (touch id, press pos in points, start).
#[cfg(target_os = "android")]
static LONG_PRESS: Mutex<Option<(egui::TouchId, egui::Pos2, std::time::Instant)>> =
    Mutex::new(None);
#[cfg(target_os = "android")]
static DOUBLE_CLICK: Mutex<Option<egui::Pos2>> = Mutex::new(None);
#[cfg(target_os = "android")]
const LONG_PRESS_MS: u128 = 550;
#[cfg(target_os = "android")]
const LONG_PRESS_SLOP: f32 = 12.0;

#[cfg(target_os = "android")]
static MIRRORS: LazyLock<Mutex<Vec<Mirror>>> = LazyLock::new(|| {
    let saved: HashMap<PathBuf, String> =
        settings_dir().and_then(|dir| std::fs::read(dir.join("saf_map.json")).ok()).and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default();
    Mutex::new(
        saved
            .into_iter()
            .filter(|(library, _)| library.exists())
            .map(|(library, uri)| Mirror { stamp: file_stamp(&library), library, uri })
            .collect(),
    )
});

#[cfg(target_os = "android")]
/// The app's own copy of a file the user picked, and the file itself. Kept between runs, so a document opened
/// from the recent list still saves to the user's file.
struct Mirror {
    library: PathBuf,
    uri: String,
    stamp: (u64, u64),
}

#[cfg(target_os = "android")]
fn file_stamp(path: &Path) -> (u64, u64) {
    match std::fs::metadata(path).and_then(|m| m.modified()) {
        Ok(t) => (
            std::fs::metadata(path).map(|m| m.len()).unwrap_or(0),
            t.duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_millis() as u64)
                .unwrap_or(0),
        ),
        Err(_) => (0, 0),
    }
}

#[cfg(target_os = "android")]
fn remember_mirror(library: &Path, uri: String) {
    let mut mirrors = MIRRORS.lock().unwrap_or_else(|e| e.into_inner());
    mirrors.retain(|m| m.library != library);
    mirrors.push(Mirror { stamp: file_stamp(library), library: library.to_path_buf(), uri });
    let raw: HashMap<&Path, &str> = mirrors.iter().map(|m| (m.library.as_path(), m.uri.as_str())).collect();
    if let (Some(dir), Ok(json)) = (settings_dir(), serde_json::to_vec(&raw)) {
        let _ = std::fs::create_dir_all(&dir);
        let _ = std::fs::write(dir.join("saf_map.json"), json);
    }
}

/// Hands each copy the app has written since the last pass on to the user's file. Returns the name of one that could
/// not be written.
#[cfg(target_os = "android")]
fn mirror_tick() -> Option<String> {
    let mut failed = None;
    for m in MIRRORS.lock().unwrap_or_else(|e| e.into_inner()).iter_mut() {
        let now = file_stamp(&m.library);
        if now == m.stamp || now == (0, 0) {
            continue;
        }
        m.stamp = now;
        if !std::fs::read(&m.library).is_ok_and(|bytes| bridge::write_uri(&m.uri, &bytes)) {
            failed = m.library.file_name().map(|n| n.to_string_lossy().into_owned());
        }
    }
    failed
}

#[cfg(target_os = "android")]
fn settings_dir() -> Option<PathBuf> {
    if std::env::var_os("WORDCRAFT_NO_PREFS").is_some() {
        return None;
    }
    std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config").join("wordcraft"))
}

#[cfg(not(target_os = "android"))]
fn settings_dir() -> Option<PathBuf> {
    None
}

enum ActivePick {
    Open(PickId),
    /// A new file to write, by the name asked for.
    Save { id: PickId, name: String },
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
        if matches!(request.kind, PickKind::Save) {
            let mut name = request.file_name.clone().unwrap_or_else(|| "Document1.docx".to_string());
            if let (None, Some(ext)) = (Path::new(&name).extension(), &request.suggested_extension) {
                name = format!("{name}.{ext}");
            }
            let ext = Path::new(&name).extension().and_then(|e| e.to_str()).unwrap_or_default().to_ascii_lowercase();
            bridge::launch_create(mime_for_ext(&ext), &name);
            self.state.lock().unwrap_or_else(|e| e.into_inner()).active = Some(ActivePick::Save { id, name });
            return id;
        }
        #[cfg(target_os = "android")]
        {
            let mimes = open_mimes(&request.filters, &request.purpose);
            {
                let mut st = self.state.lock().unwrap_or_else(|e| e.into_inner());
                st.active = Some(ActivePick::Open(id));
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
            Some(ActivePick::Open(pid)) | Some(ActivePick::Save { id: pid, .. }) if pid == id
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

    /// Only for hosts whose browser saves, which this is not ([`Files::browser_saves`]).
    fn save(&self, request: PickRequest, _bytes: Vec<u8>) -> PickId {
        self.pick(request)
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
        return "font/*,application/x-font-ttf,application/x-font-otf,application/font-sfnt,application/vnd.ms-opentype,application/octet-stream".into();
    }
    if filters.iter().any(|f| {
        f.extensions
            .iter()
            .any(|e| e == "png" || e == "jpg" || e == "jpeg")
    }) {
        return "image/*".into();
    }
    "application/vnd.openxmlformats-officedocument.wordprocessingml.document,application/msword,application/vnd.oasis.opendocument.text,application/rtf,text/rtf,text/markdown,text/html,text/plain,application/zip,application/octet-stream".into()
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
        "docx" => "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
        "doc" => "application/msword",
        "odt" => "application/vnd.oasis.opendocument.text",
        "rtf" => "application/rtf",
        "md" => "text/markdown",
        "txt" => "text/plain",
        "html" | "htm" => "text/html",
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        _ => "application/octet-stream",
    }
}

pub struct WordAndroidApp {
    app: WordApp,
    settings: SharedSettings<Prefs>,
    files_state: Arc<Mutex<AndroidFilesState>>,
    #[cfg_attr(not(target_os = "android"), allow(dead_code))]
    intake_sender: IntakeSender,
    /// This pass began on the start screen.
    #[cfg_attr(not(target_os = "android"), allow(dead_code))]
    on_start: std::cell::Cell<bool>,
}

impl WordAndroidApp {
    pub fn new(cc: &eframe::CreationContext) -> Self {
        let ctx = cc.egui_ctx.clone();
        let _ = CTX_WAKE.set(ctx.clone());

        let dir = settings_dir();
        let mut options = match &dir {
            Some(d) => OpenOptions::new(Location::Dir(d.clone())).legacy(vec![LegacyFile {
                paths: vec![d.join("ui.json")],
                parse: legacy_ui_json_slots,
            }]),
            None => OpenOptions::new(Location::Memory),
        };
        options = options.debounce(std::time::Duration::ZERO);
        let (store, report) = SettingsStore::<Prefs>::open_with(options);
        let settings = SharedSettings::new(store);
        let first_run = matches!(report.source, Source::Defaults);

        #[cfg(target_os = "android")]
        {
            let mut st = settings.lock();
            let tablet = insets::is_tablet();
            if first_run {
                st.update(|prefs| {
                    // Expanded by default: a collapsed ribbon hides every tool, and on a phone
                    // there is no obvious way back to it.
                    prefs.ribbon_collapsed = false;
                    if let Some(size) = touch_interface_size() {
                        prefs.interface_size = size;
                    }
                });
            } else if !tablet
                && st.get().interface_size.percent() == Some(TOUCH_INTERFACE_SCALE_PERCENT)
                && let Some(size) = touch_interface_size()
            {
                st.update(|prefs| {
                    prefs.interface_size = size;
                });
            }
        }
        #[cfg(not(target_os = "android"))]
        let _ = first_run;

        let lang = wordcraft_ui_egui::i18n::Lang::from_pref(&settings.lock().get().language);
        let spec = InstallSpec::new(
            craft::host::target::ShellInfo::current(),
            Arc::new(NoWindows),
        )
        .app_id("wordcraft")
        .clipboard(Clipboard::new(AndroidClipboard));
        if let Err(e) = embed::install(&ctx, spec, &wordcraft_ui_egui::ui_fonts(lang)) {
            log::error!("word-android: embed::install failed: {e:?}");
        }
        #[cfg(target_os = "android")]
        ctx.add_plugin(ime_text::TakeRequest);

        let files_state = Arc::new(Mutex::new(AndroidFilesState::default()));
        let files: Arc<dyn Files> = Arc::new(AndroidFiles::new(files_state.clone()));

        let host = Arc::new(
            Host::builder(wordcraft_ui_egui::APP)
                .i18n(wordcraft_ui_egui::i18n::catalogs())
                .files(files)
                .settings(Arc::new(settings.clone()))
                .lang(lang.craft_lang())
                .build(),
        );

        let (intake, sender) = FileIntake::new(Wake::new(|| {
            if let Some(c) = CTX_WAKE.get() {
                c.request_repaint();
            }
        }));
        #[cfg(target_os = "android")]
        {
            let _ = INTAKE_SENDER.set(sender.clone());
            let mut shares = EARLY_SHARES.lock().unwrap_or_else(|e| e.into_inner());
            if !shares.is_empty() {
                let dropped: Vec<DroppedFile> = shares
                    .drain(..)
                    .map(|(name, bytes)| DroppedFile {
                        path: None,
                        name,
                        bytes: Some(Arc::from(bytes)),
                        handle: None,
                    })
                    .collect();
                sender.dropped(dropped);
            }
        }

        let region = wordcraft_ui_egui::i18n::system_region();
        let mut session = Session::new(wordcraft_engine::doc::Document::new());
        session.system_region = region;
        let doc = session.normal_document();
        session.set_document(doc);

        let services = Services {
            intake: Some(intake),
            refresh_user_fonts: Some(Box::new({
                let ctx = ctx.clone();
                move || {
                    craft::font_manager::Catalog::global().rescan();
                    ctx.request_repaint();
                }
            })),
            ..Services::default()
        };

        #[allow(unused_mut)]
        let mut app = WordApp::new(session, services)
            .with_host(host)
            .with_settings(settings.clone());
        // A phone shows the page as wide as the screen, without the rulers' share of it.
        #[cfg(target_os = "android")]
        if !insets::is_tablet() {
            let _ = app.run("view.pageWidth", serde_json::json!({}));
            let _ = app.run("view.ruler", serde_json::json!({"value": false}));
        }

        // File › Options opens on its list of pages.
        app.ui.options_pane.clear();
        Self {
            app,
            settings,
            files_state,
            intake_sender: sender,
            on_start: Default::default(),
        }
    }
}

#[cfg(target_os = "android")]
fn touch_interface_size() -> Option<wordcraft_ui_egui::theme::InterfaceSize> {
    let scale = f64::from(insets::display_scale().unwrap_or(TOUCH_DISPLAY_SCALE));
    let pct = if insets::is_tablet() {
        105
    } else {
        TOUCH_INTERFACE_SCALE_PERCENT
    };
    wordcraft_ui_egui::theme::InterfaceSize::from_percent(scale * f64::from(pct))
}

impl eframe::App for WordAndroidApp {
    fn logic(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        #[cfg(target_os = "android")]
        {
            self.poll_picker();
            if let Some((name, _uri, bytes)) = bridge::inbound_share() {
                wordcraft_ui_egui::start::dismiss();
                self.intake_sender.dropped(vec![DroppedFile {
                    path: None,
                    name,
                    bytes: Some(Arc::from(bytes)),
                    handle: None,
                }]);
            }
            if let Some(name) = mirror_tick() {
                self.app.status(format!("Couldn't write to {name}. Use File › Save As to save it somewhere else."));
            }
        }
        self.app.logic(ctx);
        self.settings.lock().tick(std::time::Instant::now());
    }

    fn raw_input_hook(&mut self, ctx: &egui::Context, raw: &mut egui::RawInput) {
        #[cfg(target_os = "android")]
        for ev in &mut raw.events {
            if let egui::Event::Key { key, .. } = ev
                && *key == egui::Key::BrowserBack
            {
                *key = egui::Key::Escape;
            }
        }
        #[cfg(target_os = "android")]
        insets::cover(ctx, raw);
        embed::before_input(ctx, |out| self.app.frame_input(out));
        #[cfg(target_os = "android")]
        {
            drain_ime_queue(raw);
            let covered = self.app.ui.backstage;
            let row = wordcraft_ui_egui::phone_ribbon::row();
            let started = !wordcraft_ui_egui::start::active();
            if touch_scroll::feed(raw, |pos| {
                touch_scroll::axis_at(ctx, pos, row, covered).filter(|_| started)
            }) {
                ctx.request_repaint();
            }
            inject_double_click(raw);
        }
        #[cfg(not(target_os = "android"))]
        let _ = raw;
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        // The tap that leaves the start screen is not one on the text behind it.
        // (The pass may run twice on one input.)
        if ctx.current_pass_index() == 0 {
            self.on_start.set(wordcraft_ui_egui::start::active());
        }
        self.apply_mobile_chrome(&ctx, ui);
        // `egui::Panel` only moves the parent's cursor, but the shell lays out from
        // `ui.max_rect()`, so the app must be handed the safe rect explicitly.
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
                | wordcraft_ui_egui::phone_ribbon::take_hide_keyboard();
            self.ime_poll_overlay(&ctx, closed);
            self.track_long_press(&ctx);
        }
    }
}

#[cfg(target_os = "android")]
static IME_TEXT: Mutex<String> = Mutex::new(String::new());
#[cfg(target_os = "android")]
static IME_COMMIT: AtomicBool = AtomicBool::new(false);

#[cfg(target_os = "android")]
impl WordAndroidApp {
    fn ime_poll_overlay(&self, ctx: &egui::Context, closed: bool) {
        static GATE: Mutex<ime_text::Gate> = Mutex::new(ime_text::Gate::new());
        let field = ime_text::field();
        let ime_active = field.is_some();
        wordcraft_ui_egui::set_ime_up(insets::current_all().4 > 0.0);
        let (tap, now) = ctx.input(|i| {
            let tap = i.pointer.any_click().then(|| i.pointer.interact_pos()).flatten();
            (tap.filter(|_| !self.on_start.get()), i.time)
        });
        let wanted = GATE
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .wants(field, tap, closed, now);
        if wanted && !OVERLAY.load(Ordering::SeqCst) {
            // Seed surrounding text context when collapsed at paragraph end so
            // Gboard Persian ZWNJ/autocorrect and backspace work naturally.
            let seed = if self.app.session.sel.is_collapsed() {
                let focus = &self.app.session.sel.focus;
                self.app
                    .session
                    .doc
                    .para_at(focus)
                    .filter(|p| focus.off == p.text.len())
                    .map(|p| {
                        let chars: Vec<char> = p.text.chars().collect();
                        let start = chars.len().saturating_sub(120);
                        chars[start..].iter().collect::<String>()
                    })
                    .unwrap_or_default()
            } else {
                String::new()
            };
            bridge::ime_focus(&seed);
            *IME_TEXT.lock().unwrap_or_else(|e| e.into_inner()) = seed;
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
        if !editing {
            *LONG_PRESS.lock().unwrap_or_else(|e| e.into_inner()) = None;
            return;
        }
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
            *DOUBLE_CLICK.lock().unwrap_or_else(|e| e.into_inner()) = Some(*pos);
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
            let mut st = self.files_state.lock().unwrap_or_else(|e| e.into_inner());
            if let Some(active) = st.active.take() {
                let id = match active {
                    ActivePick::Open(id) | ActivePick::Save { id, .. } => id,
                };
                st.pending_order.retain(|(pid, _)| *pid != id);
                st.answers.insert(id.0, Picked::Cancelled);
            }
            return;
        }
        if let Some((name, saf_uri, bytes)) = bridge::take_open() {
            let mut staged_path: Option<PathBuf> = None;
            if let Some(dir) = LIB_DIR.get() {
                let _ = std::fs::create_dir_all(dir);
                let p = Path::new(&name);
                let ext = p.extension().and_then(|e| e.to_str()).unwrap_or("docx");
                let stem = p
                    .file_stem()
                    .and_then(|s| s.to_str())
                    .map(sanitize_stem)
                    .filter(|s| !s.is_empty())
                    .unwrap_or_else(|| "Document".into());
                let library = unique_path(dir, &stem, ext);
                if std::fs::write(&library, &bytes).is_ok() {
                    if let Some(uri) = saf_uri {
                        remember_mirror(&library, uri);
                    }
                    staged_path = Some(library);
                }
            }
            let mut st = self.files_state.lock().unwrap_or_else(|e| e.into_inner());
            if let Some(ActivePick::Open(id)) = st.active.take() {
                st.pending_order.retain(|(pid, _)| *pid != id);
                if let Some(path) = staged_path {
                    st.answers.insert(id.0, Picked::Paths(vec![path]));
                } else {
                    st.answers
                        .insert(id.0, Picked::Contents(vec![(name, bytes)]));
                }
            } else {
                drop(st);
                self.intake_sender.dropped(vec![DroppedFile {
                    path: staged_path,
                    name,
                    bytes: Some(Arc::from(bytes)),
                    handle: None,
                }]);
            }
            return;
        }
        if let Some((uri, chosen)) = bridge::take_create_uri() {
            let mut st = self.files_state.lock().unwrap_or_else(|e| e.into_inner());
            if let (Some(ActivePick::Save { id, name }), Some(dir)) = (st.active.take(), LIB_DIR.get()) {
                st.pending_order.retain(|(pid, _)| *pid != id);
                let _ = std::fs::create_dir_all(dir);
                let asked = Path::new(&name);
                // The name the user gave it; the type is the one asked for where the picker left it out.
                let chosen = Path::new(if chosen.is_empty() { &name } else { &chosen });
                let ext = chosen.extension().or(asked.extension()).and_then(|e| e.to_str()).unwrap_or_default();
                let stem = chosen.file_stem().and_then(|s| s.to_str()).map(sanitize_stem).unwrap_or_default();
                // The app writes its own copy, whose every write goes on to the file the user made.
                let library = unique_path(dir, if stem.is_empty() { "Document" } else { &stem }, ext);
                remember_mirror(&library, uri);
                st.answers.insert(id.0, Picked::Saved { path: library, file_type: None });
            }
        }
    }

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
        let bar = if ui.style().visuals.dark_mode {
            egui::Color32::BLACK
        } else {
            egui::Color32::WHITE
        };
        let (left_dp, top_dp, right_dp, bottom_dp, ime_bottom_dp) = insets::current_all();
        let zoom = (ctx.pixels_per_point()
            / insets::display_scale().unwrap_or(TOUCH_DISPLAY_SCALE))
        .max(0.1);
        let frame = egui::Frame::NONE.fill(bar);
        egui::Panel::top("word_android_safe_top")
            .exact_size(top_dp / zoom)
            .frame(frame)
            .show_separator_line(false)
            .resizable(false)
            .show(ui, |_ui| {});
        egui::Panel::bottom("word_android_safe_bottom")
            .exact_size((bottom_dp + ime_bottom_dp) / zoom)
            .frame(frame)
            .show_separator_line(false)
            .resizable(false)
            .show(ui, |_ui| {});
        if left_dp > 0.5 {
            egui::Panel::left("word_android_safe_left")
                .exact_size(left_dp / zoom)
                .frame(frame)
                .show_separator_line(false)
                .resizable(false)
                .show(ui, |_ui| {});
        }
        if right_dp > 0.5 {
            egui::Panel::right("word_android_safe_right")
                .exact_size(right_dp / zoom)
                .frame(frame)
                .show_separator_line(false)
                .resizable(false)
                .show(ui, |_ui| {});
        }
    }
}

#[cfg(not(target_os = "android"))]
impl WordAndroidApp {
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
#[unsafe(no_mangle)]
fn android_main(app: winit::platform::android::activity::AndroidApp) {
    static STARTED: AtomicBool = AtomicBool::new(false);
    if STARTED.swap(true, Ordering::SeqCst) {
        std::process::exit(0);
    }
    seccomp::install();
    insets::init(&app);
    wordcraft_ui_egui::set_touch_ui(true);
    wordcraft_ui_egui::set_tablet_ui(insets::is_tablet());
    bridge::init(&app);
    if let Some(home) = app.internal_data_path() {
        unsafe { std::env::set_var("HOME", &home) };
        fonts::install();
        // The font lists read the catalog, which knows no folders of its own on Android. Fonts the
        // user adds are kept in the second folder.
        let added = home.join("fonts");
        wordcraft_fonts::FontDb::global().load_user_fonts(&added);
        craft::font_manager::Catalog::global().set_app_dirs(vec![home.join(".fonts"), added]);
    }
    let lib = app
        .external_data_path()
        .or_else(|| app.internal_data_path())
        .map(|p| p.join("documents"));
    if let Some(dir) = lib {
        std::fs::create_dir_all(&dir).ok();
        LIB_DIR.set(dir).ok();
    }
    if let Some((name, _uri, bytes)) = bridge::inbound_share() {
        wordcraft_ui_egui::start::dismiss();
        EARLY_SHARES
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .push((name, bytes));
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
        "Rustina Write",
        options,
        Box::new(|cc| Ok(Box::new(WordAndroidApp::new(cc)))),
    );
    if let Err(e) = started {
        log::error!("run_native failed: {e}");
    }
    std::process::exit(0);
}
