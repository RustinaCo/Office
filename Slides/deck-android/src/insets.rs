//! Android system-bar insets in dp, read once at startup over JNI.
//!
//! winit 0.30 has no safe-area API on Android, so we ask the platform directly:
//! `decorView.rootWindowInsets` (API 30+) with a `status_bar_height` /
//! `navigation_bar_height` dimen fallback (API 29). Failures also fall back to
//! conservative dp constants — a slightly tall spacer beats content under the
//! status bar.

use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};

use jni::objects::{JObject, JValue};
use jni::sys::jint;
use jni::{Env, jni_sig, jni_str};
use winit::platform::android::activity::AndroidApp;

const FALLBACK_TOP_DP: f32 = 28.0;
const FALLBACK_BOTTOM_DP: f32 = 48.0;

static LEFT_BITS: AtomicU32 = AtomicU32::new(0.0f32.to_bits());
static TOP_BITS: AtomicU32 = AtomicU32::new(FALLBACK_TOP_DP.to_bits());
static RIGHT_BITS: AtomicU32 = AtomicU32::new(0.0f32.to_bits());
static BOTTOM_BITS: AtomicU32 = AtomicU32::new(FALLBACK_BOTTOM_DP.to_bits());
static IME_BOTTOM_BITS: AtomicU32 = AtomicU32::new(0.0f32.to_bits());
static SCALE_BITS: AtomicU32 = AtomicU32::new(0.0f32.to_bits());
static TABLET_8_INCH: AtomicBool = AtomicBool::new(false);

/// The display's dp scale (DisplayMetrics.density), once a JNI read has stored it.
pub fn display_scale() -> Option<f32> {
    let scale = f32::from_bits(SCALE_BITS.load(Ordering::Relaxed));
    (scale.is_finite() && scale > 0.0).then_some(scale)
}

pub fn is_tablet() -> bool {
    TABLET_8_INCH.load(Ordering::Relaxed)
}

fn store(left_dp: f32, top_dp: f32, right_dp: f32, bottom_dp: f32, ime_dp: f32) {
    LEFT_BITS.store(left_dp.to_bits(), Ordering::Relaxed);
    TOP_BITS.store(top_dp.to_bits(), Ordering::Relaxed);
    RIGHT_BITS.store(right_dp.to_bits(), Ordering::Relaxed);
    BOTTOM_BITS.store(bottom_dp.to_bits(), Ordering::Relaxed);
    IME_BOTTOM_BITS.store(ime_dp.to_bits(), Ordering::Relaxed);
}

/// Current insets in dp `(left, top, right, bottom, ime_bottom)`.
pub fn current() -> (f32, f32, f32, f32, f32) {
    (
        f32::from_bits(LEFT_BITS.load(Ordering::Relaxed)),
        f32::from_bits(TOP_BITS.load(Ordering::Relaxed)),
        f32::from_bits(RIGHT_BITS.load(Ordering::Relaxed)),
        f32::from_bits(BOTTOM_BITS.load(Ordering::Relaxed)),
        f32::from_bits(IME_BOTTOM_BITS.load(Ordering::Relaxed)),
    )
}

/// Live refresh from the already-running activity (called periodically / when insets change).
/// Reads the live insets; call once per frame. Returns whether the user has just closed the
/// keyboard. Neither that nor the bars settling after a rotation sends the app an event, so while
/// either can happen (`typing`, or shortly after a resize) this keeps a slow frame coming.
pub fn poll(ctx: &egui::Context, typing: bool) -> bool {
    static SETTLE: AtomicU32 = AtomicU32::new(0);
    static WIDTH: AtomicU32 = AtomicU32::new(0);
    let before = current();
    if let Some((l, t, r, b, ime)) = crate::bridge::system_insets() {
        refresh(l, t, r, b, ime);
    }
    let now = current();
    let width = ctx.viewport_rect().width().to_bits();
    if WIDTH.swap(width, Ordering::Relaxed) != width {
        SETTLE.store(6, Ordering::Relaxed);
    }
    let settling = SETTLE.load(Ordering::Relaxed);
    if settling > 0 {
        SETTLE.store(settling - 1, Ordering::Relaxed);
    }
    if now != before {
        ctx.request_repaint();
    } else if typing || now.4 > 0.0 || settling > 0 {
        ctx.request_repaint_after(std::time::Duration::from_millis(120));
    }
    before.4 > 0.0 && now.4 <= 0.0
}

