import { effect, signal } from '@preact/signals'
import type { ComponentType } from 'preact'
import { useEffect, useErrorBoundary, useMemo, useRef, useState } from 'preact/hooks'
import { actions, DIRECTION, keyboard, size, turnDirection, type Action } from '../actions'
import {
  active, addImage, asking, cursor, docs, dropping, finding, focusMode, jump, newDoc, openData, openDialog, openPath, openTour,
  overlay, recent, reload, rendered, restore, say, setFocusMode, toast, type Ask,
} from '../state'
import { baseName, dirName, platform } from '../platform'
import { set, settings } from '../settings'
import { countWords } from '../lib/markdown'
import type { Dir } from '../lib/direction'
import { num, t } from '../lib/i18n'
import { FileName } from './FileName'
import { FindBar } from './FindBar'
import { Icon, type IconName } from './icons'
import { Modal } from './Modal'
import { Presence, swap } from './motion'
import { Reader } from './Reader'
import { small } from './screen'
import { Sidebar } from './Sidebar'
import { TopBar } from './TopBar'

// ---------- Work area
type Sheet = ComponentType<{ closing: boolean }>
const PersianSheet = signal<Sheet | null>(null)
const SettingsSheet = signal<Sheet | null>(null)
const loadSettings = () => import('./Settings').then((m) => void (SettingsSheet.value = m.SettingsSheet))
effect(() => {
  if (overlay.value === 'persian' && !PersianSheet.peek()) void import('./Persian').then((m) => (PersianSheet.value = m.PersianSheet))
  if (overlay.value === 'settings' && !SettingsSheet.peek()) void loadSettings()
})
const Writing = signal<ComponentType<{ hidden?: boolean }> | null>(null)
let loadingEditor: Promise<void> | null = null
const loadEditor = () => (loadingEditor ??= import('./Writing').then((m) => void (Writing.value = m.default)))

function Work() {
  const doc = active.value!
  const mode = small.value && doc.mode.value === 'split' ? 'edit' : doc.mode.value
  useEffect(() => { if (mode !== 'read') loadEditor() }, [mode])
  const box = useRef<HTMLDivElement>(null)
  const Pane = Writing.value
  const drag = (e: PointerEvent) => {
    const area = box.current!.getBoundingClientRect()
    const handle = e.currentTarget as HTMLElement
    handle.setPointerCapture(e.pointerId)
    const move = (m: PointerEvent) => {
      const share = (m.clientX - area.left) / area.width
      set({ split: Math.min(0.75, Math.max(0.25, document.dir === 'rtl' ? 1 - share : share)) })
    }
    handle.addEventListener('pointermove', move)
    handle.addEventListener('lostpointercapture', () => handle.removeEventListener('pointermove', move), { once: true })
  }
  return (
    <main class="work" data-mode={mode} ref={box} style={{ '--split': settings.value.split }}>
      <Presence when={finding.value}>{(closing) => <FindBar closing={closing} />}</Presence>
      <Presence when={doc.conflict.value}>{(closing) => (
        <div class={closing ? 'notice closing' : 'notice'} role="alert">
          <span>{t('This file changed on disk.')}</span>
          <button type="button" class="btn small" onClick={() => void reload(doc).catch((e) => say(String(e), true))}>{t('Load that version')}</button>
          <button type="button" class="btn small" onClick={() => (doc.conflict.value = false)}>{t('Keep mine')}</button>
        </div>
      )}</Presence>
      {mode !== 'read' && (Pane ? <Pane /> : <section class="writing" />)}
      {mode === 'split' && (
        <div class="handle" role="separator" aria-orientation="vertical" aria-label={t('Split')} tabIndex={0} aria-valuenow={Math.round(settings.value.split * 100)} onPointerDown={drag}
          onDblClick={() => set({ split: 0.5 })}
          onKeyDown={(e) => {
            const by = { ArrowLeft: -0.03, ArrowRight: 0.03 }[e.key]
            if (by) set({ split: Math.min(0.75, Math.max(0.25, settings.value.split + (document.dir === 'rtl' ? -by : by))) })
          }} />
      )}
      <div class={mode === 'edit' ? 'pane away' : 'pane'}><Reader hidden={mode === 'edit'} />{settings.value.progress && <div class="progress" aria-hidden="true" />}</div>
    </main>
  )
}

