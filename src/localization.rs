use eframe::egui;
use serde::{Deserialize, Serialize};
use unicode_bidi::{BidiInfo, Level};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Language {
    #[default]
    English,
    Persian,
}

pub fn set_language(ctx: &egui::Context, language: Language) {
    ctx.data_mut(|data| data.insert_temp(egui::Id::new("interface-language"), language));
}

pub fn is_persian(ctx: &egui::Context) -> bool {
    ctx.data(|data| data.get_temp::<Language>(egui::Id::new("interface-language")))
        == Some(Language::Persian)
}

pub fn tr(ui: &egui::Ui, label: &str) -> String {
    if is_persian(ui.ctx()) {
        persian_visual(persian(label))
    } else {
        label.to_owned()
    }
}

pub fn logical<'a>(ctx: &egui::Context, label: &'a str) -> &'a str {
    if is_persian(ctx) {
        persian(label)
    } else {
        label
    }
}

fn persian(label: &str) -> &str {
    match label {
        "File" => "پرونده",
        "Edit" => "ویرایش",
        "Format" => "قالب‌بندی",
        "Insert" => "درج",
        "View" => "نما",
        "Settings" => "تنظیمات",
        "Write" => "نوشتن",
        "Split" => "دو پنجره",
        "Read" => "خواندن",
        "Bold" => "درشت",
        "Italic" => "مورب",
        "Strike" => "خط‌خورده",
        "Strikethrough" => "خط‌خورده",
        "Heading" => "عنوان",
        "Heading 1" => "عنوان ۱",
        "Heading 2" => "عنوان ۲",
        "Heading 3" => "عنوان ۳",
        "Heading 4" => "عنوان ۴",
        "Heading 5" => "عنوان ۵",
        "Heading 6" => "عنوان ۶",
        "List" => "فهرست",
        "Bulleted list" => "فهرست نشانه‌دار",
        "Numbered list" => "فهرست شماره‌دار",
        "Task list" => "فهرست کارها",
        "Link" => "پیوند",
        "Image" => "تصویر",
        "Table" => "جدول",
        "Link…" => "پیوند…",
        "Image…" => "تصویر…",
        "Table…" => "جدول…",
        "Footnote…" => "پاورقی…",
        "Inline code" => "کد درون متن",
        "Code block" => "بلوک کد",
        "Block quote" => "نقل‌قول",
        "Horizontal rule" => "خط افقی",
        "New" => "جدید",
        "Open…" => "باز کردن…",
        "Save" => "ذخیره",
        "Save As…" => "ذخیره با نام…",
        "Reload from disk" => "بازخوانی پرونده",
        "Register Markdown file association…" => "ثبت برنامه برای پرونده‌های مارک‌داون…",
        "Exit" => "خروج",
        "Undo" => "واگرد",
        "Redo" => "بازانجام",
        "Find" => "جست‌وجو",
        "Find…" => "جست‌وجو…",
        "Find & Replace…" => "جست‌وجو و جایگزینی…",
        "Document outline" => "نمای ساختار سند",
        "Outline" => "ساختار سند",
        "Hide" => "پنهان",
        "Hide outline" => "پنهان کردن ساختار سند",
        "Full screen" => "تمام‌صفحه",
        "Full width" => "عرض کامل",
        "Settings…" => "تنظیمات…",
        "Unsaved edits" => "تغییرات ذخیره‌نشده",
        "Done" => "انجام شد",
        "Appearance" => "ظاهر",
        "Themes" => "پوسته‌ها",
        "Editor" => "ویرایشگر",
        "Reading" => "خواندن",
        "Interface font" => "قلم رابط کاربری",
        "Default" => "پیش‌فرض",
        "Theme contrast" => "کنتراست پوسته",
        "Popup opacity" => "کدری پنجره‌ها",
        "Background blur" => "تاری پس‌زمینه",
        "Customize colors" => "سفارشی‌سازی رنگ‌ها",
        "Document" => "سند",
        "Toolbar" => "نوار ابزار",
        "Text" => "متن",
        "Accent" => "رنگ تأکید",
        "Reset custom palette" => "بازنشانی رنگ‌های سفارشی",
        "Font" => "قلم",
        "Text size" => "اندازه متن",
        "Wrap long lines" => "شکستن خط‌های بلند",
        "Show line numbers" => "نمایش شماره خط",
        "Right-to-left alignment" => "تراز راست‌به‌چپ",
        "Link editor and preview scrolling" => "همگام‌سازی پیمایش ویرایشگر و پیش‌نمایش",
        "System" => "سیستم",
        "Daylight" => "روشن",
        "Graphite" => "گرافیت",
        "Sepia" => "سپیا",
        "Midnight" => "نیمه‌شب",
        "Mint" => "نعنا",
        "Lagoon" => "تالاب",
        "Glacier" => "یخچال",
        "Lavender" => "اسطوخودوس",
        "Orchid" => "ارکیده",
        "Rose" => "رز",
        "Peach" => "هلویی",
        "Sand" => "شنی",
        "Sage" => "مریم‌گلی",
        "Slate" => "سنگ‌لوح",
        "Dusk" => "گرگ‌ومیش",
        "Ocean" => "اقیانوس",
        "Pine" => "کاج",
        "Cocoa" => "کاکائو",
        "Ink" => "مرکب",
        "Custom" => "سفارشی",
        "Case" => "حساس به بزرگی حروف",
        "Whole word" => "واژه کامل",
        "Regex" => "عبارت باقاعده",
        "No matches" => "نتیجه‌ای یافت نشد",
        "Previous" => "قبلی",
        "Next" => "بعدی",
        "Replace" => "جایگزینی",
        "Close" => "بستن",
        "Replace with" => "جایگزین با",
        "Replace match" => "جایگزینی مورد فعلی",
        "Replace all" => "جایگزینی همه",
        "Source" => "متن مارک‌داون",
        "Preview" => "پیش‌نمایش",
        "Start writing Markdown…" => "شروع به نوشتن کنید…",
        "Start writing…" => "شروع به نوشتن کنید…",
        "Preview appears as you write." => "پیش‌نمایش هنگام نوشتن ظاهر می‌شود.",
        "Headings appear here as you write." => "عنوان‌ها هنگام نوشتن اینجا ظاهر می‌شوند.",
        "Unsaved changes" => "تغییرات ذخیره‌نشده",
        "Save your changes before continuing?" => "تغییرات قبل از ادامه ذخیره شوند؟",
        "Discard" => "صرف‌نظر",
        "Cancel" => "انصراف",
        "OK" => "تأیید",
        "Insert link" => "درج پیوند",
        "Insert image" => "درج تصویر",
        "Insert table" => "درج جدول",
        "Insert footnote" => "درج پاورقی",
        "Choose body rows and columns" => "تعداد سطرهای بدنه و ستون‌ها را انتخاب کنید",
        "Paste spreadsheet cells" => "چسباندن سلول‌های صفحه‌گسترده",
        "Paste tab-separated rows with at least two columns." => {
            "ردیف‌های جداشده با تب را با دست‌کم دو ستون بچسبانید."
        }
        "Footnote text" => "متن پاورقی",
        "Alt text" => "متن جایگزین",
        "Display text" => "متن پیوند",
        "Image path or URL" => "مسیر تصویر یا نشانی اینترنتی",
        "Destination" => "مقصد",
        "Browse…" => "انتخاب پرونده…",
        "Interface language" => "زبان رابط کاربری",
        "English" => "انگلیسی",
        "Persian" => "فارسی",
        "Close Settings · Esc" => "بستن تنظیمات با کلید فرار",
        "Widen the window to see the editor and preview side by side." => {
            "برای دیدن ویرایشگر و پیش‌نمایش کنار هم، پنجره را عریض‌تر کنید."
        }
        "Solo" => "خلوت",
        "Exit Solo" => "خروج از حالت خلوت",
        "Recent files" => "پرونده‌های اخیر",
        "New from template" => "سند جدید از الگو",
        "Blank" => "خالی",
        "Article" => "مقاله",
        "Meeting notes" => "یادداشت جلسه",
        "Checklist" => "فهرست کارها",
        "More" => "بیشتر",
        "No recent files" => "پروندهٔ اخیری وجود ندارد",
        "No findings" => "مشکلی پیدا نشد",
        "Characters" => "نویسه",
        "Lines" => "خط",
        "Go" => "برو",
        "Heading level skips a level" => "یک سطح عنوان جا افتاده است",
        "Image has no alt text" => "تصویر متن جایگزین ندارد",
        "Statistics" => "آمار سند",
        "Review" => "بازبینی",
        "Command palette" => "فرمان‌ها",
        "Go to line" => "رفتن به خط",
        "Table of contents" => "فهرست مطالب",
        "Export HTML…" => "خروجی اچ‌تی‌ام‌ال…",
        "Print…" => "چاپ…",
        _ => label,
    }
}

