
### Badges

[![English Readme](https://img.shields.io/badge/English-Readme-green?style=flat)](https://github.com/AmirMmdDev/tasker/blob/main/README.md)
[![Persian Readme](https://img.shields.io/badge/Persian-Readme-green?style=flat)](https://github.com/AmirMmdDev/tasker/blob/main/README-fa.md)

[![Download | Windows](https://img.shields.io/badge/Download-Windows-0078D6?style=flat&logo=windows&logoColor=white)](https://github.com/AmirMmdDev/tasker/releases/download/1.0.2/)
<div dir="rtl">

# Tasker

برنامه‌ی دسکتاپ ویندوز برای مدیریت کارها، رویدادها و عادت‌ها، ساخته‌شده با Rust (کتابخانه‌های `tao` و `wry` روی WebView2) و رابط کاربری HTML/CSS/JavaScript.

## امکانات
- کار با اولویت، تاریخ، ساعت، توضیحات و زیرکار
- تقویم هفتگی با رویدادهای ساعت‌دار، تمام‌روز، روزانه و هفتگی
- ماتریس آیزنهاور، تایمر پومودورو و پیگیری عادت
- بخش درسی: دروس، تاریخ امتحان‌ها با شمارش معکوس، تایمر تمرکز با ثبت زمان مطالعه‌ی هر درس و هدف هفتگی
- تقویم میلادی یا شمسی که از Settings قابل تغییر است
- لیست‌های دلخواه، جستجو و چند پروفایل
- میانبرها: `n` کار جدید، `c` رویداد جدید، `t` تقویم این هفته
- ذخیره‌ی داده روی کامپیوتر خودتان (بدون همگام‌سازی ابری)

## پیش‌نیازها
- ویندوز ۱۰ یا ۱۱ نسخه‌ی ۶۴ بیتی
- Microsoft Edge WebView2 Runtime (روی بیشتر سیستم‌ها از قبل نصب است)

## نصب
۱. فایل `Tasker-Setup.exe` را اجرا کنید. فایل امضای دیجیتال ندارد و ممکن است SmartScreen هشدار دهد (**More info** و سپس **Run anyway**).

۲. محل نصب و در صورت تمایل یک فایل `.ico` برای شورتکات‌ها انتخاب کنید.

۳. برنامه را از دسکتاپ یا Start Menu باز کنید.

## طرز استفاده
- **کار سریع:** در کادر Add a task بنویسید و Enter بزنید.
- **رویداد:** روی **New Event** یا یک خانه‌ی خالی تقویم کلیک کنید.
- **ویرایش و حذف:** مورد را انتخاب کنید و از پنل راست استفاده کنید.
- **لیست‌ها:** با **New list** بسازید و با ✎ ویرایش کنید.
- **تنظیمات:** نام، پروفایل‌ها و زمان پومودورو.

## داده‌ها
داده‌ها در `%APPDATA%\Tasker\tasks.json` ذخیره می‌شوند. برای پشتیبان‌گیری، برنامه را ببندید و این فایل را کپی کنید. حذف برنامه آن را پاک نمی‌کند. پروفایل‌ها رمز عبور ندارند.

## ساخت از سورس
به Rust (با target زیر)، MinGW-w64 و NSIS نیاز دارید.

<div dir="ltr">

```
rustup target add x86_64-pc-windows-gnu
cargo build --release --target x86_64-pc-windows-gnu
makensis installer\tasker.nsi
```

</div>

خروجی در `installer\Tasker-Setup.exe` ساخته می‌شود.

## ساختار پروژه
<div dir="ltr">

```
src/main.rs              window and data storage
ui/index.html            interface and app logic
installer/tasker.nsi     Windows installer script
```

</div>

## محدودیت‌ها
- کشیدن و رها کردن، نمای ماهانه و دعوت افراد وجود ندارد.
- ویرایش یا حذف رویداد تکرارشونده روی کل سری اعمال می‌شود.
</div>

## سازندگان

- [@AmirMmdDev](https://github.com/AmirMmdDev)
- [@NYCDevM](https://github.com/NYCDevM)