pub fn refresh(left_dp: f32, top_dp: f32, right_dp: f32, bottom_dp: f32, ime_dp: f32) {
    if (0.0..200.0).contains(&left_dp)
        && (0.0..200.0).contains(&top_dp)
        && (0.0..200.0).contains(&right_dp)
        && (0.0..200.0).contains(&bottom_dp)
        && (0.0..900.0).contains(&ime_dp)
    {
        store(left_dp, top_dp, right_dp, bottom_dp, ime_dp);
    }
}

/// One-shot query; called from `android_main` before the event loop starts.
pub fn init(app: &AndroidApp) {
    let vm = unsafe { jni::JavaVM::from_raw(app.vm_as_ptr() as *mut jni::sys::JavaVM) };
    let activity_raw = app.activity_as_ptr() as jni::sys::jobject;
    let outcome: Result<Option<(f32, f32, f32, f32)>, jni::errors::Error> = vm
        .attach_current_thread(|env: &mut Env| {
            let activity = unsafe { JObject::from_raw(env, activity_raw) };
            let found =
                try_window_insets(env, &activity).or_else(|| try_dimen_fallback(env, &activity));
            if found.is_none() {
                env.exception_clear();
            }
            Ok(found)
        });
    match outcome {
        Ok(Some((left, top, right, bottom))) => {
            eprintln!(
                "deck-android: system insets L={left:.1} T={top:.1} R={right:.1} B={bottom:.1}"
            );
            store(left, top, right, bottom, 0.0);
        }
        _ => eprintln!("deck-android: inset query failed, using fallback dp"),
    }
}

/// API 30+: decorView.rootWindowInsets.getInsetsIgnoringVisibility(systemBars() | displayCutout()).
fn try_window_insets(env: &mut Env, activity: &JObject) -> Option<(f32, f32, f32, f32)> {
    let window = env
        .call_method(
            activity,
            jni_str!("getWindow"),
            jni_sig!("()Landroid/view/Window;"),
            &[],
        )
        .ok()?
        .l()
        .ok()?;
    let decor = env
        .call_method(
            &window,
            jni_str!("getDecorView"),
            jni_sig!("()Landroid/view/View;"),
            &[],
        )
        .ok()?
        .l()
        .ok()?;
    let insets = env
        .call_method(
            &decor,
            jni_str!("getRootWindowInsets"),
            jni_sig!("()Landroid/view/WindowInsets;"),
            &[],
        )
        .ok()?
        .l()
        .ok()?;
    if insets.as_raw().is_null() {
        return None;
    }
    let bars_class = env
        .find_class(jni_str!("android/view/WindowInsets$Type"))
        .ok()?;
    let bars = env
        .call_static_method(&bars_class, jni_str!("systemBars"), jni_sig!("()I"), &[])
        .ok()?
        .i()
        .ok()?;
    let cutout = env
        .call_static_method(&bars_class, jni_str!("displayCutout"), jni_sig!("()I"), &[])
        .ok()
        .and_then(|v| v.i().ok())
        .unwrap_or(0);
    let sys = env
        .call_method(
            &insets,
            jni_str!("getInsetsIgnoringVisibility"),
            jni_sig!("(I)Landroid/graphics/Insets;"),
            &[JValue::Int(bars | cutout)],
        )
        .ok()?
        .l()
        .ok()?;
    let left_px: jint = env
        .get_field(&sys, jni_str!("left"), jni_sig!("I"))
        .ok()?
        .i()
        .ok()?;
    let top_px: jint = env
        .get_field(&sys, jni_str!("top"), jni_sig!("I"))
        .ok()?
        .i()
        .ok()?;
    let right_px: jint = env
        .get_field(&sys, jni_str!("right"), jni_sig!("I"))
        .ok()?
        .i()
        .ok()?;
    let bottom_px: jint = env
        .get_field(&sys, jni_str!("bottom"), jni_sig!("I"))
        .ok()?
        .i()
        .ok()?;
    let density = display_density(env, activity)?;
    Some((
        left_px as f32 / density,
        top_px as f32 / density,
        right_px as f32 / density,
        bottom_px as f32 / density,
    ))
}

