import { syntaxTree } from '@codemirror/language'
import type { Range } from '@codemirror/state'
import { Decoration, EditorView, ViewPlugin, WidgetType, type DecorationSet, type ViewUpdate } from '@codemirror/view'
import { active } from '../state'
import { platform } from '../platform'
import { taskEdit } from '../lib/markdown'
import { detectDir } from '../lib/direction'
import { openLink } from '../links'

/**
 * Writing in the formatted page: Markdown symbols are hidden, except on the
 * lines being edited. The document itself is never changed by any of this.
 */
class Mark extends WidgetType {
  constructor(readonly text: string, readonly kind: string) { super() }
  eq(other: Mark) { return other.text === this.text && other.kind === this.kind }
  toDOM() {
    const el = document.createElement('span')
    el.className = `lv-mark ${this.kind}`
    el.textContent = this.text
    return el
  }
}
class Box extends WidgetType {
  constructor(readonly checked: boolean) { super() }
  eq(other: Box) { return other.checked === this.checked }
  toDOM(view: EditorView) {
    const wrap = document.createElement('span')
    wrap.className = 'lv-mark'
    const box = document.createElement('input')
    box.type = 'checkbox'
    box.className = 'lv-box'
    box.checked = this.checked
    box.setAttribute('aria-label', 'Task')
    box.onmousedown = (e) => e.preventDefault()
    box.onclick = (e) => {
      e.preventDefault()
      const line = view.state.doc.lineAt(view.posAtDOM(wrap))
      const change = taskEdit(line.text, 0)
      if (change) view.dispatch({ changes: { from: line.from + change.at, to: line.from + change.at + 1, insert: change.insert }, userEvent: 'input' })
    }
    wrap.append(box)
    return wrap
  }
  ignoreEvent() { return true }
}
class Picture extends WidgetType {
  constructor(readonly src: string, readonly alt: string) { super() }
  eq(other: Picture) { return other.src === this.src && other.alt === this.alt }
  toDOM(view: EditorView) {
    // The outer element must never be replaced: the editor would read that as typing.
    const wrap = document.createElement('span')
    wrap.className = 'lv-picture'
    wrap.contentEditable = 'false'
    const img = document.createElement('img')
    img.className = 'lv-image'
    img.alt = this.alt
    img.src = this.src
    img.onload = () => view.requestMeasure()
    img.onerror = () => {
      const missing = document.createElement('span')
      missing.className = 'lv-missing'
      missing.textContent = this.alt || 'image'
      img.replaceWith(missing)
      view.requestMeasure()
    }
    wrap.append(img)
    return wrap
  }
  ignoreEvent() { return false }
}
class Rule extends WidgetType {
  eq() { return true }
  toDOM() {
    const el = document.createElement('span')
    el.className = 'lv-rule'
    return el
  }
  ignoreEvent() { return false }
}

const hide = Decoration.replace({})
const lineOf = (cls: string) => Decoration.line({ class: cls })
const code = lineOf('lv-code')
const codeFirst = lineOf('lv-code first')
const codeLast = lineOf('lv-code last')
const quote = lineOf('lv-quote')
const table = lineOf('lv-table')
const PREFIX = /^([ \t>]*?)([ \t]*)([-+*]|\d{1,9}[.)])[ \t]+(\[([ xX])\][ \t]+)?/

