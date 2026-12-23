# راهنمای راه‌اندازی پروژه با Docker

سلام دنیا! این سند **فارسی و English** را در یک فایل کنار هم نشان می‌دهد. نسخهٔ 2.2 با Rust و TypeScript نوشته شده است (آزمایشی).

Markdown یک زبان نشانه‌گذاری ساده است که با حروف انگلیسی شروع می‌شود، اما این بند فارسی است.

This paragraph is fully English, so it reads from left to right, even though its neighbours are Persian.

## مراحل نصب

1. مخزن را با `git clone` دریافت کنید.
2. فایل `.env` را بسازید و مقدار `PORT=3000` را بنویسید.
3. Run the server and wait for the green light!
4. نشانی [صفحهٔ مستندات](https://example.com/docs) را باز کنید.

- [x] نصب Node.js نسخهٔ ۲۲
- [x] ساخت پایگاه داده
- [ ] اجرای آزمون‌ها با `npm test`

> «سادگی، نهایت پیچیدگی است.» این جمله را به Leonardo da Vinci نسبت می‌دهند.

```ts
// پیام خوش‌آمد
export function greet(name: string): string {
  const now = new Date()
  return `سلام ${name}, it is ${now.getFullYear()}`
}
```

## وضعیت بخش‌ها

| بخش | مسئول | Status | پیشرفت |
| --- | --- | --- | ---: |
| رابط کاربری | سارا | In review | ۸۰٪ |
| API پرداخت | رضا | Done | ۱۰۰٪ |
| مستندات | مریم | Not started | ۰٪ |

### Release notes

The new build fixes *three* problems and adds one more word: سلام. Read the [English guide](guide.md) next.[^1]

[^1]: شمارهٔ نسخه‌ها از Semantic Versioning پیروی می‌کند.
