// @vitest-environment jsdom
import { describe, expect, it } from 'vitest'
import { EditorState } from '@codemirror/state'
import { detectDir, lineDirs } from '../src/lib/direction'
import { clean, countWords, render, taskEdit } from '../src/lib/markdown'
import { findAll } from '../src/lib/search'
import { insertBlock, insertLink, tableFromTsv, toggleLines, toggleWrap, type LineKind } from '../src/lib/format'

const html = (s: string) => render(s).blocks.map((b) => clean(b.html)).join('')
const dom = (s: string) => { const d = document.createElement('div'); d.innerHTML = html(s); return d }

describe('direction', () => {
  it.each([
    ['سلام دنیا', 'rtl'],
    ['Hello world', 'ltr'],
    ['Markdown یک زبان نشانه‌گذاری ساده است', 'rtl'],
    ['سلام is the Persian word for hello, used every day', 'ltr'],
    ['نسخه Rust و Tauri آماده است', 'rtl'],
    ['`npm install foo bar baz` را اجرا کن', 'rtl'],
    ['https://example.com/a/b/c آدرس', 'rtl'],
    ['مشاهده [سایت](https://very.long.example.com/path)', 'rtl'],
    ['مرحباً بالعالم', 'rtl'],
    ['- [x] نصب Node.js نسخهٔ ۲۲', 'rtl'],
    ['1. [X] Node.js نصب', 'ltr'],
  ])('%s → %s', (text, dir) => expect(detectDir(text)).toBe(dir))
  it('has no opinion on symbols', () => expect(detectDir('--- 123 ۱۲۳')).toBeNull())
  it('keeps code LTR and blank lines with their neighbour', () =>
    expect(lineDirs(['سلام', '', '```', '# نظر', '```', '', 'Hi'])).toEqual(['rtl', 'rtl', 'ltr', 'ltr', 'ltr', 'rtl', 'ltr']))
})

it('keeps a mixed list on one side in the editor too', () => {
  expect(lineDirs(['1. مخزن را بگیرید', '2. فایل را بسازید', '3. Run the server', '', 'Done'])).toEqual(['rtl', 'rtl', 'rtl', 'rtl', 'ltr'])
  expect(lineDirs(['- one two three', '- four five six', '- سلام'])).toEqual(['ltr', 'ltr', 'ltr'])
})

describe('render', () => {
  it('gives every paragraph its own direction in one file', () => {
    const d = dom('سلام به Markdown\n\nEnglish paragraph\n\n# عنوان')
    expect([...d.querySelectorAll('p,h1')].map((e) => e.getAttribute('dir'))).toEqual(['rtl', 'ltr', 'rtl'])
  })
  it('never alters or reorders the characters', () => {
    const line = 'سلام دنیا! می‌نویسم با Markdown و Rust نسخه 2.2 (آزمایشی).'
    expect(dom(line).textContent!.trim()).toBe(line)
  })
  it('keeps a mixed list on one side while each item reads its own way', () => {
    const d = dom('- مورد اول فارسی\n- مورد دوم فارسی\n- English item!')
    expect(d.querySelector('ul')!.getAttribute('dir')).toBe('rtl')
    expect(d.querySelector('li:last-child .own')!.getAttribute('dir')).toBe('ltr')
  })
  it('sets table and cell direction', () => {
    const d = dom('| بخش | مقدار |\n| --- | ---: |\n| فارسی | Done |')
    expect(d.querySelector('.table')!.getAttribute('dir')).toBe('rtl')
    expect(d.querySelectorAll('td')[1].getAttribute('dir')).toBe('ltr')
  })
  it('removes active content and shows component tags as text', () => {
    const d = dom('<img src=x onerror="alert(1)">\n\n<script>alert(1)</script>\n\nUse <Button> here\n\n[x](javascript:alert(1))\n\n<iframe src="//a"></iframe>')
    expect(d.querySelector('script,iframe,button,[onerror]')).toBeNull()
    expect(d.querySelector('a[href^="javascript"]')).toBeNull()
    expect(d.textContent).toContain('<Button>')
  })
  it('keeps useful raw HTML', () => expect(dom('<details><summary>More</summary>\n\nHidden\n\n</details>').querySelector('summary')).not.toBeNull())
  it('reports lines, headings and unique Persian anchors', () => {
    const r = render('---\ntitle: a\n---\n\n# سلام دنیا\n\ntext\n\n# سلام دنیا')
    expect(r.headings.map((h) => [h.line, h.id])).toEqual([[4, 'سلام-دنیا'], [8, 'سلام-دنیا-1']])
  })
  it('produces identical HTML for a block wherever it sits', () =>
    expect(render('a\n\n- x\n- y').blocks[1].html).toBe(render('a\n\nb\n\n- x\n- y').blocks[2].html))
  it('renders footnotes and tasks', () => {
    const d = dom('- [x] done\n- [ ] open\n\ntext[^1]\n\n[^1]: note')
    expect(d.querySelectorAll('input[type=checkbox]').length).toBe(2)
    expect(d.querySelector('.footnotes')).not.toBeNull()
  })
})

