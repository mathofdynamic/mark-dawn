import { useSignalEffect } from '@preact/signals'
import { useEffect, useRef, useState } from 'preact/hooks'
import { active, edit, finding, live, rendered } from '../state'
import { findAll, type Query, type Span } from '../lib/search'
import { num, t } from '../lib/i18n'
import { Icon } from './icons'

const LEAF = 'p,li,td,th,h1,h2,h3,h4,h5,h6,pre,dt,dd,summary'

/** Finds text across bold, links and code without touching the page's markup. */
function pageRanges(query: Query): Range[] {
  const page = document.querySelector('.prose')
  if (!page) return []
  const walker = document.createTreeWalker(page, NodeFilter.SHOW_TEXT)
  const nodes: { node: Text; at: number }[] = []
  let text = ''
  let leaf: Element | null = null
  for (let node = walker.nextNode() as Text | null; node; node = walker.nextNode() as Text | null) {
    if (node.parentElement!.closest('.copy')) continue
    const own = node.parentElement!.closest(LEAF)
    if (own !== leaf) text += '\u0000'
    leaf = own
    nodes.push({ node, at: text.length })
    text += node.data
  }
  let i = 0
  const locate = (pos: number, end: boolean) => {
    while (i + 1 < nodes.length && (end ? nodes[i + 1].at < pos : nodes[i + 1].at <= pos)) i++
    return [nodes[i].node, pos - nodes[i].at] as const
  }
  return findAll(text, query).map(([from, to]) => {
    const range = document.createRange()
    range.setStart(...locate(from, false))
    range.setEnd(...locate(to, true))
    return range
  })
}
const paintPage = (ranges: Range[], current: number) => {
  if (!CSS.highlights) return
  CSS.highlights.set('hit', new Highlight(...ranges))
  CSS.highlights.set('hit-now', new Highlight(...(ranges[current] ? [ranges[current]] : [])))
}

export function FindBar({ closing }: { closing: boolean }) {
  const input = useRef<HTMLInputElement>(null)
  const [query, setQuery] = useState<Query>({ text: getSelection()?.toString().split('\n')[0].slice(0, 100) ?? '', matchCase: false })
  const [insert, setInsert] = useState('')
  const [state, setState] = useState({ total: 0, current: 0 })
  const found = useRef<{ spans: Span[]; ranges: Range[] }>({ spans: [], ranges: [] })
  const doc = active.value
  const reading = doc?.mode.value === 'read'
  const replacing = finding.value === 'replace' && !reading

  const show = (current: number, move = true) => {
    const { spans, ranges } = found.current
    const total = reading ? ranges.length : spans.length
    const at = total ? (current + total) % total : 0
    if (reading) {
      paintPage(ranges, at)
      if (move && ranges[at]) {
        const view = document.querySelector('.reader')!
        const box = ranges[at].getBoundingClientRect()
        const frame = view.getBoundingClientRect()
        if (box.top < frame.top + 90 || box.bottom > frame.bottom - 60) view.scrollTop += box.top - frame.top - frame.height / 3
      }
    } else live.mark?.(spans, move ? at : at)
    setState({ total, current: at })
  }
  const search = (keep: boolean) => {
    found.current = reading ? { spans: [], ranges: pageRanges(query) } : { spans: findAll(active.peek()?.text.peek() ?? '', query), ranges: [] }
    show(keep ? state.current : 0, !keep)
  }
  useEffect(() => { search(false) }, [query, reading, doc])
  // The text changed underneath: refresh matches without moving the page.
  useSignalEffect(() => {
    void rendered.value
    const id = requestAnimationFrame(() => search(true))
    return () => cancelAnimationFrame(id)
  })
  useEffect(() => { input.current?.focus(); input.current?.select() }, [finding.value])
  useEffect(() => () => {
    CSS.highlights?.clear()
    live.mark?.([], -1)
  }, [])

  const close = () => {
    finding.value = null
    document.querySelector<HTMLElement>(reading ? '.reader' : '.cm-content')?.focus()
  }
  const replaceOne = () => {
    const span = found.current.spans[state.current]
    if (doc && span) edit(doc, span[0], span[1], insert)
  }
  const replaceEvery = () => {
    const { spans } = found.current
    if (!spans.length || !live.dispatch) return
    live.dispatch({ changes: spans.map(([from, to]) => ({ from, to, insert })), userEvent: 'input.replace' })
  }
  return (
    <div class={closing ? 'find closing' : 'find'} role="search" onKeyDown={(e) => {
      if (e.key === 'Escape') { e.preventDefault(); close() }
    }}>
      <div class="findrow">
        <input ref={input} type="text" dir="auto" value={query.text} placeholder={t('Find in document')} aria-label={t('Find in document')}
          onInput={(e) => setQuery({ ...query, text: e.currentTarget.value })}
          onKeyDown={(e) => { if (e.key === 'Enter') { e.preventDefault(); show(state.current + (e.shiftKey ? -1 : 1)) } }} />
        <button type="button" class="tool case" aria-pressed={query.matchCase} title={t('Match case')} aria-label={t('Match case')} onClick={() => setQuery({ ...query, matchCase: !query.matchCase })}>Aa</button>
        <output aria-live="polite">{!query.text ? '' : state.total ? `${num(state.current + 1)} / ${num(state.total)}` : t('No results')}</output>
        <button type="button" class="tool" disabled={!state.total} title={`${t('Previous match')}  Shift+Enter`} aria-label={t('Previous match')} onClick={() => show(state.current - 1)}><Icon name="up" /></button>
        <button type="button" class="tool" disabled={!state.total} title={`${t('Next match')}  Enter`} aria-label={t('Next match')} onClick={() => show(state.current + 1)}><Icon name="down" /></button>
        <button type="button" class="tool" title={`${t('Close')}  Esc`} aria-label={t('Close')} onClick={close}><Icon name="close" size={16} /></button>
      </div>
      {replacing && (
        <div class="findrow">
          <input type="text" dir="auto" value={insert} placeholder={t('Replace with')} aria-label={t('Replace with')} onInput={(e) => setInsert(e.currentTarget.value)}
            onKeyDown={(e) => { if (e.key === 'Enter') { e.preventDefault(); replaceOne() } }} />
          <button type="button" class="btn small" disabled={!state.total} onClick={replaceOne}>{t('Replace')}</button>
          <button type="button" class="btn small" disabled={!state.total} onClick={replaceEvery}>{t('Replace all')}</button>
        </div>
      )}
    </div>
  )
}
