import { settings } from '../settings'

export const fa: Record<string, string> = {
  'Read': 'خواندن', 'Edit': 'ویرایش', 'Split': 'دوبخشی',
  'New document': 'سند تازه', 'Open file…': 'باز کردن فایل…', 'Open folder…': 'باز کردن پوشه…',
  'Save': 'ذخیره', 'Save as…': 'ذخیره با نام…', 'Export as HTML…': 'خروجی HTML…', 'Print or save as PDF…': 'چاپ یا ذخیرهٔ PDF…',
  'Settings': 'تنظیمات', 'Close tab': 'بستن زبانه', 'Close': 'بستن', 'Cancel': 'انصراف', 'More': 'بیشتر',
  'Commands and files': 'فرمان‌ها و فایل‌ها', 'Find a command, file or heading': 'جست‌وجوی فرمان، فایل یا عنوان', 'Nothing matches': 'چیزی پیدا نشد',
  'Commands': 'فرمان‌ها', 'Files': 'فایل‌ها', 'Headings': 'عنوان‌ها', 'Outline': 'فهرست مطالب', 'Recent': 'اخیر', 'Open tabs': 'زبانه‌های باز',
  'Show or hide sidebar': 'نمایش یا پنهان کردن نوار کناری', 'Views': 'نماها', 'Open documents': 'سندهای باز',
  'Headings appear here as you write them.': 'عنوان‌های سند اینجا نمایش داده می‌شوند.',
  'Open a folder to keep its Markdown files at hand.': 'یک پوشه باز کنید تا فایل‌های مارک‌داون آن اینجا در دسترس باشند.',
  'No Markdown files in this folder.': 'در این پوشه فایل مارک‌داونی نیست.', 'Close folder': 'بستن پوشه',
  'Find': 'جست‌وجو', 'Replace': 'جایگزینی', 'Replace with': 'جایگزین با', 'Replace all': 'جایگزینی همه', 'Next match': 'مورد بعدی', 'Previous match': 'مورد قبلی',
  'Match case': 'حساس به بزرگی حروف', 'No results': 'یافت نشد', 'Find in document': 'جست‌وجو در سند',
  'Bold': 'درشت', 'Italic': 'کج', 'Strikethrough': 'خط‌خورده', 'Inline code': 'کد درون‌خطی', 'Heading': 'عنوان', 'Heading 1': 'عنوان ۱', 'Heading 2': 'عنوان ۲', 'Heading 3': 'عنوان ۳', 'Heading 4': 'عنوان ۴',
  'Bulleted list': 'فهرست نقطه‌ای', 'Numbered list': 'فهرست شماره‌دار', 'Task list': 'فهرست کارها', 'Quote': 'نقل‌قول', 'Link': 'پیوند', 'Image': 'تصویر', 'Table': 'جدول', 'Code block': 'بلوک کد', 'Divider': 'خط جداکننده', 'Formatting': 'قالب‌بندی',
  'Saved': 'ذخیره شد', 'Not saved yet': 'ذخیره نشده', 'Draft kept safe': 'پیش‌نویس محفوظ است', 'words': 'واژه', 'min read': 'دقیقه مطالعه', 'Line': 'خط', 'Column': 'ستون',
  'Direction: automatic': 'جهت متن: خودکار', 'Direction: left to right': 'جهت متن: چپ به راست', 'Direction: right to left': 'جهت متن: راست به چپ', 'Change text direction': 'تغییر جهت متن',
  'Appearance': 'ظاهر', 'Theme': 'پوسته', 'System': 'سیستم', 'Light': 'روشن', 'Sepia': 'کاغذی', 'Dark': 'تیره', 'Language': 'زبان برنامه',
  'Reading': 'خواندن متن', 'Reading font': 'قلم خواندن', 'Sans': 'ساده', 'Serif': 'کتابی', 'Text size': 'اندازهٔ متن', 'Page width': 'پهنای متن', 'Narrow': 'باریک', 'Comfortable': 'راحت', 'Wide': 'پهن', 'Full': 'تمام‌عرض',
  'Editing': 'نوشتن', 'Mono': 'هم‌عرض', 'Line numbers': 'شمارهٔ خط', 'Save automatically': 'ذخیرهٔ خودکار', 'Saves files a moment after you stop typing.': 'کمی بعد از توقف نوشتن، فایل را ذخیره می‌کند.',
  'Open files in': 'باز کردن فایل‌ها در حالت', 'Smaller': 'کوچک‌تر', 'Larger': 'بزرگ‌تر',
  'Read and write Markdown, in Persian and English.': 'خواندن و نوشتن مارک‌داون، به فارسی و انگلیسی.', 'or drop a file anywhere': 'یا یک فایل را اینجا رها کنید', 'Drop to open': 'برای باز کردن رها کنید',
  'This document is empty.': 'این سند خالی است.', 'Start writing': 'شروع نوشتن', 'Start writing…': 'بنویسید…', 'Copy': 'کپی', 'Copied': 'کپی شد', 'Untitled': 'بدون نام',
  'Save changes to “{0}”?': 'تغییرات «{0}» ذخیره شود؟', 'Your edits will be lost if you close it without saving.': 'اگر بدون ذخیره ببندید، ویرایش‌های شما از بین می‌رود.', 'Don’t save': 'ذخیره نکن',
  'This file changed on disk.': 'این فایل روی دیسک تغییر کرده است.', 'Another program saved a newer version of “{0}”.': 'برنامهٔ دیگری نسخهٔ تازه‌تری از «{0}» ذخیره کرده است.', 'Load that version': 'بارگذاری آن نسخه', 'Keep mine and overwrite': 'نگه داشتن نسخهٔ من',
  'Could not open “{0}”.': '«{0}» باز نشد.', 'Could not save “{0}”.': '«{0}» ذخیره نشد.', 'Could not find “{0}”.': '«{0}» پیدا نشد.', 'This file no longer exists.': 'این فایل دیگر وجود ندارد.', 'Text size {0}': 'اندازهٔ متن {0}', 'Exported': 'خروجی ساخته شد',
  'Something went wrong while showing this document.': 'هنگام نمایش سند خطایی رخ داد.', 'Dismiss': 'بستن پیام',
  'Clean up Persian text': 'اصلاح متن فارسی', 'Letters': 'حروف', 'Half-spaces': 'نیم‌فاصله‌ها', 'Punctuation': 'نشانه‌گذاری', 'Digits': 'رقم‌ها',
  'Nothing to correct.': 'چیزی برای اصلاح نیست.', 'And {0} more lines.': 'و {0} خط دیگر.', 'Correct {0} lines': 'اصلاح {0} خط', '{0} lines corrected': '{0} خط اصلاح شد',
  'Keep mine': 'نگه داشتن نسخهٔ من', 'Could not add the picture.': 'تصویر اضافه نشد.', 'Switch to editing to add a picture.': 'برای افزودن تصویر به حالت ویرایش بروید.',
  'Markdown symbols': 'نشانه‌های مارک‌داون', 'Only on the current line': 'فقط در خط جاری', 'Always': 'همیشه', 'Source font': 'قلم متن خام',
  'Focus mode': 'حالت تمرکز', 'Leave focus mode': 'خروج از حالت تمرکز', 'Press Esc to leave focus mode': 'برای خروج از حالت تمرکز، Esc را بزنید',
  'Reopen closed tab': 'باز کردن دوبارهٔ زبانهٔ بسته‌شده', 'Quick tour': 'آشنایی سریع',
}

export function t(key: string, ...args: string[]): string {
  const text = settings.value.language === 'fa' ? (fa[key] ?? key) : key
  return args.length ? text.replace(/\{(\d)\}/g, (_, i) => `\u2068${args[+i] ?? ''}\u2069`) : text
}
export const num = (n: number) => n.toLocaleString(settings.value.language === 'fa' ? 'fa-IR' : 'en-US')
