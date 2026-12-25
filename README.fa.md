<div dir="rtl">

<div align="center">

<img src="Write/word-android/android/res/mipmap-xxxhdpi/ic_launcher.png" width="84" alt="Rustina Write">&nbsp;&nbsp;
<img src="Tables/grid-android/android/res/mipmap-xxxhdpi/ic_launcher.png" width="84" alt="Rustina Tables">&nbsp;&nbsp;
<img src="Slides/deck-android/android/res/mipmap-xxxhdpi/ic_launcher.png" width="84" alt="Rustina Slides">

# رستینا آفیس (Rustina Office) — نسخه `v1.3.0`

### **تجربه کامل مایکروسافت آفیس دسکتاپ در موبایل و تبلت — روان، کم‌حجم، ۱۰۰٪ آفلاین و بدون تبلیغات**

[**English README**](README.md) · [**لینک‌های دانلود مستقیم (`v1.3.0`)**](#دانلود-مستقیم-نسخه-v130) · [**جدول مقایسه**](#چرا-رستینا-آفیس) · [**حالت دسکتاپ تبلت (+۸ اینچ)**](#حالت-دسکتاپ-خودکار-در-تبلتهای-۸-اینچ-به-بالا)

![Version](https://img.shields.io/badge/Release-v1.3.0-2563eb?style=for-the-badge)
![Android](https://img.shields.io/badge/Android-7.0%2B%20(API%2024)-3ddc84?style=for-the-badge&logo=android&logoColor=white)
![Offline](https://img.shields.io/badge/100%25%20Offline-بدون%20دسترسی%20اینترنت-0f766e?style=for-the-badge)
![License](https://img.shields.io/badge/License-MIT-f59e0b?style=for-the-badge)

</div>

---

> **بدون نیاز به اینترنت. بدون ساخت اکانت. بدون اشتراک پولی. بدون یک بایت تبلیغات.**
> مجموعه **رستینا آفیس** موتورهای دسکتاپی ورد، اکسل و پاورپوینت (نوشته‌شده با زبان فوق‌سریع **Rust**) را به‌صورت بومی برای اندروید کامپایل می‌کند تا دقیقاً کیفیت و دقت مایکروسافت آفیس ویندوز را در فایل‌هایی با حجم **۱۵ تا ۳۷ مگابایت** در اختیار داشته باشید.

---

## شعارها و مزیت‌های کلیدی ما

- **امنیت مطلق و ۱۰۰٪ آفلاین**: در مانیفست هیچ‌کدام از ۳ برنامه، مجوز دسترسی به اینترنت (`INTERNET`) وجود ندارد؛ فایل‌های شما هرگز از گوشی خارج نمی‌شوند.
- **کم‌حجم اما همه‌فن‌حریف**: به لطف تفکیک معماری پردازنده و بهینه‌سازی سطح کد، حجم نسخه پیشنهادی هر برنامه به **۱۷ مگابایت (Tables)**، **۲۶ مگابایت (Slides)** و **۳۷ مگابایت (Write)** کاهش یافته است.
- **هوش دسکتاپ، لمس اندرویدی**: حفظ دقیق فرمت‌های `.docx`، `.xlsx` و `.pptx` دسکتاپ در کنار ژست‌های لمسی استاندارد اندروید (اسکرول و زوم دو انگشتی، دسته پرکردن سلول Fill Handle با ابعاد لمسی، صفحه‌کلید بومی اندروید و اصلاح کامل جهت‌دهی فارسی/RTL).
- **نصب بی‌دردسر روی تمام گوشی‌ها و تبلت‌ها**: پشتیبانی کامل از **اندروید ۷.۰ تا ۱۵+** روی **شیائومی (HyperOS/MIUI)**، **سامسونگ (One UI)**، **اندروید خام (AOSP)**، تبلت‌ها، کروم‌بوک‌ها و شبیه‌سازها (`arm64-v8a`، `armeabi-v7a`، `x86_64`، `x86` و `Universal`).

---

## دانلود مستقیم نسخه `v1.3.0`

### کدام فایل را دانلود کنم؟

| معماری | مناسب چه دستگاه‌هایی است؟ | توضیح |
| :--- | :--- | :--- |
| **`arm64-v8a`** *(پیشنهادی)* | **تقریباً تمام گوشی‌ها و تبلت‌های جدید** (شیائومی ردمی نوت، پوکو، سامسونگ گلکسی، پیکسل و...) | **کم‌حجم‌ترین، سریع‌ترین و بهترین** انتخاب برای اکثر کاربران |
| **`armeabi-v7a`** | گوشی‌ها و تبلت‌های قدیمی‌تر ۳۲ بیتی (اندروید ۷ به بالا) | کم‌حجم‌ترین نسخه برای سخت‌افزار ۳۲ بیتی |
| **`Universal`** | زمانی که مطمئن نیستید گوشی شما ۳۲ یا ۶۴ بیتی است (یا فایل نصبی مشترک می‌خواهید) | شامل هر دو معماری `arm64-v8a` و `armeabi-v7a` |
| **`x86_64`** | تبلت‌های اینتل/AMD، کروم‌بوک‌ها، ویندوز (WSA) و شبیه‌سازهای ۶۴ بیتی | اجرای بومی روی پردازنده‌های x64 |
| **`x86`** | تبلت‌ها و شبیه‌سازهای قدیمی ۳۲ بیتی اینتل | مخصوص دستگاه‌های x86 قدیمی |

### لینک دانلود مستقیم تمامی برنامه‌ها و معماری‌ها

| برنامه | معادل دسکتاپ | فرمت‌های پشتیبانی‌شده | `arm64-v8a` *(پیشنهادی)* | `armeabi-v7a` | `Universal` | `x86_64` | `x86` |
| :--- | :--- | :--- | :---: | :---: | :---: | :---: | :---: |
| **Rustina Write** | Microsoft Word | `.docx`, `.doc`, `.rtf`, `.md`, `.pdf` | [**۳۷ مگابایت**](https://github.com/RustinaCo/Office/releases/download/v1.3.0/Rustina-Write-1.3.0-arm64-v8a.apk) | [**۳۰ مگابایت**](https://github.com/RustinaCo/Office/releases/download/v1.3.0/Rustina-Write-1.3.0-armeabi-v7a.apk) | [**۶۶ مگابایت**](https://github.com/RustinaCo/Office/releases/download/v1.3.0/Rustina-Write-1.3.0-universal.apk) | [**۳۷ مگابایت**](https://github.com/RustinaCo/Office/releases/download/v1.3.0/Rustina-Write-1.3.0-x86_64.apk) | [**۳۹ مگابایت**](https://github.com/RustinaCo/Office/releases/download/v1.3.0/Rustina-Write-1.3.0-x86.apk) |
| **Rustina Tables** | Microsoft Excel | `.xlsx`, `.xls`, `.ods`, `.csv`, `.pdf` | [**۱۷ مگابایت**](https://github.com/RustinaCo/Office/releases/download/v1.3.0/Rustina-Tables-1.3.0-arm64-v8a.apk) | [**۱۵ مگابایت**](https://github.com/RustinaCo/Office/releases/download/v1.3.0/Rustina-Tables-1.3.0-armeabi-v7a.apk) | [**۳۱ مگابایت**](https://github.com/RustinaCo/Office/releases/download/v1.3.0/Rustina-Tables-1.3.0-universal.apk) | [**۱۸ مگابایت**](https://github.com/RustinaCo/Office/releases/download/v1.3.0/Rustina-Tables-1.3.0-x86_64.apk) | [**۱۹ مگابایت**](https://github.com/RustinaCo/Office/releases/download/v1.3.0/Rustina-Tables-1.3.0-x86.apk) |
| **Rustina Slides** | Microsoft PowerPoint | `.pptx`, `.ppt`, `.pdf` | [**۲۶ مگابایت**](https://github.com/RustinaCo/Office/releases/download/v1.3.0/Rustina-Slides-1.3.0-arm64-v8a.apk) | [**۲۱ مگابایت**](https://github.com/RustinaCo/Office/releases/download/v1.3.0/Rustina-Slides-1.3.0-armeabi-v7a.apk) | [**۴۶ مگابایت**](https://github.com/RustinaCo/Office/releases/download/v1.3.0/Rustina-Slides-1.3.0-universal.apk) | [**۲۶ مگابایت**](https://github.com/RustinaCo/Office/releases/download/v1.3.0/Rustina-Slides-1.3.0-x86_64.apk) | [**۲۸ مگابایت**](https://github.com/RustinaCo/Office/releases/download/v1.3.0/Rustina-Slides-1.3.0-x86.apk) |

> تمام فایل‌های نسخه جدید در صفحه [**GitHub Releases (`v1.3.0`)**](https://github.com/RustinaCo/Office/releases/tag/v1.3.0) نیز در دسترس هستند.

---

## پیش‌نمایش محیط برنامه‌ها

| **Rustina Write** (اسناد متنی) | **Rustina Tables** (صفحات گسترده) | **Rustina Slides** (ارائه‌ها) |
| :---: | :---: | :---: |
| ![Rustina Write](Write/screenshots/document.png) | ![Rustina Tables](Tables/screenshots/grid.png) | ![Rustina Slides](Slides/screenshots/new-deck.png) |
| ویرایش دقیق فایل‌های `.docx` با حفظ صفحه‌آرایی دسکتاپ، حالت تاریک و خروجی PDF | فرمول‌نویسی کامل، نمودارها، بزرگنمایی دو انگشتی و انتخاب سلول لمسی | طراحی اسلایدها، اشکال، انیمیشن و نمایش تمام‌صفحه |

---

## چرا رستینا آفیس؟

| ویژگی | **رستینا آفیس `v1.3.0`** | Microsoft 365 موبایل | Google Docs / Sheets | WPS Office |
| :--- | :--- | :--- | :--- | :--- |
| **حجم فایل نصبی** | **۱۵ تا ۳۷ مگابایت** *(نسخه تک‌معماری)* | بیش از ۲۵۰ مگابایت | بیش از ۲۰۰ مگابایت | بیش از ۲۰۰ مگابایت + کش سنگین |
| **نیاز به اکانت** | **اصلاً ندارد** | اجباری (اکانت مایکروسافت) | اجباری (اکانت گوگل) | تشویق مداوم به ورود و کلود |
| **کارکرد ۱۰۰٪ آفلاین** | **همیشگی (بدون مجوز اینترنت)** | نیاز به لاگین و اتصال دوره‌ای | نیازمند همگام‌سازی قبلی | سرویس‌های پس‌زمینه آنلاین |
| **تبلیغات و ردیابی** | **صفر مطلق** | جمع‌آوری داده تشخیصی | ردیابی رفتار کاربر | تبلیغات متعدد و بخش‌های پولی |
| **حفظ ساختار فایل آفیس** | **بومی (`.docx` / `.xlsx` / `.pptx`)** | بومی | تبدیل به فرمت گوگل | بومی (با محدودیت ابزارهای رایگان) |
| **ظاهر دسکتاپی روی تبلت (+۸ اینچ)** | **خودکار با نوار ریبون کامل دسکتاپ** | رابط کاربری محدود موبایلی | رابط کاربری ساده تحت وب | شلوغ و پر از بنر تبلیغاتی |
| **تایپ فارسی و راست‌به‌چپ** | **اصلاح‌شده با ترتیب درست کلمات (BiDi)** | پایه | پایه | گاهی به‌هم‌ریخته |
| **متن‌باز و رایگان** | **بله (مجوز MIT)** | اختصاصی | اختصاصی | اختصاصی |

---

## تغییرات مهم در نسخه `v1.3.0`

### ۱. کاهش چشمگیر حجم + انتشار نسخه مجزا برای تمام پردازنده‌ها
- فعال‌سازی بهینه‌سازی حداکثری حجم با کامپایلر راست (`opt-level = "z"`, `panic = "abort"`) و ارائه بسته‌های مجزا برای `arm64-v8a`، `armeabi-v7a`، `x86_64`، `x86` و نسخه ترکیبی `Universal`.
- کاهش بیش از **۵۰ درصدی** حجم دانلود برای گوشی‌های امروزی (`Write`: ۸۵ ← **۳۷ مگابایت**، `Slides`: ۵۸ ← **۲۶ مگابایت**، `Tables`: ۳۱ ← **۱۷ مگابایت**).

### ۲. رفع مشکل نصب روی گوشی‌های شیائومی، سامسونگ و انواع اندروید
- اختصاص شناسه بسته استاندارد و یکتا برای هر برنامه:
  - `com.rustina.office.write`
  - `com.rustina.office.tables`
  - `com.rustina.office.slides`
- افزودن تنظیمات `android:extractNativeLibs="true"` و `android:resizeableActivity="true"` با پشتیبانی از **Android 7.0 (API 24)** تا **Android 15 (API 35)** برای نصب روان و بدون خطا روی HyperOS/MIUI شیائومی، One UI سامسونگ و اندروید خام.

### ۳. حالت دسکتاپ خودکار در تبلت‌های ۸ اینچ به بالا
- اگر برنامه روی تبلت‌های **۸ اینچ و بزرگ‌تر** (`diag >= 7.8"` و `sw >= 540dp` یا `sw >= 600dp`) نصب شود، رابط کاربری به‌طور خودکار به **ظاهر کامل و افقی آفیس دسکتاپ** (نوار ریبون باز در بالا، نوار عنوان و نوار وضعیت پایین با مقیاس دقیق ۱۰۵٪) برمی‌گردد؛
- اما در همین حالت هم **تمام قوانین لمسی و موبایلی اندروید پابرجا می‌مانند**:
  - اسکرول دو انگشتی و زوم دو انگشتی (Pinch-to-Zoom)
  - دسته لمسی ۳۲ پیکسلی برای کشیدن و پر کردن سلول‌ها در Tables و انتخاب متنی با نگه‌داشتن انگشت
  - باز شدن صفحه‌کلید اندروید و تایپ روان فارسی/عربی (بدون برعکس شدن ترتیب کلمات)
  - باز و ذخیره کردن فایل‌ها با انتخابگر امن سیستم‌عامل (SAF)

---

## کامپایل از سورس‌کد

```bash
# ۱. نصب تارگت‌های اندروید در Rust و ابزار cargo-apk2
rustup target add aarch64-linux-android armv7-linux-androideabi x86_64-linux-android i686-linux-android
cargo install cargo-apk2 --locked

# ۲. معرفی مسیر Android SDK، NDK و کلید امضای خصوصی شما
export ANDROID_HOME="$HOME/Android/Sdk"
export ANDROID_NDK_HOME="$ANDROID_HOME/ndk/27.0.12077973"
export CARGO_APK_RELEASE_KEYSTORE="$PWD/release.keystore"
export CARGO_APK_RELEASE_KEYSTORE_PASSWORD="your-keystore-password"

# ۳. کامپایل APK برای یک معماری مشخص (مثلاً Write arm64-v8a):
cd Write/word-android
cargo apk2 build --release --lib --target aarch64-linux-android
```

---

## مجوز و قدردانی

این پروژه تحت مجوز **MIT** منتشر شده است. جزییات کامل در فایل [`LICENSE`](LICENSE) و قدردانی از توسعه‌دهندگان هسته اولیه در [`CREDITS.md`](CREDITS.md) موجود است.

</div>
