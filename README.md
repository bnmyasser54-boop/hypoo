<div align="center">

# Hypoo 🕌

**Dynamic Island لسطح مكتب Windows (نسخة معدّلة من [Rustamic / Dynamic Rust](https://github.com/AndrewQng/DynamicRust)) +
مواقيت صلاة القاهرة، مصر وتنبيهات قبل الصلاة**

Native Rust Liquid Glass Dynamic Island for Windows 10/11 — with **Cairo (Egypt) prayer times** and **multiple pre-prayer alerts**

<p>
  <a href="https://github.com/AndrewQng/DynamicRust"><img src="https://img.shields.io/badge/Upstream-DynamicRust-38bdf8?style=for-the-badge&logo=github&logoColor=white" alt="Upstream DynamicRust" /></a>
  <img src="https://img.shields.io/badge/Build-Windows%20x64%20.exe%20only-22c55e?style=for-the-badge&logo=windows&logoColor=white" alt="Windows x64 exe only" />
  <img src="https://img.shields.io/badge/License-GPL--3.0-ef4444?style=for-the-badge&logo=gnu&logoColor=white" alt="GPL-3.0" />
</p>

</div>

---

## 🕌 مواقيت الصلاة — القاهرة فقط

- **القاهرة، مصر فقط** (30.0444° شمال، 31.2357° شرق) — بدون اختيار مدينة.
- المواقيت بتتجيب من **API مجاني** على طول من [Aladhan](https://aladhan.com/prayer-times-api)
  (من غير مفتاح ولا حساب) بطريقة **الهيئة المصرية العامة للمساحة** (Method 5) —
  عشان الجدول الرسمي بيتغير كل يوم، البرنامج بيجيب مواقيت **النهارده وبكرة** على ثريد في الخلفية
  وبيحفظها في كاش على الجهاز (`prayer-cache.json` جنب ملف الإعدادات)، فالتذكيرات بتكمل شغالة أوفلاين.
  لو مافيش نت أول مرة، بيستخدم حساب فلكي محلي مدمج (نفس الطريقة، في حدود دقيقة) لحد ما الـ API يرد،
  وبيعاود المحاولة كل 20 دقيقة.
- **التوقيت الصيفي المصري** محسوب تلقائيًا: UTC+3 من آخر جمعة في أبريل لآخر جمعة في أكتوبر (من 2023)، وباقي السنة UTC+2.
- المواقيت بتظهر في شريط أسفل لوحة **Widgets** في الـ Dynamic Island بتصميم مستوحى من تطبيق
  [Poni](https://github.com/liimalim/Poni): **التاريخ الهجري** من الـ API، سطر فيه
  **الإمساك · الشروق · اتجاه القبلة من القاهرة (136° جنوب شرق)**، و**عدّاد كبير** للصلاة القادمة،
  وتحته **خط زمني** (Timeline) بنقطة لكل صلاة من الخمسة ونقطة برتقالية لموضع الوقت الحالي،
  مع تمييز الصلاة القادمة. بعد العشاء الشريط بيقلب تلقائيًا لمواعيد بكرة.
  (مرّر/افتح الـ Island واختار صفحة الـ Widgets من النقاط تحت.)

### 🔔 تنبيهات قبل الصلاة — أكتر من تنبيه

لكل صلاة تقدر تفعّل **أكتر من تنبيه في نفس الوقت**، والتنبيهات بتشتغل للفجر والظهر والعصر والمغرب والعشاء:

| الاختيار | المعنى |
| --- | --- |
| **الأذان** | تنبيه في وقت الصلاة نفسه |
| **5 د** | تنبيه قبل الصلاة بـ 5 دقائق |
| **10 د** | تنبيه قبل الصلاة بـ 10 دقائق |
| **15 د** | تنبيه قبل الصلاة بـ 15 دقيقة |
| **30 د** | تنبيه قبل الصلاة بـ 30 دقيقة |
| **60 د** | تنبيه قبل الصلاة بساعة |

- الافتراضي: **15 دقيقة و5 دقائق** قبل كل صلاة (تنبيهان لكل صلاة).
- اختار من الشرائح (chips) اللي تحت «قبل الصلاة:» في نفس شريط المواقيت — دوس على أي اختيار لتفعيله/إلغائه، وتقدر تفعّل عدّة اختيارات مع بعض.
- عند وقت التنبيه بيظهر **بانر Dynamic Island** (مثل: «تبقّى 15 دقيقة على صلاة العصر») + **صوت جرس** (تقدر تقفله من زرار «صوت» من غير ما تلغي البانر)، وبيدخل التنبيه كمان في سجل إشعارات الجرس.
- زرار «تنبيه» بيوقف/يشغّل كل التنبيهات.
- عايز قيم تانية غير الشرائح؟ عدّل `prayerAlertOffsets` في ملف الإعدادات
  `%APPDATA%\DynamicRust\config.json` من أي محرر نصوص، مثلًا:

```json
"prayerAlertOffsets": [30, 10, 5, 0]
```

أي أرقام بين 0 و720 شغالة، وكل رقم هو تنبيه مستقل قبل كل صلاة.

- التنبيهات مجدولة بصحيان دقيق من الـ kernel في وقت التنبيه بالظبط (zero-CPU وانت مستني)،
  ولو الجهاز عمل sleep قبل التنبيه بثواني، التنبيه بيشتغل أول ما يصحى (بهامش 5 دقائق).

---

## 📥 تحميل Windows x64

من صفحة **Releases** حمّل ملف واحد بس: **`hypoo-<version>-windows-x64.exe`** (portable، شغّله على طول — من غير تثبيت).
أو من تبويب **Actions** في GitHub: شغّل/افتح آخر Workflow وابنيه من الـ artifacts باسم `hypoo-windows-x64.exe`.

> بناء Windows x64 هو البيلد **الوحيد** في هذا الريبو — لا يوجد بيلد macOS أو Linux أو MSIX.

## 🛠️ بناء من السورس (Windows)

```powershell
cargo test
cargo clippy --all-targets -- -D warnings
cargo build --release
# الناتج: target\release\dynamic-rust.exe
```

أو سيب **GitHub Actions** يعمل البيلد: أي push بيشغّل `CI` (clippy + tests + build)
وبيرفع `hypoo-windows-x64.exe` كـ artifact، ودفع tag زي `v1.9.0` بينشّله وينشره في Releases.

## ✨ ميزات الـ Dynamic Island الأصلية

المشروع ده فورك من [AndrewQng/DynamicRust](https://github.com/AndrewQng/DynamicRust) (Rustamic v1.8.2) —
Dynamic Island نيتف 100% بـ Rust (Direct2D/DirectWrite، Liquid Glass، 0% CPU في الخمول) مع:

- كلمات أغاني متزامنة حيّة (Live Synced Lyrics) من Spotify و YouTube وغيره، ومتحكم وسائط SMTC
- مؤقّت تركيز (Focus Timer) بجرس، ورف ملفات (File Drop Shelf)، ومراقب نظام (CPU/RAM/GPU)
- إشعارات تيك توك/فيسبوك/إنستجرام/ماسنجر… كبانرات Dynamic Island، ومركز إشعارات
- تقويم شمسي + قمري، وطقس، وبحث موسيقى، وقائمة تشغيل — من نفس الـ Widgets panel
- Rustamic Studio لتخصيص كل حاجة (زجاج، ألوان، أبراج Zodiac، سلوك الـ Island، الخطوط…)

تفاصيل الأصل في [ريبو المشروع الأصلي](https://github.com/AndrewQng/DynamicRust).

## 📝 ملحوظات

- الإعدادات بتتخزن في `%APPDATA%\DynamicRust\config.json`.
- مواقيت الصلاة من Aladhan API بطريقة الهيئة المصرية العامة للمساحة (Method 5) مع كاش محلي يومي؛
  عند عدم توفر النت يُستخدم حساب فلكي محلي بنفس الطريقة (فرق متوقع ≤ دقيقة) وتاريخ هجري جدولي تقريبي (± يوم).
- المشروع مرخّص **GPL-3.0** زي الأصل (شوف `LICENSE` و`NOTICE`).

## 🙏 Credits

تصميم شريط مواقيت الصلاة مستوحى من تصميم تطبيق [Poni](https://github.com/liimalim/Poni) (لقطة شاشة الـ Prayer Times) —
أعيد تنفيذ الفكرة هنا من الصفر داخل كود هذا المشروع (ريبو Poni لا يحتوي على سورس كود).

كل الفضل للمشروع الأصلي ولمؤلفه:
[AndrewQng/DynamicRust (Rustamic)](https://github.com/AndrewQng/DynamicRust) — شكرًا لمشاركة الكود مفتوح المصدر.
التعديلات في هذا الريبو (مواقيت وصلاة القاهرة والتنبيهات وبيلد Windows x64 فقط) مضافة فوقه وتحت نفس الرخصة.
