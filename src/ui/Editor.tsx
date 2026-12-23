import { effect } from '@preact/signals'
import { useEffect, useRef } from 'preact/hooks'
import { Compartment, EditorSelection, EditorState, Prec, RangeSetBuilder, StateEffect, StateField, type Extension, type Text } from '@codemirror/state'
import { Decoration, Direction, drawSelection, dropCursor, EditorView, highlightActiveLine, keymap, lineNumbers, placeholder, type DecorationSet } from '@codemirror/view'
import { defaultKeymap, history, historyKeymap, indentLess, indentMore } from '@codemirror/commands'
import { markdown, markdownLanguage } from '@codemirror/lang-markdown'
import { indentUnit, syntaxHighlighting } from '@codemirror/language'
import { languages } from '@codemirror/language-data'
import { active, addImage, cursor, finding, jump, live, topLine, type Doc } from '../state'
import { settings } from '../settings'
import { t } from '../lib/i18n'
import { tokens } from '../lib/tokens'
import { itemStart, lineDirs, remembered, type DirMode } from '../lib/direction'
import { tableFromTsv } from '../lib/format'
import type { Span } from '../lib/search'
import { drives, follow, isDriver, report } from './sync'
import { followLinks, live as formatted } from './live'
import { selectionBar } from './selection'

// ---- Direction: each line gets its own, so Persian and English lines each read correctly.
const setDir = StateEffect.define<DirMode>()
const lineMark = (dir: string) => Decoration.line({ attributes: { dir } })
const RTL = lineMark('rtl')
const LTR = lineMark('ltr')
/** An item in the other language: the list keeps its side, the sentence reads its own way. */
const inner = {
  rtl: Decoration.mark({ class: 'own-dir', attributes: { dir: 'rtl' }, bidiIsolate: Direction.RTL }),
  ltr: Decoration.mark({ class: 'own-dir', attributes: { dir: 'ltr' }, bidiIsolate: Direction.LTR }),
}
function dirMarks(doc: Text, mode: DirMode): DecorationSet {
  const builder = new RangeSetBuilder<Decoration>()
  const dirs = mode === 'auto' ? lineDirs(doc.iterLines()) : null
  let n = 0
  let pos = 0
  for (const line of doc.iterLines()) {
    const dir = dirs ? dirs[n++] : (mode as 'rtl' | 'ltr')
    builder.add(pos, pos, dir === 'rtl' ? RTL : LTR)
    const start = dirs ? itemStart(line) : 0
    const own = start && start < line.length ? remembered(line) : null
    if (own && own !== dir) builder.add(pos + start, pos + line.length, inner[own])
    pos += line.length + 1
  }
  return builder.finish()
}
const direction = StateField.define<{ mode: DirMode; marks: DecorationSet }>({
  create: (state) => ({ mode: 'auto', marks: dirMarks(state.doc, 'auto') }),
  update(value, tr) {
    let mode = value.mode
    for (const e of tr.effects) if (e.is(setDir)) mode = e.value
    return tr.docChanged || mode !== value.mode ? { mode, marks: dirMarks(tr.newDoc, mode) } : value
  },
  // Lowest precedence puts the isolating element outside every other mark.
  provide: (f) => [Prec.lowest(EditorView.decorations.from(f, (v) => v.marks)), EditorView.bidiIsolatedRanges.from(f, (v) => v.marks)],
})

// ---- Search highlights
export const setMatches = StateEffect.define<{ spans: Span[]; current: number }>()
const hit = Decoration.mark({ class: 'hit' })
const hitNow = Decoration.mark({ class: 'hit now' })
const matches = StateField.define<DecorationSet>({
  create: () => Decoration.none,
  update(value, tr) {
    for (const e of tr.effects)
      if (e.is(setMatches)) return Decoration.set(e.value.spans.map(([a, b], i) => (i === e.value.current ? hitNow : hit).range(a, b)))
    return value.map(tr.changes)
  },
  provide: (f) => EditorView.decorations.from(f),
})

const LIST = /^\s*(?:[-+*]|\d{1,9}[.)])\s/
const paste = EditorView.domEventHandlers({
  paste(event, view) {
    const picture = [...(event.clipboardData?.files ?? [])].find((f) => f.type.startsWith('image/'))
    if (picture && !event.clipboardData?.getData('text/plain')) {
      event.preventDefault()
      const type = picture.type.split('/')[1].replace('jpeg', 'jpg').replace('svg+xml', 'svg')
      const time = new Date().toLocaleString('sv-SE').replace(/[-:]/g, '').replace(' ', '-')
      void picture.arrayBuffer().then((data) => addImage({ name: `image-${time}.${type}`, data: new Uint8Array(data) }))
      return true
    }
    const text = event.clipboardData?.getData('text/plain') ?? ''
    const { from, to, empty } = view.state.selection.main
    const table = tableFromTsv(text)
    if (table) {
      view.dispatch(view.state.replaceSelection(table), { userEvent: 'input.paste', scrollIntoView: true })
    } else if (!empty && /^https?:\/\/\S+$/.test(text.trim()) && !view.state.sliceDoc(from, to).includes('\n')) {
      view.dispatch({ changes: { from, to, insert: `[${view.state.sliceDoc(from, to)}](${text.trim()})` }, userEvent: 'input.paste' })
    } else return false
    event.preventDefault()
    return true
  },
})

