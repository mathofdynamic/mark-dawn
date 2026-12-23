import { effect } from '@preact/signals'
import { useEffect, useRef } from 'preact/hooks'
import { active, edit, finding, jump, openPath, rendered, setMode, topLine, type Doc } from '../state'
import { platform, resolvePath } from '../platform'
import { clean, taskEdit, type Block } from '../lib/markdown'
import { t } from '../lib/i18n'
import { drives, follow, isDriver, report } from './sync'
import { settings } from '../settings'

let highlighter: Promise<typeof import('../lib/highlight')> | null = null
/** Code is coloured as it comes into view, so a long file opens as fast as a short one. */
const nearby = new IntersectionObserver((entries) => {
  for (const { isIntersecting, target } of entries) {
    if (!isIntersecting) continue
    nearby.unobserve(target)
    const pre = target as HTMLElement
    ;(highlighter ??= import('../lib/highlight')).then((h) => h.paint(pre.querySelector('code')!, pre.dataset.lang!)).catch(() => {})
  }
}, { rootMargin: '400px' })

function enhance(block: HTMLElement, doc: Doc) {
  for (const img of block.querySelectorAll('img')) {
    img.loading = 'lazy'
    img.src = platform.imageUrl(img.getAttribute('src') ?? '', doc.path.peek())
    img.addEventListener('error', () => {
      const missing = document.createElement('span')
      missing.className = 'missing'
      missing.textContent = `${t('Image')}: ${img.alt || img.getAttribute('src')}`
      img.replaceWith(missing)
    }, { once: true })
  }
  for (const pre of block.querySelectorAll<HTMLElement>('pre.code')) {
    const copy = document.createElement('button')
    copy.className = 'copy'
    copy.type = 'button'
    copy.textContent = t('Copy')
    const box = document.createElement('div')
    box.className = 'codebox'
    pre.replaceWith(box)
    box.append(pre, copy)
    pre.tabIndex = 0
    if (pre.dataset.lang) nearby.observe(pre)
  }
  for (const box of block.querySelectorAll<HTMLInputElement>('input[data-task]')) {
    box.setAttribute('aria-label', box.parentElement?.textContent?.trim().slice(0, 80) ?? '')
  }
}