/// API 24-29 fallback: android dimens `status_bar_height` / `navigation_bar_height`.
fn try_dimen_fallback(env: &mut Env, activity: &JObject) -> Option<(f32, f32, f32, f32)> {
    let resources = env
        .call_method(
            activity,
            jni_str!("getResources"),
            jni_sig!("()Landroid/content/res/Resources;"),
            &[],
        )
        .ok()?
        .l()
        .ok()?;
    let px = |env: &mut Env, name: &str| -> Option<jint> {
        let jname = env.new_string(name).ok()?;
        let jdimen = env.new_string("dimen").ok()?;
        let jpkg = env.new_string("android").ok()?;
        let id: jint = env
            .call_method(
                &resources,
                jni_str!("getIdentifier"),
                jni_sig!("(Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;)I"),
                &[
                    JValue::from(&jname),
                    JValue::from(&jdimen),
                    JValue::from(&jpkg),
                ],
            )
            .ok()?
            .i()
            .ok()?;
        if id == 0 {
            return None;
        }
        env.call_method(
            &resources,
            jni_str!("getDimensionPixelSize"),
            jni_sig!("(I)I"),
            &[JValue::Int(id)],
        )
        .ok()?
        .i()
        .ok()
    };
    let density = display_density(env, activity)?;
    Some((
        0.0,
        px(env, "status_bar_height")? as f32 / density,
        0.0,
        px(env, "navigation_bar_height")? as f32 / density,
    ))
}

fn display_density(env: &mut Env, activity: &JObject) -> Option<f32> {
    let resources = env
        .call_method(
            activity,
            jni_str!("getResources"),
            jni_sig!("()Landroid/content/res/Resources;"),
            &[],
        )
        .ok()?
        .l()
        .ok()?;
    let metrics = env
        .call_method(
            &resources,
            jni_str!("getDisplayMetrics"),
            jni_sig!("()Landroid/util/DisplayMetrics;"),
            &[],
        )
        .ok()?
        .l()
        .ok()?;
    let density = env
        .get_field(&metrics, jni_str!("density"), jni_sig!("F"))
        .ok()?
        .f()
        .ok()?;
    if density.is_finite() && density > 0.0 {
        SCALE_BITS.store(density.to_bits(), Ordering::Relaxed);
    }
    if let (Ok(w), Ok(h), Ok(xdpi), Ok(ydpi)) = (
        env.get_field(&metrics, jni_str!("widthPixels"), jni_sig!("I"))
            .and_then(|v| v.i()),
        env.get_field(&metrics, jni_str!("heightPixels"), jni_sig!("I"))
            .and_then(|v| v.i()),
        env.get_field(&metrics, jni_str!("xdpi"), jni_sig!("F"))
            .and_then(|v| v.f()),
        env.get_field(&metrics, jni_str!("ydpi"), jni_sig!("F"))
            .and_then(|v| v.f()),
    ) && xdpi > 50.0
        && ydpi > 50.0
        && density > 0.1
    {
        let diag_in = ((w as f32 / xdpi).powi(2) + (h as f32 / ydpi).powi(2)).sqrt();
        let sw_dp = (w.min(h) as f32) / density;
        TABLET_8_INCH.store(
            (diag_in >= 7.8 && sw_dp >= 540.0) || sw_dp >= 600.0,
            Ordering::Relaxed,
        );
    }
    Some(density)
}

/// Tells egui what the system bars and the keyboard cover, so menus and dialogs keep clear of them.
pub fn cover(ctx: &egui::Context, raw: &mut egui::RawInput) {
    let (left, top, right, bottom, ime) = current();
    let scale = (ctx.pixels_per_point() / display_scale().unwrap_or(1.0)).max(0.1);
    let margin = egui::epaint::MarginF32 { left: left / scale, right: right / scale, top: top / scale, bottom: (bottom + ime) / scale };
    raw.safe_area_insets = Some(egui::SafeAreaInsets(margin));
}
