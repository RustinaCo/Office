<div align="center">

<img src="Write/word-android/android/res/mipmap-xxxhdpi/ic_launcher.png" width="84" alt="Rustina Write, Word alternative for Android">&nbsp;&nbsp;
<img src="Tables/grid-android/android/res/mipmap-xxxhdpi/ic_launcher.png" width="84" alt="Rustina Tables, Excel alternative for Android">&nbsp;&nbsp;
<img src="Slides/deck-android/android/res/mipmap-xxxhdpi/ic_launcher.png" width="84" alt="Rustina Slides, PowerPoint alternative for Android">

# Rustina Office

### Free, open-source, offline office suite for Android

Word documents, Excel spreadsheets and PowerPoint presentations on your phone, with the full desktop ribbon.
No account. No ads. No internet permission.

[**Download v2.0.0**](#download) · [**فارسی**](README.fa.md) · [What's new](RELEASE_NOTES.md) · [Report a bug](https://github.com/RustinaCo/Office/issues)

![Release](https://img.shields.io/github/v/release/RustinaCo/Office?style=for-the-badge&color=2563eb)
![Android 7.0+](https://img.shields.io/badge/Android-7.0%2B-3ddc84?style=for-the-badge&logo=android&logoColor=white)
![Offline](https://img.shields.io/badge/Internet_permission-none-0f766e?style=for-the-badge)
![License](https://img.shields.io/badge/License-MIT-f59e0b?style=for-the-badge)
![Rust](https://img.shields.io/badge/Built_with-Rust-b7410e?style=for-the-badge&logo=rust&logoColor=white)

</div>

| Rustina Write | Rustina Tables | Rustina Slides |
| :---: | :---: | :---: |
| <img src="Write/screenshots/portrait.png" width="250" alt="Editing a Word docx document on an Android phone"> | <img src="Tables/screenshots/portrait.png" width="250" alt="Editing an Excel xlsx spreadsheet with a chart on an Android phone"> | <img src="Slides/screenshots/portrait.png" width="250" alt="Editing a PowerPoint pptx presentation on an Android phone"> |
| Documents: `.docx` | Spreadsheets: `.xlsx` | Presentations: `.pptx` |

## Why Rustina Office

**It is the desktop program, not a cut-down mobile one.** Styles, track changes, footnotes and mail merge in Write; 500+
functions, PivotTables, 17 chart types and conditional formatting in Tables; masters, animations, transitions and presenter
view in Slides. The ribbon is where you know it from Windows.

**It is made for fingers.** Every tool sits in one row you swipe sideways. The corner button folds the ribbon away and
brings it back. Settings and menus open one panel at a time. In landscape the tools move to slim rails at the sides, so the
page keeps the height. The keyboard comes only when you tap text, and what you type stays in view.

**It is private.** None of the three apps asks for internet access; check it on the App info screen. They see only the files you hand
them.

**It speaks Persian and Arabic.** Right-to-left paragraphs, joined letters, half-spaces and mixed text come out right, 22
Persian and Arabic font families are built in, and you can add your own font from the phone's storage.

**It is small and open.** One app is about 19 to 39 MB, and all of the source is here.

## Download

Most phones need **arm64-v8a**. If you are not sure, take **universal**.

| App | `arm64-v8a` | `armeabi-v7a` | `universal` | `x86_64` | `x86` |
| :--- | :---: | :---: | :---: | :---: | :---: |
| **Rustina Write** | [**39 MB**](https://github.com/RustinaCo/Office/releases/download/v2.0.0/Rustina-Write-2.0.0-arm64-v8a.apk) | [32 MB](https://github.com/RustinaCo/Office/releases/download/v2.0.0/Rustina-Write-2.0.0-armeabi-v7a.apk) | [71 MB](https://github.com/RustinaCo/Office/releases/download/v2.0.0/Rustina-Write-2.0.0-universal.apk) | [39 MB](https://github.com/RustinaCo/Office/releases/download/v2.0.0/Rustina-Write-2.0.0-x86_64.apk) | [42 MB](https://github.com/RustinaCo/Office/releases/download/v2.0.0/Rustina-Write-2.0.0-x86.apk) |
| **Rustina Tables** | [**19 MB**](https://github.com/RustinaCo/Office/releases/download/v2.0.0/Rustina-Tables-2.0.0-arm64-v8a.apk) | [16 MB](https://github.com/RustinaCo/Office/releases/download/v2.0.0/Rustina-Tables-2.0.0-armeabi-v7a.apk) | [35 MB](https://github.com/RustinaCo/Office/releases/download/v2.0.0/Rustina-Tables-2.0.0-universal.apk) | [20 MB](https://github.com/RustinaCo/Office/releases/download/v2.0.0/Rustina-Tables-2.0.0-x86_64.apk) | [21 MB](https://github.com/RustinaCo/Office/releases/download/v2.0.0/Rustina-Tables-2.0.0-x86.apk) |
| **Rustina Slides** | [**27 MB**](https://github.com/RustinaCo/Office/releases/download/v2.0.0/Rustina-Slides-2.0.0-arm64-v8a.apk) | [23 MB](https://github.com/RustinaCo/Office/releases/download/v2.0.0/Rustina-Slides-2.0.0-armeabi-v7a.apk) | [50 MB](https://github.com/RustinaCo/Office/releases/download/v2.0.0/Rustina-Slides-2.0.0-universal.apk) | [28 MB](https://github.com/RustinaCo/Office/releases/download/v2.0.0/Rustina-Slides-2.0.0-x86_64.apk) | [30 MB](https://github.com/RustinaCo/Office/releases/download/v2.0.0/Rustina-Slides-2.0.0-x86.apk) |

All files and their checksums are on the [release page](https://github.com/RustinaCo/Office/releases/latest).

**Updating from version 1?** Version 2 is signed with a new key, so Android will not install it over the old one. Save your
files to the phone's storage, uninstall the old app, then install the new one.

## What opens and what saves

| App | Opens | Saves and exports |
| :--- | :--- | :--- |
| **Write** | docx, doc, odt, rtf, html, md, txt | docx, odt, rtf, html, md, tex, txt, pdf, png |
| **Tables** | xlsx, xlsm, xls, ods, csv, tsv | xlsx, csv, html, pdf |
| **Slides** | pptx, ppsx, potx, ppt | pptx, pdf, png, jpg |

Open a file from the app, or tap it in your file manager and choose Rustina. Files go through Android's own picker, so
Google Drive, OneDrive, Dropbox and Nextcloud work when their apps are installed.

## In landscape

| Write | Tables | Slides |
| :---: | :---: | :---: |
| <img src="Write/screenshots/landscape.png" alt="Rustina Write in landscape"> | <img src="Tables/screenshots/landscape.png" alt="Rustina Tables in landscape"> | <img src="Slides/screenshots/landscape.png" alt="Rustina Slides in landscape"> |

On tablets of about 8 inches and up, the apps show the full desktop layout.

## Questions

**Is it really free?** Yes, under the MIT licence, with nothing to unlock.

**Is it made by Microsoft?** No. Rustina Office is an independent project. Microsoft, Word, Excel and PowerPoint are
trademarks of Microsoft Corporation, and nothing of theirs is copied here.

**Something looks wrong in my file.** Please [open an issue](https://github.com/RustinaCo/Office/issues) with your phone model,
Android version and, if you can share it, the file.

## Build it yourself

You need Rust, the Android SDK with NDK 27, and a signing key of your own.

```bash
rustup target add aarch64-linux-android armv7-linux-androideabi x86_64-linux-android i686-linux-android
cargo install cargo-apk2 --locked
```

```bash
ANDROID_KEYSTORE_PATH=my.keystore ANDROID_KEYSTORE_PASS_FILE=my-password.txt TARGETS=aarch64-linux-android scripts/build-release.sh
```

The APKs land in `dist/`. More about each app: [Write](Write/README.md), [Tables](Tables/README.md), [Slides](Slides/README.md).

## Credits

Rustina Office is made by **Sina Khanzadeh** ([@programmer-1998](https://github.com/programmer-1998),
[sina-khanzadeh.ir](https://sina-khanzadeh.ir)). It stands on the open-source desktop apps WordCraft, GridCraft and DeckCraft by the
[ArtCraft team](https://getartcraft.com/); the engines are their work, the Android apps and the touch interface are ours. See
[CREDITS.md](CREDITS.md). If it is useful to you, a star helps other people find it.