export function Reader({ hidden }: { hidden?: boolean }) {
  const scroller = useRef<HTMLDivElement>(null)
  const article = useRef<HTMLElement>(null)

  useEffect(() => {
    const view = scroller.current!
    const page = article.current!
    let blocks: Block[] = []
    let owner: Doc | null = null
    let marks: { line: number; top: number }[] | null = null
    drives('reader', view)

    const positions = () => {
      if (marks) return marks
      const origin = view.getBoundingClientRect().top - view.scrollTop
      const raw: { line: number; top: number }[] = []
      ;[...page.children].forEach((el, i) => {
        raw.push({ line: blocks[i].line, top: el.getBoundingClientRect().top - origin })
        for (const inner of el.querySelectorAll<HTMLElement>('li[data-l], tr[data-l], p[data-l]'))
          raw.push({ line: blocks[i].line + Number(inner.dataset.l), top: inner.getBoundingClientRect().top - origin })
      })
      let line = -1
      let top = -1
      marks = raw.filter((m) => m.line > line && m.top >= top && ((line = m.line), (top = m.top), true))
      return marks
    }
    const between = (value: number, from: 'line' | 'top', to: 'line' | 'top') => {
      const list = positions()
      if (!list.length) return 0
      let i = list.findIndex((m) => m[from] > value) - 1
      if (i === -2) i = list.length - 1
      if (i < 0) return to === 'top' ? 0 : list[0].line
      const a = list[i]
      const b = list[i + 1]
      if (!b) return a[to]
      return a[to] + ((value - a[from]) / (b[from] - a[from])) * (b[to] - a[to])
    }
    const pad = 28
    const long = () => page.classList.contains('long')
    const scrollTo = (line: number, smooth = false) => {
      const go = (behavior: ScrollBehavior) => view.scrollTo({ top: line <= 0 ? 0 : between(line, 'line', 'top') - pad, behavior })
      go(smooth && !long() && !matchMedia('(prefers-reduced-motion: reduce)').matches ? 'smooth' : 'instant')
      // In long files unseen blocks have estimated heights; settle once the target has been laid out.
      if (long()) for (const wait of [1, 2, 3]) later(wait, () => { marks = null; go('instant') })
    }
    let landing = 0
    const later = (frames: number, act: () => void, turn = frames === 1 ? ++landing : landing) =>
      requestAnimationFrame(() => (turn !== landing ? undefined : frames > 1 ? later(frames - 1, act, turn) : act()))

    let shown = false
    const stopRender = effect(() => {
      const doc = active.value
      if (!doc) return
      // Nothing to draw while only the editor is visible.
      if (doc.mode.value === 'edit') return void (shown = false)
      const next = rendered.value.blocks
      const place = !shown || doc !== owner
      shown = true
      const fresh = doc !== owner
      if (fresh) page.replaceChildren(), (blocks = [])
      // Replace only blocks that changed: images, selection and scroll stay put while typing.
      let head = 0
      while (head < blocks.length && head < next.length && blocks[head].html === next[head].html) head++
      let tail = 0
      while (tail < blocks.length - head && tail < next.length - head && blocks[blocks.length - 1 - tail].html === next[next.length - 1 - tail].html) tail++
      for (let n = blocks.length - tail - head; n > 0; n--) page.children[head].remove()
      const before = page.children[head] ?? null
      const added = document.createDocumentFragment()
      for (const block of next.slice(head, next.length - tail)) {
        const el = document.createElement('div')
        el.className = 'block'
        el.innerHTML = clean(block.html)
        enhance(el, doc)
        added.append(el)
      }
      page.insertBefore(added, before)
      page.classList.toggle('long', next.length > 400)
      blocks = next
      marks = null
      owner = doc
      if (place) requestAnimationFrame(() => { marks = null; if (owner === doc) scrollTo(doc.line) })
    })
    const stopFollow = follow('reader', (line) => scrollTo(line))
    const stopJump = effect(() => {
      const to = jump.value
      if (!to || view.offsetParent === null) return
      topLine.value = to.line
      scrollTo(to.line, true)
      const at = blocks.findLastIndex((b) => b.line <= to.line)
      const el = page.children[at] as HTMLElement | undefined
      el?.classList.remove('flash')
      void el?.offsetWidth
      el?.classList.add('flash')
    })
    const resize = new ResizeObserver(() => (marks = null))
    resize.observe(page)

    let frame = 0
    const onScroll = () => {
      if (frame || !owner || !isDriver('reader')) return
      frame = requestAnimationFrame(() => {
        frame = 0
        if (!owner || view.offsetParent === null) return
        owner.line = view.scrollTop < 4 ? 0 : between(view.scrollTop + pad, 'top', 'line')
        topLine.value = owner.line
        report('reader', owner.line)
      })
    }
    view.addEventListener('scroll', onScroll, { passive: true })

    const onClick = async (event: MouseEvent) => {
      const target = event.target as HTMLElement
      const doc = owner
      if (!doc) return
      if (target instanceof HTMLInputElement && target.dataset.task !== undefined) {
        event.preventDefault()
        const at = [...page.children].findIndex((c) => c.contains(target))
        const change = taskEdit(doc.text.peek(), blocks[at].line + Number(target.dataset.task))
        if (change) edit(doc, change.at, change.at + 1, change.insert)
        return
      }
      if (target.matches('.copy')) {
        const code = target.parentElement!.querySelector('code')!.textContent ?? ''
        await copyText(code)
        target.textContent = t('Copied')
        setTimeout(() => (target.textContent = t('Copy')), 1400)
        return
      }
      const link = target.closest('a')
      const href = link?.getAttribute('href')
      if (!link || !href) return
      event.preventDefault()
      if (href.startsWith('#')) {
        let id = href.slice(1)
        try { id = decodeURIComponent(id) } catch { /* already plain */ }
        const heading = rendered.peek().headings.find((h) => h.id === id.toLowerCase())
        if (heading) jump.value = { line: heading.line }
        else page.querySelector(`[id="${CSS.escape(id)}"]`)?.scrollIntoView({ block: 'center' })
      } else if (/^[a-z][a-z+.-]+:/i.test(href) && !/^file:/i.test(href)) platform.openExternal(href)
      else {
        const path = resolvePath(href.replace(/[#?].*$/, ''), doc.path.peek())
        if (/\.(md|markdown|mdown|mkd|txt)$/i.test(path)) openPath(path)
        else platform.openExternal(path)
      }
    }
    page.addEventListener('click', onClick)
    return () => {
      stopRender(); stopFollow(); stopJump(); resize.disconnect()
      cancelAnimationFrame(frame)
    }
  }, [])

  // Coming back from another view: continue at the same place in the text.
  useEffect(() => {
    if (hidden || !active.value) return
    if (!finding.value) scroller.current?.focus({ preventScroll: true })
  }, [hidden])

  const empty = !active.value?.text.value.trim()
  return (
    <div class="reader" ref={scroller} tabIndex={-1} data-size={settings.value.size}>
      <article ref={article} class="prose" />
      {empty && (
        <div class="blank">
          <p>{t('This document is empty.')}</p>
          {active.value?.mode.value === 'read' && <button class="btn primary" onClick={() => setMode('edit')}>{t('Start writing')}</button>}
        </div>
      )}
    </div>
  )
}

export async function copyText(text: string) {
  try {
    await navigator.clipboard.writeText(text)
  } catch {
    // navigator.clipboard needs a secure context; the review link is plain http.
    const area = Object.assign(document.createElement('textarea'), { value: text })
    document.body.append(area)
    area.select()
    document.execCommand('copy')
    area.remove()
  }
}
