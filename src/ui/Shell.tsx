import { effect, signal } from '@preact/signals'
import type { ComponentType } from 'preact'
import { useEffect, useErrorBoundary, useMemo, useRef, useState } from 'preact/hooks'
import { actions, DIRECTION, keyboard, size, toggleSidebar, turnDirection, type Action } from '../actions'
import {
  active, addImage, asking, closeDoc, cursor, docs, dropping, finding, focusMode, folder, jump, moveTab, newDoc, openData, openDialog, openFolder, openPath, openTour,
  overlay, recent, reload, rendered, restore, say, setFocusMode, setMode, toast, topLine, type Doc,
} from '../state'
import { baseName, dirName, platform, type Entry } from '../platform'
import { set, settings, SIZES, stepSize, type Mode, type Settings } from '../settings'
import { countWords } from '../lib/markdown'
import type { Dir } from '../lib/direction'
import { num, t } from '../lib/i18n'
import { FindBar } from './FindBar'
import { Icon, type IconName } from './icons'
import { Modal } from './Modal'
import { Popover } from './Popover'
import { Reader } from './Reader'

const narrow = matchMedia('(max-width: 719px)')
const small = signal(narrow.matches)
narrow.addEventListener('change', (e) => (small.value = e.matches))

/** "جلسه.md" keeps its extension on the right, as in Explorer, in both interface languages. */
function FileName({ name }: { name: string }) {
  const cut = /\.(md|markdown|mdown|mkd|txt)$/i.exec(name)?.index ?? name.length
  return <span dir="ltr" class="filename"><bdi>{name.slice(0, cut)}</bdi><i>{name.slice(cut)}</i></span>
}

// ---------- Top bar
function Tab({ doc }: { doc: Doc }) {
  const on = active.value === doc
  const el = useRef<HTMLDivElement>(null)
  useEffect(() => { if (on) el.current?.scrollIntoView({ block: 'nearest', inline: 'nearest' }) }, [on])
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
        const box = other.getBoundingClientRect()
        return other !== tab && e.clientX > box.left + box.width * 0.25 && e.clientX < box.right - box.width * 0.25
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
  return (
    <div class={`tab${on ? ' on' : ''}`} ref={el} onPointerDown={drag} onAuxClick={(e) => { if (e.button === 1) closeDoc(doc) }}>
      <button type="button" role="tab" aria-selected={on} class="tabname" dir="ltr" title={doc.path.value ?? doc.title} onClick={() => (active.value = doc)}><FileName name={doc.title} /></button>
      <button type="button" class={`tabclose${doc.dirty.value ? ' dirty' : ''}`} aria-label={`${t('Close tab')}: ${doc.title}`} onClick={() => closeDoc(doc)}>
        <i /><Icon name="close" size={14} />
      </button>
    </div>
  )
}
function Modes() {
  const mode = active.value!.mode.value
  const shown: Mode[] = small.value ? ['read', 'edit'] : ['read', 'edit', 'split']
  const current = small.value && mode === 'split' ? 'edit' : mode
  const label = { read: 'Read', edit: 'Edit', split: 'Split' } as const
  return (
    <div class="modes" role="radiogroup" aria-label={t('Views')}>
      {shown.map((m) => (
        <button key={m} type="button" role="radio" aria-checked={current === m} aria-label={t(label[m])} title={`${t(label[m])}  ${m === 'split' ? 'Ctrl+\\' : 'Ctrl+E'}`} onClick={() => setMode(m)}>
          <Icon name={m} size={17} /><span>{t(label[m])}</span>
        </button>
      ))}
    </div>
  )
}
const Item = ({ action }: { action: Action }) => (
  <button type="button" role="menuitem" class="item" disabled={action.needsDoc && !active.value} onClick={() => { overlay.value = null; action.run() }}>
    <span>{t(action.label)}</span>{action.keys && <kbd dir="ltr">{action.keys}</kbd>}
  </button>
)
function TopBar() {
  return (
    <header class="top">
      <button type="button" class="tool" aria-label={t('Show or hide sidebar')} title={`${t('Show or hide sidebar')}  Ctrl+Shift+E`} aria-pressed={settings.value.sidebar} onClick={() => toggleSidebar()}><Icon name="sidebar" /></button>
      <div class="tabs" role="tablist" aria-label={t('Open documents')}>{docs.value.map((d) => <Tab key={d.id} doc={d} />)}</div>
      <button type="button" class="tool" aria-label={t('New document')} title={`${t('New document')}  Ctrl+N`} onClick={newDoc}><Icon name="plus" /></button>
      <span class="gap" />
      {active.value && <Modes />}
      <button type="button" class="tool" aria-label={t('Commands and files')} title={`${t('Commands and files')}  Ctrl+P`} onClick={() => (overlay.value = 'palette')}><Icon name="search" /></button>
      <Popover open={overlay.value === 'menu'} setOpen={(o) => (overlay.value = o ? 'menu' : null)} label={t('More')} button={<Icon name="more" />} cls="tool">
        <Item action={actions.open} /><Item action={actions.folder} /><hr />
        <Item action={actions.save} /><Item action={actions.saveAs} /><hr />
        <Item action={actions.find} /><Item action={actions.focus} /><Item action={actions.direction} /><Item action={actions.persian} /><hr />
        <Item action={actions.html} /><Item action={actions.print} /><hr />
        <Item action={actions.settings} />
      </Popover>
    </header>
  )
}

