import type { ComponentChildren } from 'preact'
import { useEffect, useRef } from 'preact/hooks'
import { Presence } from './motion'

/** A menu button that behaves: arrows, Escape, click outside, focus returned. */
export function Popover({ open, setOpen, label, button, cls, children }: {
  open: boolean; setOpen: (open: boolean) => void; label: string; button: ComponentChildren; cls: string; children: ComponentChildren
}) {
  const root = useRef<HTMLDivElement>(null)
  useEffect(() => {
    if (!open) return
    const el = root.current!
    const items = () => [...el.querySelectorAll<HTMLElement>('[role^=menuitem]')]
    items()[0]?.focus({ preventScroll: true })
    const outside = (e: Event) => { if (!el.contains(e.target as Node)) setOpen(false) }
    const keys = (e: KeyboardEvent) => {
      const list = items()
      const at = list.indexOf(document.activeElement as HTMLElement)
      if (e.key === 'Escape') { setOpen(false); el.querySelector<HTMLElement>('button')?.focus() }
      else if (e.key === 'ArrowDown') list[(at + 1) % list.length]?.focus()
      else if (e.key === 'ArrowUp') list[(at - 1 + list.length) % list.length]?.focus()
      else if (e.key === 'Tab') return setOpen(false)
      else return
      e.preventDefault()
      e.stopPropagation()
    }
    addEventListener('pointerdown', outside, true)
    el.addEventListener('keydown', keys)
    return () => { removeEventListener('pointerdown', outside, true); el.removeEventListener('keydown', keys) }
  }, [open])
  return (
    <div class="pop" ref={root}>
      <button type="button" class={cls} aria-label={label} title={label} aria-haspopup="menu" aria-expanded={open} onClick={() => setOpen(!open)}>{button}</button>
      <Presence when={open} ms={160}>{(closing) => <div class={closing ? 'menu closing' : 'menu'} role="menu" aria-label={label}>{children}</div>}</Presence>
    </div>
  )
}
