//! Interface strings that name the upstream app, with this app's own name instead. The language catalogs keep the
//! upstream strings as their keys, so the name is changed after the look-up. Included with `#[path]`.

use std::collections::BTreeMap;
use std::sync::Mutex;

/// The apps' own version, not the upstream engine's; scripts/build-release.sh checks it against the APKs'.
pub const VERSION: &str = "2.0.0";

/// `s` with `new` in place of `old`, and a phone not called a computer; the licence and credit lines keep the authors' own name.
pub fn rebranded<'a>(s: &'a str, old: &str, new: &str) -> &'a str {
    let named_here = s.contains(old) || s.contains("this computer");
    if !cfg!(target_os = "android") || !named_here || s.contains("Apache") || s.contains("contributors") || s.contains("built") {
        return s;
    }
    static NAMED: Mutex<BTreeMap<String, &'static str>> = Mutex::new(BTreeMap::new());
    // One small leak per interface string changed, some fifty in all.
    let mut named = NAMED.lock().unwrap_or_else(|e| e.into_inner());
    named.entry(s.to_owned()).or_insert_with(|| Box::leak(s.replace(old, new).replace("this computer", "this device").into_boxed_str()))
}