// ---------- Sidebar
function Folder({ path, depth }: { path: string; depth: number }) {
  const [list, setList] = useState<Entry[] | null>(null)
  const [open, setOpen] = useState<Record<string, boolean>>({})
  useEffect(() => {
    let alive = true
    const load = () => platform.list(path).then((l) => alive && setList(l), () => alive && setList([]))
    load()
    addEventListener('focus', load)
    return () => { alive = false; removeEventListener('focus', load) }
  }, [path])
  if (!list) return null
  if (!list.length) return <p class="hint">{t('No Markdown files in this folder.')}</p>
  return (
    <ul>
      {list.map((e) => (
        <li key={e.path}>
          <button type="button" class={`row${active.value?.path.value === e.path ? ' on' : ''}`} style={{ '--depth': depth }} aria-expanded={e.dir ? !!open[e.path] : undefined}
            onClick={() => { if (e.dir) setOpen({ ...open, [e.path]: !open[e.path] }); else { openPath(e.path); if (small.value) set({ sidebar: false }) } }}>
            {e.dir ? <Icon name="chevron" size={14} /> : <Icon name="file" size={15} />}<FileName name={e.name} />
          </button>
          {e.dir && open[e.path] && <Folder path={e.path} depth={depth + 1} />}
        </li>
      ))}
    </ul>
  )
}
function Outline() {
  const { headings } = rendered.value
  const list = useRef<HTMLUListElement>(null)
  const line = topLine.value
  useEffect(() => { list.current?.querySelector('[aria-current]')?.scrollIntoView({ block: 'nearest' }) }, [line])
  if (!active.value || !headings.length) return <p class="hint">{t('Headings appear here as you write them.')}</p>
  const top = Math.min(...headings.map((h) => h.level))
  const here = headings.findLastIndex((h) => h.line <= topLine.value + 0.9)
  return (
    <ul ref={list}>
      {headings.map((h, i) => (
        <li key={h.id}>
          <button type="button" class={i === here ? 'row heading here' : 'row heading'} aria-current={i === here ? 'location' : undefined} dir={h.dir} style={{ '--depth': h.level - top }} onClick={() => { jump.value = { line: h.line }; if (small.value) set({ sidebar: false }) }}><span>{h.text}</span></button>
        </li>
      ))}
    </ul>
  )
}
function Sidebar() {
  const tab = settings.value.sidebarTab
  return (
    <>
      <div class="scrim" onClick={() => set({ sidebar: false })} />
      <aside class="side" aria-label={t(tab === 'files' ? 'Files' : 'Outline')}>
        <div class="sidetabs" role="tablist">
          {(['outline', 'files'] as const).map((k) => (
            <button key={k} type="button" role="tab" aria-selected={tab === k} onClick={() => set({ sidebarTab: k })}>{t(k === 'files' ? 'Files' : 'Outline')}</button>
          ))}
        </div>
        <nav>
          {tab === 'outline' ? <Outline /> : folder.value ? (
            <>
              <div class="foldername"><b dir="auto" title={folder.value}>{baseName(folder.value)}</b>
                <button type="button" class="tool" aria-label={t('Close folder')} title={t('Close folder')} onClick={() => (folder.value = null)}><Icon name="close" size={14} /></button></div>
              <Folder path={folder.value} depth={0} key={folder.value} />
            </>
          ) : (
            <div class="hint"><p>{t('Open a folder to keep its Markdown files at hand.')}</p><button type="button" class="btn small" onClick={openFolder}>{t('Open folder…')}</button></div>
          )}
        </nav>
      </aside>
    </>
  )
}

