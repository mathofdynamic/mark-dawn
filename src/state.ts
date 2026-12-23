import { batch, computed, effect, signal, type Signal } from '@preact/signals'
import type { EditorState, TransactionSpec } from '@codemirror/state'
import { Conflict, platform, type FileData, type Session } from './platform'
import { firstStart, seeThrough, set, settings, theme, type Mode } from './settings'
import { render } from './lib/markdown'
import type { DirMode } from './lib/direction'
import { t } from './lib/i18n'
import type { Span } from './lib/search'

let nextId = 1
export class Doc {
  id = nextId++
  path: Signal<string | null>
  name: Signal<string>
  text: Signal<string>
  saved: Signal<string>
  mode: Signal<Mode>
  dir: Signal<DirMode> = signal(settings.peek().direction)
  /** Source line at the top of the view, shared so switching views keeps your place. */
  line = 0
  /** Another program changed the file while there are unsaved edits here. */
  conflict = signal(false)
  /** Set while a change made by another program is being shown, so the reader can point it out. */
  incoming = false
  mark: string | null = null
  stamp: string
  encoding: string
  eol: string
  /** The editor keeps undo history here while the tab is in the background. */
  editor: EditorState | null = null
  dirty = computed(() => this.text.value !== this.saved.value)

  constructor(file: Partial<FileData>, mode: Mode) {
    this.path = signal(file.path ?? null)
    this.name = signal(file.name ?? '')
    this.text = signal(file.text ?? '')
    this.saved = signal(file.text ?? '')
    this.stamp = file.stamp ?? ''
    this.encoding = file.encoding ?? 'UTF-8'
    this.eol = file.eol ?? '\n'
    this.mode = signal(mode)
  }
  get title() {
    return this.name.value || t('Untitled')
  }
}

export const docs = signal<Doc[]>([])
export const active = signal<Doc | null>(null)
export const folder = signal<string | null>(null)
export const recent = signal<string[]>([])
/** Source line at the top of the view; the outline follows it. */
export const topLine = signal(0)
export const focusMode = signal(false)
export const cursor = signal({ line: 1, column: 1 })
export const overlay = signal<'palette' | 'settings' | 'menu' | 'persian' | null>(null)
export const finding = signal<null | 'find' | 'replace'>(null)
export const dropping = signal(false)
export const jump = signal<{ line: number } | null>(null)

export interface Ask { title: string; body: string; actions: { label: string; kind?: 'primary' | 'danger'; value: string }[]; done: (value: string) => void }
export const asking = signal<Ask | null>(null)
export const ask = (title: string, body: string, actions: Ask['actions']) =>
  new Promise<string>((resolve) => (asking.value = { title, body, actions, done: (v) => { asking.value = null; resolve(v) } }))

export const toast = signal<{ text: string; bad: boolean } | null>(null)
let toastTimer = 0
export function say(text: string, bad = false) {
  toast.value = { text, bad }
  clearTimeout(toastTimer)
  toastTimer = window.setTimeout(() => (toast.value = null), bad ? 7000 : 2200)
}

/** The live editor registers itself so edits from the reader keep one undo history. */
export const live: {
  doc: Doc | null
  dispatch: ((spec: TransactionSpec) => void) | null
  mark: ((spans: Span[], current: number) => void) | null
  caret: (() => number) | null
} = { doc: null, dispatch: null, mark: null, caret: null }
export function edit(doc: Doc, from: number, to: number, insert: string) {
  const changes = { from, to, insert }
  if (live.doc === doc && live.dispatch) return live.dispatch({ changes, userEvent: 'input' })
  if (doc.editor) doc.editor = doc.editor.update({ changes }).state
  const text = doc.text.value
  doc.text.value = text.slice(0, from) + insert + text.slice(to)
}
/** Several edits as one undo step. Positions refer to the text before the change. */
export function editMany(doc: Doc, changes: { from: number; to: number; insert: string }[]) {
  if (!changes.length) return
  if (live.doc === doc && live.dispatch) return live.dispatch({ changes, userEvent: 'input' })
  if (doc.editor) doc.editor = doc.editor.update({ changes }).state
  let text = doc.text.value
  for (const { from, to, insert } of [...changes].reverse()) text = text.slice(0, from) + insert + text.slice(to)
  doc.text.value = text
}
/** Swaps in new text by touching only the part that differs, so the caret and scroll stay put. */
function replaceAll(doc: Doc, text: string) {
  const old = doc.text.value
  if (old === text) return
  let head = 0
  while (head < old.length && head < text.length && old[head] === text[head]) head++
  let tail = 0
  while (tail < old.length - head && tail < text.length - head && old[old.length - 1 - tail] === text[text.length - 1 - tail]) tail++
  edit(doc, head, old.length - tail, text.slice(head, text.length - tail))
}