describe('tasks', () => {
  const flip = (s: string, line: number) => { const e = taskEdit(s, line)!; return s.slice(0, e.at) + e.insert + s.slice(e.at + 1) }
  it('flips only the right line', () => {
    expect(flip('a\n- [ ] one\n- [x] two', 1)).toBe('a\n- [x] one\n- [x] two')
    expect(flip('a\n- [ ] one\n- [x] two', 2)).toBe('a\n- [ ] one\n- [ ] two')
    expect(flip('> 1. [ ] q', 0)).toBe('> 1. [x] q')
  })
  it('ignores lines that are not tasks', () => expect(taskEdit('hello [ ]', 0)).toBeNull())
})

describe('search', () => {
  it('matches Persian and Arabic letter forms', () => expect(findAll('كتاب علي و کتاب علی', { text: 'کتاب علی', matchCase: false })).toHaveLength(2))
  it('treats symbols literally', () => expect(findAll('a.b axb', { text: 'a.b', matchCase: false })).toEqual([[0, 3]]))
  it('respects case', () => expect(findAll('Aa', { text: 'a', matchCase: true })).toEqual([[1, 2]]))
})

describe('formatting', () => {
  const mk = (doc: string, a: number, h = a) => EditorState.create({ doc, selection: { anchor: a, head: h } })
  const wrap = (s: EditorState, m: string) => s.update(toggleWrap(s, m)).state
  const lines = (s: EditorState, k: LineKind) => s.update(toggleLines(s, k)).state
  it('bold twice returns to the original', () => {
    const once = wrap(mk('a word b', 2, 6), '**')
    expect(once.doc.toString()).toBe('a **word** b')
    expect(wrap(once, '**').doc.toString()).toBe('a word b')
  })
  it('uses the word under the caret and removes it again', () => {
    const once = wrap(mk('سلام دنیا', 1), '**')
    expect(once.doc.toString()).toBe('**سلام** دنیا')
    expect(wrap(once, '**').doc.toString()).toBe('سلام دنیا')
  })
  it('does not confuse italic with bold', () => {
    const bold = mk('**x**', 2, 3)
    const both = wrap(bold, '*')
    expect(both.doc.toString()).toBe('***x***')
    expect(wrap(both, '*').doc.toString()).toBe('**x**')
    expect(wrap(both, '**').doc.toString()).toBe('*x*')
  })
  it('keeps spaces outside markers', () => expect(wrap(mk('a word b', 1, 7), '**').doc.toString()).toBe('a **word** b'))
  it('changes every selected line, switches kind, and toggles off', () => {
    const n = lines(mk('one\n\ntwo', 0, 8), 'number')
    expect(n.doc.toString()).toBe('1. one\n\n2. two')
    const t = lines(n, 'task')
    expect(t.doc.toString()).toBe('- [ ] one\n\n- [ ] two')
    expect(lines(t, 'task').doc.toString()).toBe('one\n\ntwo')
  })
  it('replaces a heading instead of stacking #', () => expect(lines(mk('## Title', 4), 'h1').doc.toString()).toBe('# Title'))
  it('does not run past a selection that ends at a line start', () => expect(lines(mk('a\nb', 0, 1), 'quote').doc.toString()).toBe('> a\nb'))
  it('inserts links and spaced blocks', () => {
    const s = mk('go', 0, 2)
    expect(s.update(insertLink(s)).state.doc.toString()).toBe('[go](https://)')
    const b = mk('a\nb', 1)
    expect(b.update(insertBlock(b, '---')).state.doc.toString()).toBe('a\n\n---\n\nb')
  })
  it('turns spreadsheet cells into a table', () => {
    expect(tableFromTsv('a\tb\n1\tx|y')).toBe('| a | b |\n| --- | --- |\n| 1 | x\\|y |')
    expect(tableFromTsv('plain\ntext')).toBeNull()
  })
})
it('counts Persian words with half-spaces once', () => expect(countWords('می‌نویسم سلام, hello-world')).toBe(3))
it('does not count a ticked box as a word', () => expect(countWords('- [x] done')).toBe(countWords('- [ ] done')))
