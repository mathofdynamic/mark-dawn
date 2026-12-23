import { render } from 'preact'
import { StateField, type EditorState } from '@codemirror/state'
import { EditorView, showTooltip, type Tooltip } from '@codemirror/view'
import * as run from '../commands'
import { t } from '../lib/i18n'
import { Icon, type IconName } from './icons'

const tools: [IconName, string, () => void][] = [
  ['bold', 'Bold', () => run.wrap('**')], ['italic', 'Italic', () => run.wrap('*')], ['strike', 'Strikethrough', () => run.wrap('~~')],
  ['code', 'Inline code', () => run.wrap('`')], ['link', 'Link', run.link], ['heading', 'Heading', () => run.lines('h2')],
  ['bullet', 'Bulleted list', () => run.lines('bullet')], ['quote', 'Quote', () => run.lines('quote')],
]
let pressed = false
const settle = (view: EditorView) => { if (pressed) { pressed = false; view.dispatch({}) } }

function bar(state: EditorState): Tooltip | null {
  const { main } = state.selection
  if (pressed || main.empty || !state.sliceDoc(main.from, main.to).trim()) return null
  return {
    pos: main.from, end: main.to, above: true, strictSide: false,
    create() {
      const dom = document.createElement('div')
      dom.className = 'selbar'
      dom.setAttribute('role', 'toolbar')
      dom.setAttribute('aria-label', t('Formatting'))
      render(<>{tools.map(([icon, label, act]) => (
        <button key={icon} type="button" class="tool" aria-label={t(label)} title={t(label)} onMouseDown={(e) => e.preventDefault()} onClick={act}><Icon name={icon} /></button>
      ))}</>, dom)
      return { dom, destroy: () => render(null, dom) }
    },
  }
}
const field = StateField.define<Tooltip | null>({
  create: bar,
  update(value, tr) {
    const next = bar(tr.state)
    return next && value && next.pos === value.pos && next.end === value.end ? value : next
  },
  provide: (f) => showTooltip.from(f),
})
/** Appears once the selection is finished, never while it is being dragged. */
export const selectionBar = [
  field,
  EditorView.domEventHandlers({
    mousedown(event, view) {
      if (event.button !== 0) return
      pressed = true
      addEventListener('mouseup', () => setTimeout(() => settle(view)), { once: true })
    },
  }),
]