// Rendering follows typing, but waits its turn on documents that are slow to parse.
const shown = signal<{ doc: Doc | null; text: string; dir: DirMode }>({ doc: null, text: '', dir: 'auto' })
let cost = 0
let timer = 0
effect(() => {
  const doc = active.value
  const next = { doc, text: doc?.text.value ?? '', dir: doc?.dir.value ?? ('auto' as DirMode) }
  clearTimeout(timer)
  if (doc !== shown.peek().doc || next.dir !== shown.peek().dir || cost < 6) shown.value = next
  else timer = window.setTimeout(() => (shown.value = next), Math.min(400, cost * 3))
})
export const rendered = computed(() => {
  const began = performance.now()
  const out = render(shown.value.text, shown.value.dir)
  cost = performance.now() - began
  return out
})

const same = (a: string, b: string) => a.replace(/\\/g, '/').toLowerCase() === b.replace(/\\/g, '/').toLowerCase()
export function openData(file: FileData, mode: Mode = settings.value.openIn) {
  batch(() => {
    recent.value = [file.path, ...recent.value.filter((p) => !same(p, file.path))].slice(0, 15)
    const already = docs.value.find((d) => d.path.value && same(d.path.value, file.path))
    if (already) return void (active.value = already)
    const doc = new Doc(file, file.text.trim() ? mode : 'edit')
    // Opening a file from the blank starting tab replaces that tab.
    const blank = active.value && !active.value.path.value && !active.value.text.value ? active.value : null
    docs.value = blank ? docs.value.map((d) => (d === blank ? doc : d)) : [...docs.value, doc]
    active.value = doc
  })
}
export async function openPath(path: string) {
  try {
    openData(await platform.read(path))
  } catch (error) {
    recent.value = recent.value.filter((p) => p !== path)
    say(`${t('Could not open “{0}”.', path.split(/[\\/]/).pop()!)} ${platform.desktop ? String(error) : ''}`.trim(), true)
  }
}
export const openDialog = async () => {
  try { (await platform.pickFile()).forEach((f) => openData(f)) } catch (e) { say(String(e), true) }
}
export async function openFolder() {
  const path = await platform.pickFolder()
  if (path) {
    folder.value = path
    set({ sidebar: true, sidebarTab: 'files' })
  }
}
export function newDoc() {
  const doc = new Doc({}, 'edit')
  docs.value = [...docs.value, doc]
  active.value = doc
}