function StatusBar() {
  const doc = active.value!
  const [words, setWords] = useState(0)
  const text = doc.text.value
  useEffect(() => {
    const id = setTimeout(() => setWords(countWords(text)), text.length > 20000 ? 250 : 0)
    return () => clearTimeout(id)
  }, [text])
  const dir = doc.dir.value
  return (
    <footer class="status">
      <span class={doc.dirty.value ? 'state dirty' : 'state'}>{doc.dirty.value ? t(doc.path.value ? 'Not saved yet' : 'Draft kept safe') : doc.path.value ? t('Saved') : ''}</span>
      <span class="gap" />
      {doc.mode.value !== 'read' && <span class="wide">{t('Line')} {num(cursor.value.line)}{settings.value.language === 'fa' ? '،' : ','} {t('Column')} {num(cursor.value.column)}</span>}
      <span title={`${num(Math.max(1, Math.round(words / 220)))} ${t('min read')}`}>{num(words)} {t('words')}</span>
      {doc.encoding !== 'UTF-8' && <span class="wide">{doc.encoding}</span>}
      {dir !== 'auto' && <button type="button" title={t('Change text direction')} onClick={turnDirection}>{t(DIRECTION[dir])}</button>}
    </footer>
  )
}

function Welcome() {
  return (
    <main class="welcome">
      <div class="dawn" aria-hidden="true" />
      <div class="hello">
        <h1>mark-dawn</h1>
        <p>{t('Read and write Markdown, in Persian and English.')}</p>
        <div class="start">
          <button type="button" class="btn primary" onClick={openDialog}>{t('Open file…')}</button>
          <button type="button" class="btn" onClick={newDoc}>{t('New document')}</button>
        </div>
        <p class="drop">{t('or drop a file anywhere')}</p>
        <button type="button" class="tourlink" onClick={openTour}>{t('Quick tour')}</button>
        {recent.value.length > 0 && (
          <section>
            <h2>{t('Recent')}</h2>
            <ul>{recent.value.slice(0, 6).map((p) => (
              <li key={p}><button type="button" class="row" title={p} onClick={() => openPath(p)}><Icon name="file" size={16} /><FileName name={baseName(p)} /><small dir="ltr">{dirName(p)}</small></button></li>
            ))}</ul>
          </section>
        )}
      </div>
    </main>
  )
}

// ---------- Overlays
interface Choice { group: string; label: string; detail?: string; icon: IconName; dir?: Dir; run: () => void }
function Palette({ closing }: { closing: boolean }) {
  const [query, setQuery] = useState('')
  const [at, setAt] = useState(0)
  const list = useRef<HTMLDivElement>(null)
  const close = () => (overlay.value = null)
  const all = useMemo<Choice[]>(() => [
    ...docs.value.filter((d) => d !== active.value).map((d) => ({ group: 'Open tabs', label: d.title, detail: d.path.value ?? '', icon: 'file' as const, run: () => swap(() => (active.value = d), 'next') })),
    ...recent.value.filter((p) => !docs.value.some((d) => d.path.value === p)).map((p) => ({ group: 'Recent', label: baseName(p), detail: dirName(p), icon: 'file' as const, run: () => void openPath(p) })),
    ...Object.values(actions as Record<string, Action>).filter((a) => active.value || !a.needsDoc).map((a) => ({ group: 'Commands', label: t(a.label), detail: a.keys, icon: 'chevron' as const, run: a.run })),
    ...rendered.value.headings.map((h) => ({ group: 'Headings', label: h.text, icon: 'heading' as const, dir: h.dir, run: () => (jump.value = { line: h.line }) })),
  ], [])
  const want = query.trim().toLowerCase().replace(/ي/g, 'ی').replace(/ك/g, 'ک').split(/\s+/)
  const hits = all.filter((c) => { const hay = `${c.label} ${c.group === 'Commands' ? '' : c.detail ?? ''}`.toLowerCase(); return want.every((w) => hay.includes(w)) }).slice(0, 60)
  useEffect(() => { list.current?.querySelector('[aria-selected=true]')?.scrollIntoView({ block: 'nearest' }) }, [at, query])
  const pick = (c?: Choice) => { if (c) { close(); requestAnimationFrame(c.run) } }
  return (
    <Modal label={t('Commands and files')} cls="palette" close={close} closing={closing}>
      <input type="text" dir="auto" autofocus role="combobox" aria-expanded="true" aria-controls="choices" aria-activedescendant={hits[at] ? `c${at}` : undefined}
        placeholder={t('Find a command, file or heading')} aria-label={t('Find a command, file or heading')} value={query}
        onInput={(e) => { setQuery(e.currentTarget.value); setAt(0) }}
        onKeyDown={(e) => {
          if (e.key === 'ArrowDown') setAt((at + 1) % Math.max(1, hits.length))
          else if (e.key === 'ArrowUp') setAt((at - 1 + hits.length) % Math.max(1, hits.length))
          else if (e.key === 'Enter') pick(hits[at])
          else return
          e.preventDefault()
        }} />
      <div class="choices" id="choices" role="listbox" ref={list}>
        {!hits.length && <p class="hint">{t('Nothing matches')}</p>}
        {hits.map((c, i) => (
          <>
            {c.group !== hits[i - 1]?.group && <h3 role="presentation">{t(c.group)}</h3>}
            <button type="button" tabIndex={-1} id={`c${i}`} role="option" aria-selected={i === at} class="choice" onPointerMove={() => i !== at && setAt(i)} onClick={() => pick(c)}>
              {c.group !== 'Commands' && <Icon name={c.icon} size={16} />}{c.icon === 'file' ? <FileName name={c.label} /> : <span dir={c.dir ?? 'auto'}>{c.label}</span>}
              {c.detail && (c.group === 'Commands' ? <kbd dir="ltr">{c.detail}</kbd> : <small dir="ltr">{c.detail}</small>)}
            </button>
          </>
        ))}
      </div>
    </Modal>
  )
}