// ---------- Work area
const PersianSheet = signal<ComponentType | null>(null)
effect(() => {
  if (overlay.value === 'persian' && !PersianSheet.peek()) void import('./Persian').then((m) => (PersianSheet.value = m.PersianSheet))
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
      {finding.value && <FindBar />}
      {doc.conflict.value && (
        <div class="notice" role="alert">
          <span>{t('This file changed on disk.')}</span>
          <button type="button" class="btn small" onClick={() => void reload(doc).catch((e) => say(String(e), true))}>{t('Load that version')}</button>
          <button type="button" class="btn small" onClick={() => (doc.conflict.value = false)}>{t('Keep mine')}</button>
        </div>
      )}
      {mode !== 'read' && (Pane ? <Pane /> : <section class="writing" />)}
      {mode === 'split' && (
        <div class="handle" role="separator" aria-orientation="vertical" aria-label={t('Split')} tabIndex={0} aria-valuenow={Math.round(settings.value.split * 100)} onPointerDown={drag}
          onDblClick={() => set({ split: 0.5 })}
          onKeyDown={(e) => {
            const by = { ArrowLeft: -0.03, ArrowRight: 0.03 }[e.key]
            if (by) set({ split: Math.min(0.75, Math.max(0.25, settings.value.split + (document.dir === 'rtl' ? -by : by))) })
          }} />
      )}
      <div class={mode === 'edit' ? 'pane away' : 'pane'}><Reader hidden={mode === 'edit'} /></div>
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
function Palette() {
  const [query, setQuery] = useState('')
  const [at, setAt] = useState(0)
  const list = useRef<HTMLDivElement>(null)
  const close = () => (overlay.value = null)
  const all = useMemo<Choice[]>(() => [
    ...docs.value.filter((d) => d !== active.value).map((d) => ({ group: 'Open tabs', label: d.title, detail: d.path.value ?? '', icon: 'file' as const, run: () => (active.value = d) })),
    ...recent.value.filter((p) => !docs.value.some((d) => d.path.value === p)).map((p) => ({ group: 'Recent', label: baseName(p), detail: dirName(p), icon: 'file' as const, run: () => void openPath(p) })),
    ...Object.values(actions as Record<string, Action>).filter((a) => active.value || !a.needsDoc).map((a) => ({ group: 'Commands', label: t(a.label), detail: a.keys, icon: 'chevron' as const, run: a.run })),
    ...rendered.value.headings.map((h) => ({ group: 'Headings', label: h.text, icon: 'heading' as const, dir: h.dir, run: () => (jump.value = { line: h.line }) })),
  ], [])
  const want = query.trim().toLowerCase().replace(/ي/g, 'ی').replace(/ك/g, 'ک').split(/\s+/)
  const hits = all.filter((c) => { const hay = `${c.label} ${c.group === 'Commands' ? '' : c.detail ?? ''}`.toLowerCase(); return want.every((w) => hay.includes(w)) }).slice(0, 60)
  useEffect(() => { list.current?.querySelector('[aria-selected=true]')?.scrollIntoView({ block: 'nearest' }) }, [at, query])
  const pick = (c?: Choice) => { if (c) { close(); requestAnimationFrame(c.run) } }
  return (
    <Modal label={t('Commands and files')} cls="palette" close={close}>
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

function Pick<K extends keyof Settings>({ name, label, options }: { name: K; label: string; options: [Settings[K], string][] }) {
  return (
    <div class="setting" role="radiogroup" aria-label={t(label)}>
      <span>{t(label)}</span>
      <div class="modes">{options.map(([value, text]) => (
        <button key={String(value)} type="button" role="radio" aria-checked={settings.value[name] === value} onClick={() => set({ [name]: value })}>{t(text)}</button>
      ))}</div>
    </div>
  )
}
function Toggle({ name, label, help }: { name: 'lineNumbers' | 'autosave'; label: string; help?: string }) {
  return (
    <label class="setting"><span>{t(label)}{help && <small>{t(help)}</small>}</span>
      <input type="checkbox" role="switch" class="switch" checked={settings.value[name]} onChange={(e) => set({ [name]: e.currentTarget.checked })} /></label>
  )
}
function SettingsSheet() {
  const s = settings.value
  const close = () => (overlay.value = null)
  return (
    <Modal label={t('Settings')} cls="prefs" close={close}>
      <header><h2>{t('Settings')}</h2><button type="button" class="tool" aria-label={t('Close')} onClick={close}><Icon name="close" /></button></header>
      <div class="prefbody">
        <h3>{t('Appearance')}</h3>
        <div class="themes" role="radiogroup" aria-label={t('Theme')}>
          {([['system', 'System'], ['light', 'Light'], ['sepia', 'Sepia'], ['dark', 'Dark']] as const).map(([id, label]) => (
            <button key={id} type="button" role="radio" aria-checked={s.theme === id} onClick={() => set({ theme: id })}><span class="swatch" data-swatch={id}><i /><i /><i /></span>{t(label)}</button>
          ))}
        </div>
        <Pick name="language" label="Language" options={[['en', 'English'], ['fa', 'فارسی']]} />
        <h3>{t('Reading')}</h3>
        <Pick name="readingFont" label="Reading font" options={[['sans', 'Sans'], ['serif', 'Serif']]} />
        <div class="setting"><span>{t('Text size')}</span>
          <div class="stepper"><button type="button" aria-label={t('Smaller')} disabled={s.size <= SIZES[0]} onClick={() => stepSize(-1)}>−</button><output>{num(s.size)}</output><button type="button" aria-label={t('Larger')} disabled={s.size >= SIZES.at(-1)!} onClick={() => stepSize(1)}>+</button></div></div>
        <Pick name="width" label="Page width" options={[['narrow', 'Narrow'], ['comfortable', 'Comfortable'], ['wide', 'Wide'], ['full', 'Full']]} />
        <Pick name="openIn" label="Open files in" options={[['read', 'Read'], ['edit', 'Edit'], ['split', 'Split']]} />
        <h3>{t('Editing')}</h3>
        <Pick name="symbols" label="Markdown symbols" options={[['line', 'Only on the current line'], ['always', 'Always']]} />
        <Pick name="editorFont" label="Source font" options={[['mono', 'Mono'], ['sans', 'Sans']]} />
        <Toggle name="lineNumbers" label="Line numbers" />
        <Toggle name="autosave" label="Save automatically" help="Saves files a moment after you stop typing." />
      </div>
    </Modal>
  )
}
function Question() {
  const q = asking.value!
  return (
    <Modal label={q.title} cls="question" close={() => q.done('')}>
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
    const id = setTimeout(loadEditor, 400)
    const left = () => { if (!document.fullscreenElement && !platform.desktop) setFocusMode(false) }
    addEventListener('fullscreenchange', left)
    return () => { removeEventListener('keydown', keyboard, true); removeEventListener('fullscreenchange', left); clearTimeout(id) }
  }, [])
  if (error) return <main class="blank"><p>{t('Something went wrong while showing this document.')}</p><button class="btn" onClick={() => { active.value = null; reset() }}>{t('Close')}</button></main>
  return (
    <div class={focusMode.value ? 'app focused' : 'app'}>
      {focusMode.value
        ? <button type="button" class="leave" onClick={() => setFocusMode(false)}>{t('Leave focus mode')}</button>
        : <TopBar />}
      <div class="body">
        {settings.value.sidebar && !focusMode.value && <Sidebar />}
        {active.value ? <Work /> : <Welcome />}
      </div>
      {active.value && !focusMode.value && <StatusBar />}
      {overlay.value === 'palette' && <Palette />}
      {overlay.value === 'settings' && <SettingsSheet />}
      {overlay.value === 'persian' && active.value && PersianSheet.value && <PersianSheet.value />}
      {asking.value && <Question />}
      {toast.value && <div class={toast.value.bad ? 'toast bad' : 'toast'} role={toast.value.bad ? 'alert' : 'status'}><span dir="auto">{toast.value.text}</span>{toast.value.bad && <button type="button" class="tool" aria-label={t('Dismiss')} onClick={() => (toast.value = null)}><Icon name="close" size={14} /></button>}</div>}
      {dropping.value && <div class="dropzone"><p>{t('Drop to open')}</p></div>}
    </div>
  )
}
export { restore, size }
