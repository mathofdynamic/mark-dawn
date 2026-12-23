import { useEffect, useRef, useState } from 'preact/hooks'
import { actions, toggleSidebar, type Action } from '../actions'
import { active, closeDoc, docs, moveTab, newDoc, overlay, setMode, type Doc } from '../state'
import { platform } from '../platform'
import { set, settings, type Mode } from '../settings'
import { t } from '../lib/i18n'
import { FileName } from './FileName'
import { Icon } from './icons'
import { Segmented, swap, useGlide } from './motion'
import { Popover } from './Popover'
import { small } from './screen'

function Tab({ doc }: { doc: Doc }) {
  const on = active.value === doc
  const el = useRef<HTMLDivElement>(null)
  useEffect(() => { if (on) el.current?.scrollIntoView({ block: 'nearest', inline: 'nearest', behavior: 'smooth' }) }, [on])
  // Pointer events, because the desktop window reserves native drag and drop for files.
  const drag = (down: PointerEvent) => {
    if (down.button !== 0 || down.pointerType === 'touch') return
    const tab = el.current!
    let dragging = false
    const move = (e: PointerEvent) => {
      if (!dragging && Math.abs(e.clientX - down.clientX) < 7) return
      if (!dragging) {
        dragging = true
        active.value = doc
        tab.setPointerCapture(e.pointerId)
      }
      const at = [...tab.parentElement!.children].findIndex((other) => {
        // Where the tab belongs, not where it is while still gliding there
        const { offsetLeft, offsetWidth, offsetParent, parentElement } = other as HTMLElement
        const left = offsetParent!.getBoundingClientRect().left + offsetLeft - parentElement!.scrollLeft
        return other !== tab && e.clientX > left + offsetWidth * 0.25 && e.clientX < left + offsetWidth * 0.75
      })
      if (at >= 0) moveTab(doc, at)
    }
    const up = () => {
      removeEventListener('pointermove', move)
      removeEventListener('pointerup', up)
      removeEventListener('pointercancel', up)
    }
    addEventListener('pointermove', move)
    addEventListener('pointerup', up)
    addEventListener('pointercancel', up)
  }
  const pick = () => {
    if (on) return
    const forward = docs.value.indexOf(doc) > docs.value.indexOf(active.value!)
    swap(() => (active.value = doc), forward ? 'next' : 'back')
  }
  return (
    <div class={`tab${on ? ' on' : ''}`} ref={el} onPointerDown={drag} onAuxClick={(e) => { if (e.button === 1) closeDoc(doc) }}>
      <button type="button" role="tab" aria-selected={on} class="tabname" dir="ltr" title={doc.path.value ?? doc.title} onClick={pick}><FileName name={doc.title} /></button>
      <button type="button" class={`tabclose${doc.dirty.value ? ' dirty' : ''}`} aria-label={`${t('Close tab')}: ${doc.title}`} onClick={() => closeDoc(doc)}>
        <i /><Icon name="close" size={13} />
      </button>
    </div>
  )
}

export const LABELS = { read: 'Read', edit: 'Edit', split: 'Split' } as const
function Modes() {
  const mode = active.value!.mode.value
  const shown: Mode[] = small.value ? ['read', 'edit'] : ['read', 'edit', 'split']
  return (
    <Segmented cls="modes" label={t('Views')} value={small.value && mode === 'split' ? 'edit' : mode} onPick={(m) => swap(() => setMode(m))}
      options={shown.map((m) => ({ value: m, label: t(LABELS[m]), icon: <Icon name={m} size={16} />, title: `${t(LABELS[m])}  ${m === 'split' ? 'Ctrl+\\' : 'Ctrl+E'}` }))} />
  )
}