function Question({ q, closing }: { q: Ask; closing: boolean }) {
  return (
    <Modal label={q.title} cls="question" close={() => q.done('')} closing={closing}>
      <h2 dir="auto">{q.title}</h2><p dir="auto">{q.body}</p>
      <div class="answers">{q.actions.map((a) => <button key={a.value} type="button" autofocus={a.kind === 'primary'} class={`btn ${a.kind ?? ''}`} onClick={() => q.done(a.value)}>{a.label}</button>)}</div>
    </Modal>
  )
}

export function Shell() {
  const [error, reset] = useErrorBoundary((e) => console.error(e))
  useEffect(() => {
    addEventListener('keydown', keyboard, true)
    platform.onOpen((file) => openData(file), (over) => (dropping.value = over), (image) => {
      if (active.value && active.value.mode.value !== 'read') void addImage(image)
      else say(t('Switch to editing to add a picture.'))
    })
    // Warm the editor once the first document is on screen, so switching is instant.
    const id = setTimeout(() => void loadEditor().then(loadSettings), 400)
    const left = () => { if (!document.fullscreenElement && !platform.desktop) setFocusMode(false) }
    addEventListener('fullscreenchange', left)
    return () => { removeEventListener('keydown', keyboard, true); removeEventListener('fullscreenchange', left); clearTimeout(id) }
  }, [])
  if (error) return <main class="blank"><p>{t('Something went wrong while showing this document.')}</p><button class="btn" onClick={() => { active.value = null; reset() }}>{t('Close')}</button></main>
  const note = toast.value
  const question = asking.value
  return (
    <div class={focusMode.value ? 'app focused' : 'app'}>
      {/* Lays the blurred picture on a solid sheet, so nothing sharp can shine through glass */}
      <svg id="glass" aria-hidden="true"><filter id="sheet" x="0" y="0" width="100%" height="100%" color-interpolation-filters="sRGB"><feFlood result="solid" /><feMerge><feMergeNode in="solid" /><feMergeNode in="SourceGraphic" /></feMerge></filter></svg>
      <Presence when={!focusMode.value}>{(closing) => <div class={closing ? 'topwrap closing' : 'topwrap'}><TopBar /></div>}</Presence>
      {focusMode.value && <button type="button" class="leave" onClick={() => setFocusMode(false)}>{t('Leave focus mode')}</button>}
      <div class="body">
        <Presence when={settings.value.sidebar && !focusMode.value} ms={280}>{(closing) => <Sidebar closing={closing} />}</Presence>
        <div class="stage">{active.value ? <Work /> : <Welcome />}</div>
      </div>
      <Presence when={active.value && !focusMode.value && settings.value.statusBar}>{(closing) => (active.value ? <div class={closing ? 'statuswrap closing' : 'statuswrap'}><StatusBar /></div> : null)}</Presence>
      <Presence when={overlay.value === 'palette'}>{(closing) => <Palette closing={closing} />}</Presence>
      <Presence when={overlay.value === 'settings' && SettingsSheet.value}>{(closing) => SettingsSheet.value && <SettingsSheet.value closing={closing} />}</Presence>
      <Presence when={overlay.value === 'persian' && active.value && PersianSheet.value}>{(closing) => (PersianSheet.value && active.value ? <PersianSheet.value closing={closing} /> : null)}</Presence>
      <Presence when={question}>{(closing) => question && <Question q={question} closing={closing} />}</Presence>
      <Presence when={note}>{(closing) => note && (
        <div class={`toast${note.bad ? ' bad' : ''}${closing ? ' closing' : ''}`} role={note.bad ? 'alert' : 'status'}><span dir="auto">{note.text}</span>{note.bad && <button type="button" class="tool" aria-label={t('Dismiss')} onClick={() => (toast.value = null)}><Icon name="close" size={14} /></button>}</div>
      )}</Presence>
      <Presence when={dropping.value}>{(closing) => <div class={closing ? 'dropzone closing' : 'dropzone'}><p>{t('Drop to open')}</p></div>}</Presence>
    </div>
  )
}
export { restore, size }