function build(view: EditorView): DecorationSet {
  const { state } = view
  const { doc } = state
  const out: Range<Decoration>[] = []
  const editing = new Set<number>()
  if (view.hasFocus)
    for (const range of state.selection.ranges)
      for (let n = doc.lineAt(range.from).number; n <= doc.lineAt(range.to).number; n++) editing.add(n)
  const open = (pos: number) => editing.has(doc.lineAt(pos).number)
  const conceal = (from: number, to: number) => { if (to > from) out.push(hide.range(from, to)) }
  const eachLine = (from: number, to: number, act: (start: number, i: number, last: boolean) => void) => {
    const first = doc.lineAt(from).number
    const end = doc.lineAt(to).number
    for (let n = first; n <= end; n++) act(doc.line(n).from, n - first, n === end)
  }
  const quoted = new Set<number>()

  for (const { from, to } of view.visibleRanges) {
    syntaxTree(state).iterate({
      from, to,
      enter(node) {
        const { name } = node
        const heading = /^ATXHeading(\d)$/.exec(name)
        if (heading) out.push(lineOf(`lv-h${heading[1]}`).range(doc.lineAt(node.from).from))
        else if (name === 'HeaderMark') {
          if (open(node.from) || !node.node.parent?.name.startsWith('ATX')) return
          const opening = node.from === node.node.parent.from
          conceal(opening ? node.from : node.from - 1, opening ? Math.min(node.to + 1, doc.lineAt(node.to).to) : node.to)
        } else if (name === 'EmphasisMark' || name === 'StrikethroughMark') {
          if (!open(node.from)) conceal(node.from, node.to)
        } else if (name === 'InlineCode') {
          out.push(Decoration.mark({ class: 'lv-inline' }).range(node.from, node.to))
        } else if (name === 'CodeMark') {
          if (node.node.parent?.name === 'InlineCode' && !open(node.from)) conceal(node.from, node.to)
        } else if (name === 'FencedCode') {
          eachLine(node.from, node.to, (start, i, last) => out.push((i === 0 ? codeFirst : last ? codeLast : code).range(start)))
        } else if (name === 'Table') {
          eachLine(node.from, node.to, (start) => out.push(table.range(start)))
          return false
        } else if (name === 'Blockquote') {
          eachLine(node.from, node.to, (start) => { if (!quoted.has(start)) { quoted.add(start); out.push(quote.range(start)) } })
        } else if (name === 'QuoteMark') {
          if (!open(node.from)) conceal(node.from, doc.sliceString(node.to, node.to + 1) === ' ' ? node.to + 1 : node.to)
        } else if (name === 'HorizontalRule') {
          if (!open(node.from)) out.push(Decoration.replace({ widget: new Rule() }).range(node.from, node.to))
        } else if (name === 'Image') {
          const url = node.node.getChild('URL')
          if (!url || open(node.from) || doc.lineAt(node.from).number !== doc.lineAt(node.to).number) return false
          const alt = /^!\[([^\]]*)\]/.exec(doc.sliceString(node.from, node.to))?.[1] ?? ''
          const src = platform.imageUrl(doc.sliceString(url.from, url.to).replace(/^<|>$/g, ''), active.peek()?.path.peek() ?? null)
          out.push(Decoration.replace({ widget: new Picture(src, alt) }).range(node.from, node.to))
          return false
        } else if (name === 'Link') {
          const marks = node.node.getChildren('LinkMark')
          const crosses = doc.lineAt(node.from).number !== doc.lineAt(node.to).number
          if (!node.node.getChild('URL') || marks.length < 2 || crosses || open(node.from)) return
          // An empty link keeps its address visible, otherwise there would be nothing to see.
          if (marks[1].from === marks[0].to) return
          conceal(marks[0].from, marks[0].to)
          conceal(marks[1].from, node.to)
        } else if (name === 'ListItem') {
          const line = doc.lineAt(node.from)
          const found = PREFIX.exec(line.text)
          if (!found) return
          const depth = Math.min(6, Math.floor(found[2].replace(/\t/g, '    ').length / 2))
          out.push(Decoration.line({ class: 'lv-item', attributes: { style: `--depth:${depth}` } }).range(line.from))
          if (open(line.from)) return
          const start = line.from + found[1].length
          const end = line.from + found[0].length
          const list = node.node.parent ?? node.node
          const persian = detectDir(doc.sliceString(list.from, Math.min(list.to, list.from + 1500))) === 'rtl'
          const number = parseInt(found[3], 10)
          const widget = found[4] ? new Box(found[5] !== ' ')
            : isNaN(number) ? new Mark('•', 'bullet')
            : new Mark(`${persian ? number.toLocaleString('fa-IR', { useGrouping: false }) : number}.`, 'number')
          if (end > start) out.push(Decoration.replace({ widget }).range(start, end))
        }
        return
      },
    })
  }
  return Decoration.set(out, true)
}

const plugin = ViewPlugin.fromClass(
  class {
    decorations: DecorationSet
    pressed = false
    constructor(readonly view: EditorView) {
      this.decorations = build(view)
      addEventListener('mouseup', this.release)
    }
    // Symbols must not appear under a held mouse button, or the text would slide mid-click.
    release = () => {
      if (!this.pressed) return
      this.pressed = false
      this.view.dispatch({})
    }
    update(update: ViewUpdate) {
      if (this.pressed && !update.docChanged) return
      this.decorations = build(update.view)
    }
    destroy() { removeEventListener('mouseup', this.release) }
  },
  {
    decorations: (v) => v.decorations,
    eventHandlers: { mousedown(event) { if (event.button === 0) this.pressed = true } },
  },
)

/** Ctrl+click follows a link in every editing view. */
export const followLinks = EditorView.domEventHandlers({
  mousedown(event, view) {
    if (!(event.ctrlKey || event.metaKey) || event.button !== 0) return false
    const pos = view.posAtCoords({ x: event.clientX, y: event.clientY })
    if (pos === null) return false
    for (let node: ReturnType<typeof syntaxTree>['topNode'] | null = syntaxTree(view.state).resolveInner(pos, 1); node; node = node.parent) {
      const url = node.name === 'URL' ? node : node.name === 'Link' ? node.getChild('URL') : null
      const doc = active.peek()
      if (!url || !doc) continue
      event.preventDefault()
      openLink(view.state.sliceDoc(url.from, url.to), doc)
      return true
    }
    return false
  },
})

export const live = [plugin, EditorView.editorAttributes.of({ class: 'live' })]