const Item = ({ action, on }: { action: Action; on?: boolean }) => (
  <button type="button" role="menuitem" class="item" disabled={action.needsDoc && !active.value} onClick={() => { overlay.value = null; action.run() }}>
    <Icon name={on ? 'check' : (action.icon ?? 'blank')} size={16} /><span>{t(action.label)}</span>{action.keys && <kbd dir="ltr">{action.keys}</kbd>}
  </button>
)

/** Minimise, maximise and close, drawn and placed the way Windows 11 does it. */
function WindowButtons() {
  const [big, setBig] = useState(false)
  useEffect(() => platform.window!.watch(setBig), [])
  const hover = useRef(0)
  const leave = () => clearTimeout(hover.current)
  return (
    <div class="winbuttons" dir="ltr">
      <button type="button" aria-label={t('Minimize')} tabIndex={-1} onClick={() => platform.window!.minimize()}><svg viewBox="0 0 10 10"><path d="M0 5h10" /></svg></button>
      <button type="button" aria-label={t(big ? 'Restore' : 'Maximize')} tabIndex={-1} onClick={() => { leave(); platform.window!.maximize() }}
        onPointerEnter={() => (hover.current = window.setTimeout(() => platform.window!.snap(), 650))} onPointerLeave={leave}>
        <svg viewBox="0 0 10 10">{big ? <path d="M.5 2.500h7v7h-7zM2.500 2.500v-2h7v7h-2" /> : <rect x=".5" y=".5" width="9" height="9" rx="1" />}</svg>
      </button>
      <button type="button" class="shut" aria-label={t('Close window')} tabIndex={-1} onClick={() => platform.window!.close()}><svg viewBox="0 0 10 10"><path d="M0 0l10 10M10 0L0 10" /></svg></button>
    </div>
  )
}

export function TopBar() {
  const list = useGlide(docs.value.map((d) => d.id).join())
  const fit = settings.value.width === 'fit'
  return (
    <header class="top" data-tauri-drag-region>
      <div class="bar" data-tauri-drag-region>
        <button type="button" class="tool" aria-label={t('Show or hide sidebar')} title={`${t('Show or hide sidebar')}  Ctrl+Shift+E`} aria-pressed={settings.value.sidebar} onClick={() => toggleSidebar()}><Icon name="sidebar" /></button>
        <div class="tabs" role="tablist" aria-label={t('Open documents')} ref={list} data-tauri-drag-region>{docs.value.map((d) => <Tab key={d.id} doc={d} />)}</div>
        <button type="button" class="tool" aria-label={t('New document')} title={`${t('New document')}  Ctrl+N`} onClick={newDoc}><Icon name="plus" /></button>
        <span class="gap" data-tauri-drag-region />
        {active.value && <Modes />}
        {active.value && !small.value && (
          <button type="button" class="tool fit" aria-pressed={fit} aria-label={t('Fit to window')} title={`${t('Fit to window')}  Ctrl+.`} onClick={actions.fit.run}><Icon name={fit ? 'unfit' : 'fit'} /></button>
        )}
        <button type="button" class="tool" aria-label={t('Commands and files')} title={`${t('Commands and files')}  Ctrl+P`} onClick={() => (overlay.value = 'palette')}><Icon name="search" /></button>
        <Popover open={overlay.value === 'menu'} setOpen={(o) => (overlay.value = o ? 'menu' : null)} label={t('More')} button={<Icon name="more" />} cls="tool">
          <Item action={actions.open} /><Item action={actions.folder} /><hr />
          <Item action={actions.save} /><Item action={actions.saveAs} /><hr />
          <Item action={actions.find} /><Item action={actions.fit} on={fit} /><Item action={actions.focus} /><Item action={actions.direction} /><Item action={actions.persian} /><hr />
          <Item action={actions.html} /><Item action={actions.print} /><hr />
          <Item action={actions.settings} />
        </Popover>
      </div>
      {platform.window && <WindowButtons />}
    </header>
  )
}
export const closeSidebarOnPhone = () => { if (small.value) set({ sidebar: false }) }
