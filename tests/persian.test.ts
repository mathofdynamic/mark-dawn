import { describe, expect, it } from 'vitest'
import { compare, findFixes, type Rule } from '../src/lib/persian'

const all: Rule[] = ['letters', 'spaces', 'marks', 'digits']
const fix = (text: string, rules = all) => {
  let out = text
  for (const f of findFixes(text, rules).reverse()) out = out.slice(0, f.from) + f.after + out.slice(f.from + f.before.length)
  return out
}
describe('Persian clean-up', () => {
  it.each([
    ['كتاب علي', 'کتاب علی'],
    ['من می روم و نمی دانم', 'من می‌روم و نمی‌دانم'],
    ['کتاب ها و بزرگ ترین خانه های شهر', 'کتاب‌ها و بزرگ‌ترین خانه‌های شهر'],
    ['رفته ام خانه', 'رفته‌ام خانه'],
    ['سلام, خوبی?', 'سلام، خوبی؟'],
    ['سلام ، دنیا .', 'سلام، دنیا.'],
    ['سلام،دنیا', 'سلام، دنیا'],
    ['در سال 1405 نوشته شد', 'در سال ۱۴۰۵ نوشته شد'],
    ['٤ كتاب', '۴ کتاب'],
  ])('%s', (before, after) => expect(fix(before)).toBe(after))
  it.each([
    'نصب Node 22 با `می روم, 12?` انجام شد',
    'نشانی [سایت](https://example.com/a,b?x=12) است',
    'Hello, how are you? 123',
    'نسخهٔ v2.2 با Rust',
    '1. مورد',
    '- [ ] کار',
    '## عنوان',
    'آدرس https://a.ir/?q=1,2 بود',
    'قدیمی است',
    'آدمی خوب',
  ])('leaves alone: %s', (text) => expect(fix(text)).toBe(text))
  it('skips fenced code and keeps line positions', () => expect(fix('سلام,\n```\nكد, می روم?\n```\nعلي')).toBe('سلام،\n```\nكد, می روم?\n```\nعلی'))
  it('is stable when run twice', () => { const once = fix('كتاب ها می روند, خوب?'); expect(fix(once)).toBe(once) })
  it('marks only the changed words', () => expect(compare('من علي هستم', 'من علی هستم').after.filter(([, c]) => c)).toEqual([[' علی', true]]))
})