pub fn persian_visual(text: &str) -> String {
    let chars = text.chars().collect::<Vec<_>>();
    let mut joined = String::new();
    for (index, character) in chars.iter().copied().enumerate() {
        if character == '\u{200c}' || character == '\u{200d}' {
            continue;
        }
        let Some(forms) = arabic_forms(character) else {
            joined.push(character);
            continue;
        };
        let previous = index
            .checked_sub(1)
            .and_then(|index| chars.get(index))
            .and_then(|ch| arabic_forms(*ch));
        let next = chars.get(index + 1).and_then(|ch| arabic_forms(*ch));
        let joins_previous = forms[1] != '\0' && previous.is_some_and(|forms| forms[2] != '\0');
        let joins_next = forms[2] != '\0' && next.is_some_and(|forms| forms[1] != '\0');
        let slot = match (joins_previous, joins_next) {
            (false, false) => 0,
            (true, false) => 1,
            (false, true) => 2,
            (true, true) => 3,
        };
        joined.push(if forms[slot] == '\0' {
            character
        } else {
            forms[slot]
        });
    }
    let bidi = BidiInfo::new(&joined, Some(Level::rtl()));
    bidi.paragraphs
        .iter()
        .map(|paragraph| bidi.reorder_line(paragraph, paragraph.range.clone()))
        .collect::<Vec<_>>()
        .join("")
}

