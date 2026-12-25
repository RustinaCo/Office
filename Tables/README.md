<div align="center">

# Rustina Tables

**A spreadsheet for Android — the Excel workflow you know, in your pocket.**

[← Rustina Office](../README.md) · [English](README.md) · [فارسی](#فارسی)

![Platform: Android 7.0+](https://img.shields.io/badge/Android-7.0%2B%20(arm64%20%7C%20v7a%20%7C%20x86__64%20%7C%20x86%20%7C%20Universal)-3ddc84?style=flat-square&logo=android&logoColor=white)
![License: MIT](https://img.shields.io/badge/license-MIT-blue?style=flat-square)

</div>

---

Rustina Tables is the spreadsheet app of the [Rustina Office](../README.md) suite: a native Android
app with the desktop ribbon, the desktop dialogs and every desktop option, laid out for a touch
screen (and switching automatically to desktop layout on 8+ inch tablets). `.xlsx` is the native
format, so your workbooks are the same files you use on the computer.

> The Android app is *Rustina Tables*, package `com.rustina.office.tables`; the source is
> `gridcraft/` and its Android shell `grid-android/`.

<p align="center">
  <img src="screenshots/portrait.png" height="420" alt="Rustina Tables in portrait">&nbsp;
  <img src="screenshots/landscape.png" width="520" alt="Rustina Tables in landscape">
</p>

**Bug reports & feedback** — hit a bug? [Open an issue](https://github.com/RustinaCo/Office/issues) with what you did, your phone model and your Android version, and it gets fixed quickly.

**Download:** get Rustina Tables from the [latest release](https://github.com/RustinaCo/Office/releases/latest). Most phones need `arm64-v8a`; `universal` runs on every ARM phone. Android 7.0 and up. Or build it yourself ([below](#building)).

## What it does

- **Spreadsheets**: cell styles, number formats (Excel's full number-format language), conditional
  formatting and colour scales, borders and fills, frozen panes, merged cells, the fill handle,
  sorting and AutoFilter, data validation, outlining and subtotals, Flash Fill, text to columns,
  find and replace.
- **Formulas**: a dependency-graph calculation engine with dynamic arrays and spilling, **500+
  worksheet functions**, plus `LET`, `LAMBDA`, `MAP`, `REDUCE`, `SCAN`, `BYROW`, `BYCOL` and
  `MAKEARRAY`, structured table references, point-mode entry with coloured references, and the Name
  Box.
- **Data and objects**: tables, PivotTables with a field list, 17 chart types with a Format pane,
  sparklines, pictures (including pictures inside cells), shapes, comments, hyperlinks and text boxes.
- **Files**: opens and saves `.xlsx` (styles, themes, formulas, tables, conditional formats,
  validation, comments, hyperlinks, charts, pictures, sparklines, PivotTables and print settings all
  round-trip), plus `.csv`/`.tsv`. Excel 97-2003 `.xls` workbooks open with their values, formulas and
  number formats. Exports to `.pdf` and prints.
- **Also here**: page-break preview and print settings, dark mode, and the same engine as the desktop
  app.

## On a phone

- **It opens on a first screen** with New, Open, Settings and your recent files. **File** in the workbook lists
  Home, New, Open, Info, Save, Save As, Print and Export; each opens full screen and **Back** returns to
  the list.
- **Every tool in one row** you swipe sideways. The button in the top corner folds the ribbon away and
  brings it back; in landscape the tools move to slim rails at the sides.
- **Android's Back button.** It closes the keyboard first, then the topmost page or dialog. In the
  workbook, if there is unsaved work it asks **Save / Don't Save / Cancel** — the same question the
  desktop app asks when you close a workbook — and after it is closed you land on the File page.
- **AutoSave that works.** Once the workbook has been saved somewhere, the AutoSave switch in the
  title bar turns on and keeps writing the file as you work; the app keeps its own working copy too.
- **A keyboard that stays where you put it.** Tap a cell and the keyboard comes up; tap a ribbon
  button or a menu and it goes away and stays away.
- **Big targets**: tall ribbon buttons, pill-shaped tab tokens, and a footer with the sheet tabs and
  zoom controls. Tapping the tab you are already on folds the ribbon away, tapping a tab brings it
  back.
- **A Bluetooth keyboard works**: <kbd>Ctrl</kbd>+<kbd>C</kbd>/<kbd>V</kbd>, <kbd>Ctrl</kbd>+<kbd>Z</kbd>,
  <kbd>F2</kbd>, <kbd>Enter</kbd>/<kbd>Tab</kbd> movement, <kbd>Ctrl</kbd>+<kbd>Arrow</kbd> to the edge
  of the data, and the rest of Excel's shortcuts.

## Persian, Arabic and right-to-left

22 open-licensed Persian/Arabic families are bundled (Vazirmatn, Noto Naskh Arabic, Noto Sans Arabic,
Cairo, Tajawal, Sahel, Samim, Shabnam, Tanha, Gandom, Nahid, Parastoo, Estedad, Almarai, Lalezar,
Katibeh, Aref Ruqaa, Amiri, Markazi Text, Mirza, Noto Nastaliq Urdu, Scheherazade New) along with five
metric-compatible Latin families (Carlito ≈ Calibri, Arimo ≈ Arial, Tinos ≈ Times New Roman,
Cousine ≈ Courier New, Caladea ≈ Cambria).

Right-to-left sheet direction works, and the commercial Iranian families (**B Nazanin, B Titr,
B Yekan, IRANSans**…) can be added with **Add Font…**: install the font yourself and it stays in the
font list.

## Notes worth knowing

- **Android 7.0 (API 24) through Android 15+** — builds available for `arm64-v8a` (recommended), `armeabi-v7a`, `universal`, `x86_64`, and `x86`. Signed for sideloading; no Play Store or internet permissions required.
- **The app only sees the files you hand it** through Android's file picker — which includes cloud
  providers (Google Drive, OneDrive, Dropbox, Nextcloud, a NAS…), so a workbook that lives in your
  laptop's synced folder can be opened and saved from anywhere.
- **It keeps a copy of what you save** in its own private folder, which is what makes AutoSave work
  when the chosen file lives in the cloud; the app writes your file back too, so both stay in step.
- **Very large workbooks are still workbooks.** The grid is virtualised and recalculation is
  incremental, but a 100 MB model on a phone is a phone-sized wait — the app stays responsive and
  recalculates what is on screen.
- **The desktop build is in the same source**: `cargo run --release -p gridcraft` in `gridcraft/`.

## Building

```bash
cargo install cargo-apk2 --locked
rustup target add aarch64-linux-android armv7-linux-androideabi x86_64-linux-android i686-linux-android

cd grid-android
export ANDROID_HOME=$HOME/Android/Sdk
export ANDROID_NDK_HOME=$HOME/Android/Sdk/ndk/<version>
cargo apk2 build --lib --release --target aarch64-linux-android
```

The APK lands in `grid-android/target/release/apk/`. Package `com.rustina.office.tables`, label
*Rustina Tables*, minSdk 24, targetSdk 35.

- `gridcraft/` — the app (engine, calculation, XLSX I/O, renderer, UI)
- `grid-android/` — the Android shell
- `fonts/` — the bundled open-licensed fonts, compiled into the APK

## Credits and license

Rustina Tables is the [ArtCraft team](https://getartcraft.com/)'s open-source **GridCraft** — engine,
calculation engine, XLSX support and nearly everything above — with the Android shell, touch gestures,
and tablet desktop mode added here. Thank you, ArtCraft. MIT OR Apache-2.0; the licence texts are in
`gridcraft/`, and [`../CREDITS.md`](../CREDITS.md) has the full story. Fonts are OFL, listed in
`fonts/ATTRIBUTION.md`.

Microsoft and Excel are trademarks of Microsoft Corporation. This is an independent, clean-room
implementation, not affiliated with or endorsed by Microsoft.

<div dir="rtl">

## فارسی

**Rustina Tables** صفحه‌گستردهٔ اندرویدی مجموعهٔ رستینا آفیس است: همان ریبون و تنظیمات نسخهٔ کامپیوتری،
چیده‌شده برای صفحهٔ لمسی (و در تبلت‌های بالای ۸ اینچ با ظاهر کامل دسکتاپ).

- فایل‌های `xlsx`، `xlsm`، `csv` و `tsv` را باز و ذخیره می‌کند (`xls` و `ods` فقط خواندن و ایمپورت) و خروجی `pdf` می‌سازد.
- بیش از ۵۰۰ تابع، آرایه‌های پویا، جدول، PivotTable، ۱۷ نوع نمودار، قالب‌بندی شرطی، Fill Handle لمسی و دکمهٔ تغییر حالت پیمایش/انتخاب محدوده در نوار پایین.
- با صفحهٔ آغاز باز می‌شود: فایل تازه، باز کردن، تنظیمات و فایل‌های اخیر. همهٔ ابزارها در یک ردیف‌اند که با انگشت می‌کشید و دکمهٔ گوشه آن را جمع و باز می‌کند. **Back** اول صفحه‌کلید را می‌بندد و برای تغییر ذخیره‌نشده می‌پرسد.
- **Back** اندروید اول کیبورد، بعد صفحه، و در صورت تغییر ذخیره‌نشده **ذخیره / ذخیره نکن / لغو**.
- **ذخیرهٔ خودکار** پس از اولین ذخیره واقعاً کار می‌کند و فایل اصلی را هم به‌روز می‌کند.
- ۲۲ فونت فارسی/عربی با مجوز باز همراه برنامه؛ فونت‌های تجاری را با **افزودن فونت…** خودت اضافه کن.
- سازگار با **اندروید ۷.۰ (API 24) تا اندروید ۱۵+** در ۵ نسخهٔ مختلف (`arm64-v8a` پیشنهادی).

با تشکر از **تیم ArtCraft** سازندگان متن‌باز GridCraft. مجوز MIT.

</div>