const saving = new Map<Doc, Promise<boolean>>()
let busy: Promise<boolean> | undefined
/** Saves run one at a time per document, so autosave and Ctrl+S cannot race each other. */
export function save(doc: Doc | null = active.value, as = false): Promise<boolean> {
  if (!doc) return Promise.resolve(false)
  const run = (saving.get(doc) ?? Promise.resolve(true)).then(() => writeDoc(doc, as)).finally(() => { if (busy === run) busy = undefined })
  saving.set(doc, run)
  busy = run
  return run
}
async function writeDoc(doc: Doc, as: boolean): Promise<boolean> {
  let path = doc.path.value
  const other = as || !path
  if (other) {
    const heading = doc.text.value.split('\n').find((l) => l.trim())?.replace(/[#*_`>\\/:?"<>|]/g, '').trim().slice(0, 60)
    path = await platform.pickSave(doc.name.value || `${heading || t('Untitled')}.md`, 'md')
    if (!path) return false
  }
  const text = doc.text.value
  const write = (stamp: string | null) => platform.write(path!, text, doc.encoding, doc.eol, stamp)
  try {
    try {
      Object.assign(doc, await write(other ? null : doc.stamp))
    } catch (error) {
      if (!(error instanceof Conflict)) throw error
      const choice = await ask(t('This file changed on disk.'), t('Another program saved a newer version of “{0}”.', doc.title), [
        { label: t('Cancel'), value: '' }, { label: t('Load that version'), value: 'load' }, { label: t('Keep mine and overwrite'), value: 'keep', kind: 'primary' },
      ])
      if (choice === 'load') return reload(doc)
      if (choice !== 'keep') return false
      Object.assign(doc, await write(null))
    }
    batch(() => {
      doc.saved.value = text
      doc.conflict.value = false
      doc.path.value = path
      doc.name.value = path!.split(/[\\/]/).pop()!
      recent.value = [path!, ...recent.value.filter((p) => !same(p, path!))].slice(0, 15)
    })
    return true
  } catch (error) {
    say(`${t('Could not save “{0}”.', doc.title)} ${error instanceof Error ? error.message : error}`, true)
    return false
  }
}
export async function reload(doc: Doc) {
  const file = await platform.read(doc.path.value!)
  doc.incoming = true
  setTimeout(() => (doc.incoming = false), 600)
  batch(() => {
    doc.conflict.value = false
    replaceAll(doc, file.text)
    doc.saved.value = file.text
  })
  Object.assign(doc, { stamp: file.stamp, encoding: file.encoding, eol: file.eol })
  return true
}

export async function closeDoc(doc: Doc | null = active.value) {
  if (!doc) return
  if (doc.dirty.value && (doc.path.value || doc.text.value.trim())) {
    active.value = doc
    const choice = await ask(t('Save changes to “{0}”?', doc.title), t('Your edits will be lost if you close it without saving.'), [
      { label: t('Don’t save'), value: 'drop', kind: 'danger' }, { label: t('Cancel'), value: '' }, { label: t('Save'), value: 'save', kind: 'primary' },
    ])
    if (!choice || (choice === 'save' && !(await save(doc)))) return
  }
  batch(() => {
    const at = docs.value.indexOf(doc)
    docs.value = docs.value.filter((d) => d !== doc)
    if (doc.path.value || doc.text.value.trim()) closed.value = [...closed.value, { doc, at }].slice(-15)
    if (active.value === doc) active.value = docs.value[Math.min(at, docs.value.length - 1)] ?? null
  })
}
/** Closed tabs keep their text and undo history until the app quits. */
export const closed = signal<{ doc: Doc; at: number }[]>([])
export function reopenTab() {
  const last = closed.value.at(-1)
  if (!last) return
  batch(() => {
    closed.value = closed.value.slice(0, -1)
    const path = last.doc.path.value
    const already = path && docs.value.find((d) => d.path.value && same(d.path.value, path))
    if (!already) docs.value = docs.value.toSpliced(last.at, 0, last.doc)
    active.value = already || last.doc
  })
  void checkDisk()
}
export function moveTab(doc: Doc, to: number) {
  const list = docs.value.filter((d) => d !== doc)
  const at = Math.max(0, Math.min(list.length, to))
  if (docs.value.indexOf(doc) !== at) docs.value = list.toSpliced(at, 0, doc)
}
export function setFocusMode(on: boolean) {
  if (on === focusMode.value || (on && !active.value)) return
  focusMode.value = on
  void platform.fullscreen(on).catch(() => {})
  if (on) say(t('Press Esc to leave focus mode'))
}
/** The tour is an ordinary unsaved document, so it can be edited and closed freely. */
export async function openTour() {
  const { default: text } = settings.value.language === 'fa' ? await import('./tour/fa.md?raw') : await import('./tour/en.md?raw')
  const name = t('Quick tour')
  const open = docs.value.find((d) => !d.path.value && d.name.value === name)
  if (open) return void (active.value = open)
  const doc = new Doc({ name, text }, 'read')
  docs.value = [...docs.value, doc]
  active.value = doc
}

/** Puts a picture next to the document and a link to it at the caret. */
export async function addImage(image: Parameters<typeof platform.addImage>[1]) {
  const doc = active.value
  if (!doc) return
  // The picture needs a folder, so a new document has to be saved first.
  if (!doc.path.value && !(await save(doc))) return
  try {
    const path = await platform.addImage(doc.path.value!, image)
    const at = live.doc === doc && live.caret ? live.caret() : doc.text.value.length
    const target = /[\s()]/.test(path) ? `<${path}>` : path
    const insert = `![](${target})`
    if (live.doc === doc && live.dispatch) live.dispatch({ changes: { from: at, insert }, selection: { anchor: at + insert.length }, scrollIntoView: true, userEvent: 'input.paste' })
    else edit(doc, at, at, insert)
  } catch (error) {
    say(`${t('Could not add the picture.')} ${error instanceof Error ? error.message : error}`, true)
  }
}

export function cycle(by: number) {
  const list = docs.value
  if (active.value && list.length) active.value = list[(list.indexOf(active.value) + by + list.length) % list.length]
}
export function setMode(mode: Mode) {
  if (active.value) active.value.mode.value = mode
}

/** Files edited elsewhere reload quietly when there is nothing here to lose. */
export async function checkDisk() {
  for (const doc of docs.value) {
    const path = doc.path.value
    if (!path) continue
    const mark = await platform.changed(path).catch(() => null)
    if (!mark || mark === doc.mark) continue
    const now = await platform.stamp(path).catch(() => null)
    // A file being written can be read half-finished; act only once it has settled.
    if (!now || (await platform.changed(path).catch(() => null)) !== mark) continue
    doc.mark = mark
    if (now === doc.stamp || (busy && saving.get(doc) === busy)) continue
    if (doc.dirty.value) doc.conflict.value = true
    else await reload(doc).catch(() => {})
  }
}

const snapshot = (): Session => ({
  tabs: docs.value.map((d) => ({
    path: d.path.value, name: d.name.value, draft: d.dirty.value || !d.path.value ? d.text.value : null,
    stamp: d.stamp, encoding: d.encoding, eol: d.eol, mode: d.mode.value, line: d.line, dir: d.dir.value,
  })),
  active: active.value ? docs.value.indexOf(active.value) : -1,
  folder: folder.value,
  recent: recent.value,
  theme: settings.value.look === 'paper' ? 'sepia' : theme.value,
  material: seeThrough.value ? settings.value.material : 'none',
})
export const persist = () => platform.saveSession(snapshot()).catch((e) => console.error('session', e))

export async function restore() {
  const { session, files, disk, previous } = await platform.boot()
  if (previous) {
    recent.value = previous.recent_files.slice(0, 15)
    if (firstStart)
      set({
        language: previous.language === 'persian' ? 'fa' : 'en',
        look: previous.theme === 'sepia' ? 'paper' : 'windows',
        scheme: previous.auto_theme || previous.theme === 'system' ? 'system' : previous.dark ? 'dark' : 'light',
      })
  }
  if (session) {
    const tabs = await Promise.all(
      session.tabs.map(async (tab) => {
        const file = tab.path ? (disk?.[tab.path] ?? (await platform.read(tab.path).catch(() => null))) : null
        if (!settings.value.reopen && tab.draft === null) return null
        if (tab.draft === null && !file) return say(t('Could not find “{0}”.', tab.name), true), null
        const doc = new Doc(file ?? { path: tab.path ?? undefined, name: tab.name, stamp: tab.stamp }, tab.mode as Mode)
        if (tab.draft !== null) {
          doc.text.value = tab.draft
          // Keep the old stamp: if the file moved on since, saving must ask first.
          Object.assign(doc, { stamp: tab.stamp, encoding: tab.encoding, eol: tab.eol })
        }
        doc.line = tab.line
        doc.dir.value = tab.dir as DirMode
        return doc
      }),
    )
    batch(() => {
      folder.value = session.folder
      recent.value = session.recent
      docs.value = tabs.filter((d) => d !== null)
      active.value = tabs[session.active] ?? docs.value.at(-1) ?? null
    })
  }
  files.forEach((f) => openData(f))

  let sessionTimer = 0
  effect(() => {
    snapshot()
    clearTimeout(sessionTimer)
    sessionTimer = window.setTimeout(persist, 700)
  })
  let saveTimer = 0
  effect(() => {
    if (!settings.value.autosave) return
    const waiting = docs.value.filter((d) => d.path.value && d.dirty.value)
    waiting.forEach((d) => d.text.value)
    clearTimeout(saveTimer)
    if (waiting.length) saveTimer = window.setTimeout(() => waiting.forEach((d) => d.dirty.value && save(d)), 1200)
  })
  effect(() => {
    const doc = active.value
    platform.setTitle(doc ? `${doc.dirty.value ? '• ' : ''}${doc.title} — mark-dawn` : 'mark-dawn')
  })
  effect(() => { topLine.value = active.value?.line ?? 0 })
  effect(() => { if (!active.value) setFocusMode(false) })
  effect(() => {
    const { material, scheme, look } = settings.value
    void platform.backdrop(seeThrough.value ? material : 'none', look === 'paper' ? 'light' : scheme === 'system' ? null : scheme).catch(() => {})
  })
  addEventListener('focus', checkDisk)
  const poll = async () => {
    if (document.visibilityState === 'visible') await checkDisk()
    setTimeout(poll, 1000)
  }
  setTimeout(poll, 1500)
  addEventListener('blur', persist)
  addEventListener('pagehide', persist)
}