fn arabic_forms(character: char) -> Option<[char; 4]> {
    Some(match character {
        '\u{621}' => ['\u{fe80}', '\u{0}', '\u{0}', '\u{0}'],
        '\u{622}' => ['\u{fe81}', '\u{fe82}', '\u{0}', '\u{0}'],
        '\u{623}' => ['\u{fe83}', '\u{fe84}', '\u{0}', '\u{0}'],
        '\u{624}' => ['\u{fe85}', '\u{fe86}', '\u{0}', '\u{0}'],
        '\u{625}' => ['\u{fe87}', '\u{fe88}', '\u{0}', '\u{0}'],
        '\u{626}' => ['\u{fe89}', '\u{fe8a}', '\u{fe8b}', '\u{fe8c}'],
        '\u{627}' => ['\u{fe8d}', '\u{fe8e}', '\u{0}', '\u{0}'],
        '\u{628}' => ['\u{fe8f}', '\u{fe90}', '\u{fe91}', '\u{fe92}'],
        '\u{629}' => ['\u{fe93}', '\u{fe94}', '\u{0}', '\u{0}'],
        '\u{62a}' => ['\u{fe95}', '\u{fe96}', '\u{fe97}', '\u{fe98}'],
        '\u{62b}' => ['\u{fe99}', '\u{fe9a}', '\u{fe9b}', '\u{fe9c}'],
        '\u{62c}' => ['\u{fe9d}', '\u{fe9e}', '\u{fe9f}', '\u{fea0}'],
        '\u{62d}' => ['\u{fea1}', '\u{fea2}', '\u{fea3}', '\u{fea4}'],
        '\u{62e}' => ['\u{fea5}', '\u{fea6}', '\u{fea7}', '\u{fea8}'],
        '\u{62f}' => ['\u{fea9}', '\u{feaa}', '\u{0}', '\u{0}'],
        '\u{630}' => ['\u{feab}', '\u{feac}', '\u{0}', '\u{0}'],
        '\u{631}' => ['\u{fead}', '\u{feae}', '\u{0}', '\u{0}'],
        '\u{632}' => ['\u{feaf}', '\u{feb0}', '\u{0}', '\u{0}'],
        '\u{633}' => ['\u{feb1}', '\u{feb2}', '\u{feb3}', '\u{feb4}'],
        '\u{634}' => ['\u{feb5}', '\u{feb6}', '\u{feb7}', '\u{feb8}'],
        '\u{635}' => ['\u{feb9}', '\u{feba}', '\u{febb}', '\u{febc}'],
        '\u{636}' => ['\u{febd}', '\u{febe}', '\u{febf}', '\u{fec0}'],
        '\u{637}' => ['\u{fec1}', '\u{fec2}', '\u{fec3}', '\u{fec4}'],
        '\u{638}' => ['\u{fec5}', '\u{fec6}', '\u{fec7}', '\u{fec8}'],
        '\u{639}' => ['\u{fec9}', '\u{feca}', '\u{fecb}', '\u{fecc}'],
        '\u{63a}' => ['\u{fecd}', '\u{fece}', '\u{fecf}', '\u{fed0}'],
        '\u{641}' => ['\u{fed1}', '\u{fed2}', '\u{fed3}', '\u{fed4}'],
        '\u{642}' => ['\u{fed5}', '\u{fed6}', '\u{fed7}', '\u{fed8}'],
        '\u{643}' => ['\u{fed9}', '\u{feda}', '\u{fedb}', '\u{fedc}'],
        '\u{644}' => ['\u{fedd}', '\u{fede}', '\u{fedf}', '\u{fee0}'],
        '\u{645}' => ['\u{fee1}', '\u{fee2}', '\u{fee3}', '\u{fee4}'],
        '\u{646}' => ['\u{fee5}', '\u{fee6}', '\u{fee7}', '\u{fee8}'],
        '\u{647}' => ['\u{fee9}', '\u{feea}', '\u{feeb}', '\u{feec}'],
        '\u{648}' => ['\u{feed}', '\u{feee}', '\u{0}', '\u{0}'],
        '\u{649}' => ['\u{feef}', '\u{fef0}', '\u{fbe8}', '\u{fbe9}'],
        '\u{64a}' => ['\u{fef1}', '\u{fef2}', '\u{fef3}', '\u{fef4}'],
        '\u{671}' => ['\u{fb50}', '\u{fb51}', '\u{0}', '\u{0}'],
        '\u{677}' => ['\u{fbdd}', '\u{0}', '\u{0}', '\u{0}'],
        '\u{679}' => ['\u{fb66}', '\u{fb67}', '\u{fb68}', '\u{fb69}'],
        '\u{67a}' => ['\u{fb5e}', '\u{fb5f}', '\u{fb60}', '\u{fb61}'],
        '\u{67b}' => ['\u{fb52}', '\u{fb53}', '\u{fb54}', '\u{fb55}'],
        '\u{67e}' => ['\u{fb56}', '\u{fb57}', '\u{fb58}', '\u{fb59}'],
        '\u{67f}' => ['\u{fb62}', '\u{fb63}', '\u{fb64}', '\u{fb65}'],
        '\u{680}' => ['\u{fb5a}', '\u{fb5b}', '\u{fb5c}', '\u{fb5d}'],
        '\u{683}' => ['\u{fb76}', '\u{fb77}', '\u{fb78}', '\u{fb79}'],
        '\u{684}' => ['\u{fb72}', '\u{fb73}', '\u{fb74}', '\u{fb75}'],
        '\u{686}' => ['\u{fb7a}', '\u{fb7b}', '\u{fb7c}', '\u{fb7d}'],
        '\u{687}' => ['\u{fb7e}', '\u{fb7f}', '\u{fb80}', '\u{fb81}'],
        '\u{688}' => ['\u{fb88}', '\u{fb89}', '\u{0}', '\u{0}'],
        '\u{68c}' => ['\u{fb84}', '\u{fb85}', '\u{0}', '\u{0}'],
        '\u{68d}' => ['\u{fb82}', '\u{fb83}', '\u{0}', '\u{0}'],
        '\u{68e}' => ['\u{fb86}', '\u{fb87}', '\u{0}', '\u{0}'],
        '\u{691}' => ['\u{fb8c}', '\u{fb8d}', '\u{0}', '\u{0}'],
        '\u{698}' => ['\u{fb8a}', '\u{fb8b}', '\u{0}', '\u{0}'],
        '\u{6a4}' => ['\u{fb6a}', '\u{fb6b}', '\u{fb6c}', '\u{fb6d}'],
        '\u{6a6}' => ['\u{fb6e}', '\u{fb6f}', '\u{fb70}', '\u{fb71}'],
        '\u{6a9}' => ['\u{fb8e}', '\u{fb8f}', '\u{fb90}', '\u{fb91}'],
        '\u{6ad}' => ['\u{fbd3}', '\u{fbd4}', '\u{fbd5}', '\u{fbd6}'],
        '\u{6af}' => ['\u{fb92}', '\u{fb93}', '\u{fb94}', '\u{fb95}'],
        '\u{6b1}' => ['\u{fb9a}', '\u{fb9b}', '\u{fb9c}', '\u{fb9d}'],
        '\u{6b3}' => ['\u{fb96}', '\u{fb97}', '\u{fb98}', '\u{fb99}'],
        '\u{6ba}' => ['\u{fb9e}', '\u{fb9f}', '\u{0}', '\u{0}'],
        '\u{6bb}' => ['\u{fba0}', '\u{fba1}', '\u{fba2}', '\u{fba3}'],
        '\u{6be}' => ['\u{fbaa}', '\u{fbab}', '\u{fbac}', '\u{fbad}'],
        '\u{6c0}' => ['\u{fba4}', '\u{fba5}', '\u{0}', '\u{0}'],
        '\u{6c1}' => ['\u{fba6}', '\u{fba7}', '\u{fba8}', '\u{fba9}'],
        '\u{6c5}' => ['\u{fbe0}', '\u{fbe1}', '\u{0}', '\u{0}'],
        '\u{6c6}' => ['\u{fbd9}', '\u{fbda}', '\u{0}', '\u{0}'],
        '\u{6c7}' => ['\u{fbd7}', '\u{fbd8}', '\u{0}', '\u{0}'],
        '\u{6c8}' => ['\u{fbdb}', '\u{fbdc}', '\u{0}', '\u{0}'],
        '\u{6c9}' => ['\u{fbe2}', '\u{fbe3}', '\u{0}', '\u{0}'],
        '\u{6cb}' => ['\u{fbde}', '\u{fbdf}', '\u{0}', '\u{0}'],
        '\u{6cc}' => ['\u{fbfc}', '\u{fbfd}', '\u{fbfe}', '\u{fbff}'],
        '\u{6d0}' => ['\u{fbe4}', '\u{fbe5}', '\u{fbe6}', '\u{fbe7}'],
        '\u{6d2}' => ['\u{fbae}', '\u{fbaf}', '\u{0}', '\u{0}'],
        '\u{6d3}' => ['\u{fbb0}', '\u{fbb1}', '\u{0}', '\u{0}'],
        _ => return None,
    })
}
