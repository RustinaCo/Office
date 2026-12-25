<div align="center">

<img src="Write/word-android/android/res/mipmap-xxxhdpi/ic_launcher.png" width="84" alt="Rustina Write">&nbsp;&nbsp;
<img src="Tables/grid-android/android/res/mipmap-xxxhdpi/ic_launcher.png" width="84" alt="Rustina Tables">&nbsp;&nbsp;
<img src="Slides/deck-android/android/res/mipmap-xxxhdpi/ic_launcher.png" width="84" alt="Rustina Slides">

# Rustina Office `v1.3.0`

### **Full Desktop Microsoft Office Experience on Android — Lightweight, 100% Offline, Zero Ads**

[**نسخه فارسی (Persian README)**](README.fa.md) · [**Direct Downloads (`v1.3.0`)**](#direct-download--v130) · [**Comparison**](#why-rustina-office) · [**Tablet Mode**](#8-inch-tablet-desktop-mode)

![Version](https://img.shields.io/badge/Release-v1.3.0-2563eb?style=for-the-badge)
![Android](https://img.shields.io/badge/Android-7.0%2B%20(API%2024)-3ddc84?style=for-the-badge&logo=android&logoColor=white)
![Offline](https://img.shields.io/badge/100%25%20Offline-0%20Network%20Permissions-0f766e?style=for-the-badge)
![License](https://img.shields.io/badge/License-MIT-f59e0b?style=for-the-badge)

</div>

---

> **No cloud lock-in. No forced logins. No subscriptions. No bloat.**
> Rustina Office compiles native Rust document, spreadsheet, and presentation engines directly to Android (`aarch64`, `armv7`, `x86_64`, `x86`) so you get **real Microsoft Office (`.docx`, `.xlsx`, `.pptx`) compatibility** in a **15–37 MB** offline package.

---

## What Rustina Office Gives You

| App | Replaces | Opens & Saves | Built for |
|---|---|---|---|
| **Rustina Write** | Microsoft Word | `.docx`, `.doc`, `.rtf`, `.txt` | Writers, students, typists, reports and theses |
| **Rustina Tables** | Microsoft Excel | `.xlsx`, `.xls`, `.csv` | Accountants, analysts, formulas, charts, pivot tables |
| **Rustina Slides** | Microsoft PowerPoint | `.pptx`, `.ppt` | Presentations, lectures, pitch decks |

A free, open-source, **offline Microsoft Office alternative for Android** — a Word processor,
an Excel-compatible spreadsheet editor and a PowerPoint-compatible presentation app in three
small APKs. No account, no ads, no subscription, no internet permission. Full right-to-left
and Persian/Arabic text support.

---

## Core Philosophy & Slogans

- **Zero Network Permissions**: The Android manifests intentionally omit `INTERNET` permission — your documents never leave your device.
- **Tiny Yet Mighty**: Split per-architecture APKs start at just **15 MB** (`Tables`), **21 MB** (`Slides`), and **30 MB** (`Write`) — **up to 10x smaller** than mainstream mobile office suites.
- **Desktop Brain, Touch Soul**: Built from a full desktop Rust office codebase, adapted specifically for finger gestures, mobile keyboards, RTL/Persian BiDi text shaping, and Android Storage Access Framework (SAF).
- **Runs Everywhere (Android 7.0 – Android 15+)**: Ready for Xiaomi HyperOS/MIUI, Samsung One UI, stock AOSP, foldables, Android tablets, and Chromebooks/WSA (`arm64-v8a`, `armeabi-v7a`, `x86_64`, `x86`, and `Universal`).

---

## Direct Download — `v1.3.0`

### Which APK should I pick?

| Architecture | Who should download this? | Notes |
| :--- | :--- | :--- |
| **`arm64-v8a`** *(Recommended)* | Almost every modern Android phone & tablet (Xiaomi Redmi Note series, Samsung Galaxy, Pixel, Poco, etc.) | **Smallest & fastest** native build |
| **`armeabi-v7a`** | Older 32-bit ARM Android phones & tablets (Android 7.0+) | Smallest 32-bit package |
| **`Universal`** | If you are unsure about your CPU or want one installer to share across ARM phones | Combines `arm64-v8a` + `armeabi-v7a` |
| **`x86_64`** | Chromebooks, Android-x86 PCs, Windows Subsystem for Android (WSA), 64-bit emulators | Native x64 performance |
| **`x86`** | Legacy 32-bit x86 tablets and 32-bit emulators | Legacy 32-bit x86 support |

### Official Release Packages (`v1.3.0`)

| Application | Replaces | Formats | `arm64-v8a` *(Recommended)* | `armeabi-v7a` | `Universal` | `x86_64` | `x86` |
| :--- | :--- | :--- | :---: | :---: | :---: | :---: | :---: |
| **Rustina Write** | Microsoft Word | `.docx`, `.doc`, `.rtf`, `.md`, `.pdf` | [**37 MB**](https://github.com/RustinaCo/Office/releases/download/v1.3.0/Rustina-Write-1.3.0-arm64-v8a.apk) | [**30 MB**](https://github.com/RustinaCo/Office/releases/download/v1.3.0/Rustina-Write-1.3.0-armeabi-v7a.apk) | [**66 MB**](https://github.com/RustinaCo/Office/releases/download/v1.3.0/Rustina-Write-1.3.0-universal.apk) | [**37 MB**](https://github.com/RustinaCo/Office/releases/download/v1.3.0/Rustina-Write-1.3.0-x86_64.apk) | [**39 MB**](https://github.com/RustinaCo/Office/releases/download/v1.3.0/Rustina-Write-1.3.0-x86.apk) |
| **Rustina Tables** | Microsoft Excel | `.xlsx`, `.xls`, `.ods`, `.csv`, `.pdf` | [**17 MB**](https://github.com/RustinaCo/Office/releases/download/v1.3.0/Rustina-Tables-1.3.0-arm64-v8a.apk) | [**15 MB**](https://github.com/RustinaCo/Office/releases/download/v1.3.0/Rustina-Tables-1.3.0-armeabi-v7a.apk) | [**31 MB**](https://github.com/RustinaCo/Office/releases/download/v1.3.0/Rustina-Tables-1.3.0-universal.apk) | [**18 MB**](https://github.com/RustinaCo/Office/releases/download/v1.3.0/Rustina-Tables-1.3.0-x86_64.apk) | [**19 MB**](https://github.com/RustinaCo/Office/releases/download/v1.3.0/Rustina-Tables-1.3.0-x86.apk) |
| **Rustina Slides** | Microsoft PowerPoint | `.pptx`, `.ppt`, `.pdf` | [**26 MB**](https://github.com/RustinaCo/Office/releases/download/v1.3.0/Rustina-Slides-1.3.0-arm64-v8a.apk) | [**21 MB**](https://github.com/RustinaCo/Office/releases/download/v1.3.0/Rustina-Slides-1.3.0-armeabi-v7a.apk) | [**46 MB**](https://github.com/RustinaCo/Office/releases/download/v1.3.0/Rustina-Slides-1.3.0-universal.apk) | [**26 MB**](https://github.com/RustinaCo/Office/releases/download/v1.3.0/Rustina-Slides-1.3.0-x86_64.apk) | [**28 MB**](https://github.com/RustinaCo/Office/releases/download/v1.3.0/Rustina-Slides-1.3.0-x86.apk) |

> Browse all assets and checksums on the [**GitHub Releases (`v1.3.0`)**](https://github.com/RustinaCo/Office/releases/tag/v1.3.0) page.

---

## Visual Preview

| **Rustina Write** (Documents) | **Rustina Tables** (Spreadsheets) | **Rustina Slides** (Presentations) |
| :---: | :---: | :---: |
| ![Rustina Write](Write/screenshots/document.png) | ![Rustina Tables](Tables/screenshots/grid.png) | ![Rustina Slides](Slides/screenshots/new-deck.png) |
| Full desktop-fidelity `.docx` editing, page layout, Dark Mode, and PDF export | Fast formulas, formatting, charts, pinch-zoom & 32px touch Fill Handle | High-precision slide editing, shapes, animations & presentation mode |

---

## Why Rustina Office?

| Feature | **Rustina Office `v1.3.0`** | Microsoft 365 Mobile | Google Docs / Sheets / Slides | WPS Office |
| :--- | :--- | :--- | :--- | :--- |
| **Installer Size** | **15 – 37 MB** *(single-ABI)* | 250+ MB | 200+ MB across apps | 200+ MB + heavy cache |
| **Account / Sign-In** | **Never required** | Microsoft account required | Google account required | Account / cloud push |
| **100% Offline** | **Yes (`0` internet permissions)** | Requires online sign-in checks | Must pre-sync per file | Background sync & cloud services |
| **Ads & Trackers** | **Zero** | Diagnostics & telemetry | Google usage analytics | Frequent ads & paywalls |
| **Native Office Formats** | **`.docx`, `.xlsx`, `.pptx`** | Native | Converts to Google format | Native (many tools paywalled) |
| **Tablet 8"+ Desktop UI** | **Automatic full Desktop Ribbon** | Stripped-down mobile UI | Simplified web-style UI | Cluttered multi-tab ads |
| **Persian / Arabic BiDi** | **Built-in RTL word-order shaping** | Basic | Basic | Often inconsistent |
| **Source Code** | **Open Source (MIT)** | Proprietary | Proprietary | Proprietary |

---

## What's New in `v1.3.0`

### 1. Massive Size Reduction & Multi-Architecture Distribution
- Enabled size-focused LTO optimization (`opt-level = "z"`, `panic = "abort"`) and split packages by CPU ABI (`arm64-v8a`, `armeabi-v7a`, `x86_64`, `x86`) alongside `Universal`.
- Cut recommended phone download sizes by **50–55%** (`Write`: 85 MB → **37 MB**, `Slides`: 58 MB → **26 MB**, `Tables`: 31 MB → **17 MB**).

### 2. Broad Android Installation & OEM Compatibility (Xiaomi / Samsung / AOSP)
- Assigned clean, dedicated package identifiers:
  - `com.rustina.office.write`
  - `com.rustina.office.tables`
  - `com.rustina.office.slides`
- Enabled `android:extractNativeLibs="true"` and `android:resizeableActivity="true"` with `minSdkVersion 24` (`Android 7.0`) and `targetSdkVersion 35` (`Android 15`), resolving installer parsing/signature conflicts on Xiaomi HyperOS, MIUI, Samsung, and custom ROMs.

### 3. 8+ Inch Tablet Desktop Mode
- On screens **~8 inches and larger** (`diag >= 7.8"` & `sw >= 540dp`, or `sw >= 600dp`), Rustina Office automatically restores the **full horizontal Desktop Ribbon, TitleBar, and StatusBar** at crisp `105%` UI scale — giving tablet users the exact layout of Windows desktop Office!
- All Android touch ergonomics remain active even in Tablet Desktop Mode:
  - Two-finger smooth pan & pinch-to-zoom (`Tables` & `Write` / `Slides`)
  - 32px touch-friendly Fill Handle & long-press rectangular/word selection
  - Native Android soft-keyboard (`EditText` IME) with Persian/Arabic BiDi word-order correction
  - System Storage Access Framework (SAF) file picker without broad storage permissions

---

## Building from Source

```bash
# 1. Install Android Rust targets & cargo-apk2
rustup target add aarch64-linux-android armv7-linux-androideabi x86_64-linux-android i686-linux-android
cargo install cargo-apk2 --locked

# 2. Export Android SDK, NDK, and your private release keystore
export ANDROID_HOME="$HOME/Android/Sdk"
export ANDROID_NDK_HOME="$ANDROID_HOME/ndk/27.0.12077973"
export CARGO_APK_RELEASE_KEYSTORE="$PWD/release.keystore"
export CARGO_APK_RELEASE_KEYSTORE_PASSWORD="your-keystore-password"

# 3. Build a single-architecture APK (example: Write arm64-v8a)
cd Write/word-android
cargo apk2 build --release --lib --target aarch64-linux-android
```

---

## License & Credits

Distributed under the **MIT License**. See [`LICENSE`](LICENSE) for full terms and [`CREDITS.md`](CREDITS.md) for upstream project acknowledgments.
