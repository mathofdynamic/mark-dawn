import type { ComponentChildren, VNode } from 'preact'
import { useEffect, useLayoutEffect, useRef, useState } from 'preact/hooks'
import { motion } from '../settings'

/** Keeps something on screen while it leaves. The child is told when it is closing. */
export function Presence({ when, ms = 220, children }: { when: unknown; ms?: number; children: (closing: boolean) => VNode | null }) {
  const [alive, setAlive] = useState(!!when)
  // While leaving, draw what was there last: its data may already be gone.
  const last = useRef(children)
  if (when) last.current = children
  useEffect(() => {
    if (when) return setAlive(true)
    const id = setTimeout(() => setAlive(false), motion.value === 'off' ? 0 : ms)
    return () => clearTimeout(id)
  }, [!!when])
  return when || alive ? last.current(!when) : null
}

/**
 * Cross-fades the page between two states (another view, tab or theme) while the change
 * itself happens at once. `kind` picks the movement in motion.css.
 */
export function swap(change: () => void, kind: 'mode' | 'next' | 'back' | 'theme' = 'mode') {
  const page = document as Document & { startViewTransition?: (update: () => Promise<void>) => { finished: Promise<void>; ready: Promise<void> } }
  if (motion.value === 'off' || !page.startViewTransition || page.visibilityState !== 'visible') return change()
  const root = document.documentElement
  root.dataset.swap = kind
  const run = page.startViewTransition(async () => {
    change()
    await new Promise((done) => setTimeout(done))
  })
  // A newer change cancels this one; that is expected and not an error.
  run.ready.catch(() => {})
  run.finished.catch(() => {}).then(() => { if (root.dataset.swap === kind) delete root.dataset.swap })
}

export interface Option<T> { value: T; label: string; icon?: ComponentChildren; title?: string }
/** One choice out of a few, with a thumb that glides to the chosen one. */
export function Segmented<T extends string | number>({ value, options, onPick, label, cls = '' }: {
  value: T; options: Option<T>[]; onPick: (value: T) => void; label: string; cls?: string
}) {
  const box = useRef<HTMLDivElement>(null)
  useLayoutEffect(() => {
    const el = box.current!
    const place = () => {
      const on = el.querySelector<HTMLElement>('[aria-checked=true]')
      if (!on) return
      el.style.setProperty('--x', `${on.offsetLeft}px`)
      el.style.setProperty('--w', `${on.offsetWidth}px`)
    }
    place()
    const id = requestAnimationFrame(() => el.classList.add('live'))
    const watch = new ResizeObserver(place)
    watch.observe(el)
    return () => { cancelAnimationFrame(id); watch.disconnect() }
  }, [value, options.map((o) => o.label).join()])
  const step = (by: number) => {
    const at = options.findIndex((o) => o.value === value)
    onPick(options[(at + by + options.length) % options.length].value)
    requestAnimationFrame(() => box.current?.querySelector<HTMLElement>('[aria-checked=true]')?.focus())
  }
  return (
    <div class={`seg ${cls}`} role="radiogroup" aria-label={label} ref={box}
      onKeyDown={(e) => {
        const by = { ArrowLeft: -1, ArrowRight: 1, ArrowUp: -1, ArrowDown: 1 }[e.key]
        if (!by) return
        e.preventDefault()
        step(document.dir === 'rtl' && e.key.match(/Left|Right/) ? -by : by)
      }}>
      <i class="thumb" aria-hidden="true" />
      {options.map((o) => (
        <button key={String(o.value)} type="button" role="radio" aria-checked={o.value === value} tabIndex={o.value === value ? 0 : -1}
          aria-label={o.icon ? o.label : undefined} title={o.title} onClick={() => o.value !== value && onPick(o.value)}>
          {o.icon}<span>{o.label}</span>
        </button>
      ))}
    </div>
  )
}

/** Moves children smoothly to their new places when the list changes order or length. */
export function useGlide(key: string) {
  const list = useRef<HTMLDivElement>(null)
  const before = useRef(new Map<Element, number>())
  useLayoutEffect(() => {
    const now = new Map<Element, number>()
    for (const el of list.current!.children) {
      const left = (el as HTMLElement).offsetLeft
      const old = before.current.get(el)
      now.set(el, left)
      if (old !== undefined && old !== left && motion.value === 'full')
        el.animate([{ transform: `translateX(${old - left}px)` }, { transform: 'none' }], { duration: 260, easing: 'cubic-bezier(.2,.9,.25,1)' })
    }
    before.current = now
  }, [key])
  return list
}