/**
 * Home and End go to where the text starts and ends. The default follows the visual
 * edge, which in «سلام word» lands before "word" instead of after it.
 */
const lineEdge = (end: boolean, extend: boolean) => (view: EditorView) => {
  const { state } = view
  view.dispatch({
    selection: EditorSelection.create(state.selection.ranges.map((range) => {
      const line = state.doc.lineAt(range.head)
      const edge = end ? line.to : line.from
      const here = view.coordsAtPos(range.head, range.assoc || (end ? 1 : -1))
      const there = view.coordsAtPos(edge, end ? -1 : 1)
      const sameRow = !here || !there || Math.abs(here.top - there.top) < (here.bottom - here.top) / 2
      const to = sameRow ? EditorSelection.cursor(edge, end ? -1 : 1) : view.moveToLineBoundary(range, end)
      return extend ? EditorSelection.range(range.anchor, to.head) : to
    }), state.selection.mainIndex),
    scrollIntoView: true, userEvent: 'select',
  })
  return true
}

/** Shift+Space joins Persian word parts («می‌روم»). After Latin text it stays a normal space. */
const halfSpace = (view: EditorView) => {
  view.dispatch(view.state.changeByRange(({ from, to }) => {
    const before = view.state.sliceDoc(Math.max(0, from - 1), from)
    const insert = before === '\u200c' ? '' : /[\u0600-\u06FF\uFB50-\uFDFF]/.test(before) ? '\u200c' : ' '
    return { changes: { from, to, insert }, range: EditorSelection.cursor(from + insert.length) }
  }), { userEvent: 'input.type', scrollIntoView: true })
  return true
}

const gutter = new Compartment()
const hint = new Compartment()
const look = new Compartment()
const options = new Compartment()
const chosen = () => {
  const s = settings.value
  return [
    indentUnit.of(' '.repeat(s.indent)), EditorView.contentAttributes.of({ spellcheck: String(s.spellcheck) }),
    EditorView.editorAttributes.of({ class: s.activeLine ? 'mark-line' : '' }),
  ]
}
/** Keeps the line being written in the middle; clicking around does not move the page. */
const typewriter = EditorView.updateListener.of((u) => {
  if (!settings.peek().typewriter || !u.selectionSet || u.transactions.some((tr) => tr.isUserEvent('select.pointer'))) return
  requestAnimationFrame(() => u.view.dispatch({ effects: EditorView.scrollIntoView(u.view.state.selection.main.head, { y: 'center' }) }))
})
/** Split view shows plain source; the page next to it already shows the result. */
const lookFor = (doc: Doc | null) => (doc && doc.mode.value === 'edit' && settings.value.symbols === 'line' ? formatted : [])
const extensions = (): Extension[] => [
  history(), drawSelection(), dropCursor(), EditorView.lineWrapping, EditorState.allowMultipleSelections.of(true),
  EditorView.perLineTextDirection.of(true), highlightActiveLine(), options.of([]), typewriter,
  gutter.of(settings.peek().lineNumbers ? lineNumbers() : []), hint.of(placeholder(t('Start writing…'))),
  EditorView.contentAttributes.of({ 'aria-label': 'Markdown' }),
  markdown({ base: markdownLanguage, codeLanguages: languages }), syntaxHighlighting(tokens),
  direction, matches, paste, look.of([]), followLinks, selectionBar,
  keymap.of([
    {
      key: 'Tab',
      run: (view) => {
        const { state } = view
        if (!state.selection.main.empty || LIST.test(state.doc.lineAt(state.selection.main.head).text)) return indentMore(view)
        view.dispatch(state.replaceSelection(' '.repeat(settings.peek().indent)))
        return true
      },
      shift: indentLess,
    },
    { key: 'Shift-Space', run: halfSpace },
    { key: 'End', run: lineEdge(true, false), shift: lineEdge(true, true) },
    { key: 'Home', run: lineEdge(false, false), shift: lineEdge(false, true) },
    ...historyKeymap, ...defaultKeymap.filter((k) => k.key !== 'Mod-/' && k.key !== 'Mod-i'),
  ]),
]

export const editorView: { current: EditorView | null } = { current: null }

export default function Editor({ hidden }: { hidden?: boolean }) {
  const host = useRef<HTMLDivElement>(null)

  useEffect(() => {
    let doc: Doc | null = null
    const view = new EditorView({
      parent: host.current!,
      state: EditorState.create({ extensions: extensions() }),
      dispatchTransactions(trs, view) {
        view.update(trs)
        if (!doc) return
        if (trs.some((tr) => tr.docChanged)) doc.text.value = view.state.doc.toString()
        if (trs.some((tr) => tr.docChanged || tr.selection)) place()
      },
    })
    editorView.current = view
    drives('editor', view.dom)
    const place = () => {
      const { head } = view.state.selection.main
      const line = view.state.doc.lineAt(head)
      cursor.value = { line: line.number, column: head - line.from + 1 }
    }
    const visible = () => view.dom.offsetParent !== null
    // Clear of the floating format bar
    const pad = settings.peek().formatBar ? 72 : 28
    const scrollTo = (line: number) => {
      const whole = Math.min(Math.floor(line), view.state.doc.lines - 1)
      if (line <= 0) return void (view.scrollDOM.scrollTop = 0)
      const block = view.lineBlockAt(view.state.doc.line(whole + 1).from)
      view.scrollDOM.scrollTop = block.top + block.height * (line - whole) + view.documentPadding.top - pad
    }

    live.caret = () => view.state.selection.main.head
    live.mark = (spans, current) =>
      view.dispatch({
        effects: [setMatches.of({ spans, current }), ...(spans[current] ? [EditorView.scrollIntoView(spans[current][0], { y: 'center' })] : [])],
      })

    /** Formatting and fonts change line heights just after opening, so check the landing a few times. */
    const land = (target: Doc, at: number) => {
      let touched = false
      const stop = () => (touched = true)
      const inputs = ['wheel', 'keydown', 'pointerdown', 'touchstart'] as const
      inputs.forEach((type) => view.dom.addEventListener(type, stop, { passive: true }))
      const go = () => view.dispatch({ effects: EditorView.scrollIntoView(at, { y: 'start', yMargin: pad }) })
      const check = (left: number) => {
        if (touched || doc !== target || editorView.current !== view || !left) return inputs.forEach((type) => view.dom.removeEventListener(type, stop))
        const box = view.coordsAtPos(at)
        const off = box ? box.top - view.scrollDOM.getBoundingClientRect().top - pad : Infinity
        if (Math.abs(off) > 12) go()
        setTimeout(() => check(left - 1), 90)
      }
      go()
      setTimeout(() => check(6), 60)
    }

    const stopDoc = effect(() => {
      const next = active.value
      if (next === doc) return
      if (doc) doc.editor = view.state
      doc = next
      live.doc = next
      live.dispatch = next ? (spec) => view.dispatch(spec) : null
      if (!next) return
      const text = next.text.peek()
      view.setState(next.editor ?? EditorState.create({ doc: text, extensions: extensions() }))
      view.dispatch({ effects: [setDir.of(next.dir.peek()), gutter.reconfigure(settings.peek().lineNumbers ? lineNumbers() : [])] })
      place()
      requestAnimationFrame(() => {
        if (doc !== next || !visible()) return
        // Lines off screen only have estimated heights, so let the editor measure its way there.
        const at = view.state.doc.line(Math.min(Math.round(next.line) + 1, view.state.doc.lines)).from
        if (next.line > 0) land(next, at)
        if (next.mode.peek() === 'edit' && !finding.peek()) view.focus()
      })
    })
    const stopDir = effect(() => {
      const dir = active.value?.dir.value
      if (dir && view.state.field(direction, false)?.mode !== dir) view.dispatch({ effects: setDir.of(dir) })
    })
    const stopSettings = effect(() => {
      const { lineNumbers: numbers } = settings.value
      view.dispatch({ effects: [gutter.reconfigure(numbers ? lineNumbers() : []), hint.reconfigure(placeholder(t('Start writing…')))] })
      view.requestMeasure()
    })
    const stopOptions = effect(() => {
      void active.value
      view.dispatch({ effects: options.reconfigure(chosen()) })
    })
    const stopLook = effect(() => {
      const next = lookFor(active.value)
      view.dispatch({ effects: look.reconfigure(next) })
    })
    const stopFollow = follow('editor', scrollTo)
    const stopJump = effect(() => {
      const to = jump.value
      if (!to || !visible()) return
      topLine.value = to.line
      const line = view.state.doc.line(Math.min(to.line + 1, view.state.doc.lines))
      view.dispatch({ selection: { anchor: line.to }, effects: EditorView.scrollIntoView(line.from, { y: 'start', yMargin: pad }) })
      view.focus()
    })

    let frame = 0
    const onScroll = () => {
      if (frame || !doc || !isDriver('editor')) return
      frame = requestAnimationFrame(() => {
        frame = 0
        if (!doc || !visible()) return
        const top = view.scrollDOM.scrollTop - view.documentPadding.top + pad
        const block = view.lineBlockAtHeight(Math.max(0, top))
        const whole = view.state.doc.lineAt(block.from).number - 1
        doc.line = view.scrollDOM.scrollTop < 4 ? 0 : whole + Math.min(1, Math.max(0, (top - block.top) / block.height))
        topLine.value = doc.line
        report('editor', doc.line)
      })
    }
    view.scrollDOM.addEventListener('scroll', onScroll, { passive: true })
    return () => {
      if (doc) doc.editor = view.state
      stopDoc(); stopOptions(); stopLook(); stopDir(); stopSettings(); stopFollow(); stopJump()
      cancelAnimationFrame(frame)
      live.doc = live.dispatch = live.mark = live.caret = null
      editorView.current = null
      view.destroy()
    }
  }, [])

  return <div class="editor" ref={host} data-font={settings.value.editorFont} hidden={hidden} />
}
