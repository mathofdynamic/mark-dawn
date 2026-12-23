import {
  active, asking, closeDoc, cycle, docs, finding, focusMode, moveTab, newDoc, openDialog, openFolder, openTour, overlay, persist, rendered, reopenTab, save,
  say, setFocusMode, setMode,
} from './state'
import { platform } from './platform'
import { set, settings, stepSize } from './settings'
import { num, t } from './lib/i18n'
import type { IconName } from './ui/icons'
import { swap } from './ui/motion'

export interface Action { icon?: IconName; label: string; keys?: string; run: () => void; needsDoc?: boolean }
export const find = (kind: 'find' | 'replace' = 'find') => {
  if (!active.value) return
  if (kind === 'replace' && active.value.mode.value === 'read') setMode('edit')
  finding.value = kind
}
export const size = (by: number) => {
  stepSize(by)
  say(t('Text size {0}', num(settings.value.size)))
}
export const DIRECTION = { auto: 'Direction: automatic', rtl: 'Direction: right to left', ltr: 'Direction: left to right' } as const
export function turnDirection() {
  const dir = active.value?.dir
  if (!dir) return
  dir.value = ({ auto: 'rtl', rtl: 'ltr', ltr: 'auto' } as const)[dir.value]
  say(t(DIRECTION[dir.value]))
}
const shiftTab = (by: number) => active.value && moveTab(active.value, docs.value.indexOf(active.value) + by)
export const toggleSidebar = (tab = settings.value.sidebarTab) =>
  set({ sidebar: !(settings.value.sidebar && settings.value.sidebarTab === tab), sidebarTab: tab })

export async function exportHtml() {
  const doc = active.value
  if (!doc) return
  const path = await platform.pickSave(`${doc.title.replace(/\.(md|markdown|txt)$/i, '')}.html`, 'html')
  if (!path) return
  const { exportPage } = await import('./lib/export')
  try {
    await platform.write(path, exportPage(doc.title, rendered.value), 'UTF-8', '\n', null)
    say(t('Exported'))
  } catch (e) { say(String(e), true) }
}
/** Printing always uses the reading view, whatever is on screen. */
export const print = () => {
  overlay.value = null
  document.body.classList.add('printing')
  requestAnimationFrame(() => requestAnimationFrame(() => {
    window.print()
    document.body.classList.remove('printing')
  }))
}

export const actions = {
  new: { icon: 'plus', label: 'New document', keys: 'Ctrl+N', run: newDoc },
  open: { icon: 'file', label: 'Open file…', keys: 'Ctrl+O', run: openDialog },
  folder: { icon: 'folder', label: 'Open folder…', keys: 'Ctrl+Shift+O', run: openFolder },
  save: { icon: 'save', label: 'Save', keys: 'Ctrl+S', run: () => void save().then((ok) => ok && say(t('Saved'))), needsDoc: true },
  saveAs: { icon: 'save', label: 'Save as…', keys: 'Ctrl+Shift+S', run: () => void save(undefined, true).then((ok) => ok && say(t('Saved'))), needsDoc: true },
  read: { icon: 'read', label: 'Read', keys: 'Ctrl+E', run: () => swap(() => setMode('read')), needsDoc: true },
  edit: { icon: 'edit', label: 'Edit', keys: 'Ctrl+E', run: () => swap(() => setMode('edit')), needsDoc: true },
  split: { icon: 'split', label: 'Split', keys: 'Ctrl+\\', run: () => swap(() => setMode('split')), needsDoc: true },
  find: { icon: 'search', label: 'Find', keys: 'Ctrl+F', run: () => find(), needsDoc: true },
  replace: { label: 'Replace', keys: 'Ctrl+H', run: () => find('replace'), needsDoc: true },
  outline: { label: 'Outline', run: () => set({ sidebar: true, sidebarTab: 'outline' }), needsDoc: true },
  sidebar: { label: 'Show or hide sidebar', keys: 'Ctrl+Shift+E', run: () => toggleSidebar() },
  fit: { icon: 'fit', label: 'Fit to window', keys: 'Ctrl+.', run: () => set({ width: settings.value.width === 'fit' ? 'auto' : 'fit' }), needsDoc: true },
  focus: { icon: 'focus', label: 'Focus mode', keys: 'F11', run: () => setFocusMode(!focusMode.value), needsDoc: true },
  direction: { icon: 'direction', label: 'Change text direction', run: turnDirection, needsDoc: true },
  persian: { icon: 'sparkle', label: 'Clean up Persian text', run: () => void (overlay.value = 'persian'), needsDoc: true },
  html: { icon: 'export', label: 'Export as HTML…', run: exportHtml, needsDoc: true },
  print: { icon: 'print', label: 'Print or save as PDF…', run: print, needsDoc: true },
  settings: { icon: 'gear', label: 'Settings', keys: 'Ctrl+,', run: () => void (overlay.value = 'settings') },
  close: { label: 'Close tab', keys: 'Ctrl+W', run: () => void closeDoc(), needsDoc: true },
  reopen: { label: 'Reopen closed tab', keys: 'Ctrl+Shift+T', run: reopenTab },
  tour: { label: 'Quick tour', run: () => void openTour() },
} satisfies Record<string, Action>

const writing = () => active.value && active.value.mode.value !== 'read'
const format = (act: (run: typeof import('./commands')) => void) => () => void import('./commands').then(act)

const NAMED: Record<number, string> = {
  9: 'Tab', 33: 'PageUp', 34: 'PageDown', 107: 'NumpadAdd', 109: 'NumpadSubtract', 187: 'Equal', 188: 'Comma', 189: 'Minus', 190: 'Period', 220: 'Backslash',
}
/** Remote desktop, on-screen keyboards and text expanders send keys without a physical position. */
const codeOf = ({ code, keyCode: n }: KeyboardEvent) =>
  code || (n >= 65 && n <= 90 ? `Key${String.fromCharCode(n)}` : n >= 48 && n <= 57 ? `Digit${n - 48}` : (NAMED[n] ?? ''))

/** Uses physical keys: with a Persian keyboard, Ctrl+B still arrives as KeyB. */
export function keyboard(event: KeyboardEvent) {
  if (event.defaultPrevented && !event.ctrlKey && !event.metaKey) return
  if (event.key === 'F11') {
    event.preventDefault()
    return setFocusMode(!focusMode.value)
  }
  if (event.key === 'Escape' && focusMode.value && !overlay.value && !finding.value && !asking.value) {
    event.preventDefault()
    return setFocusMode(false)
  }
  const ctrl = event.ctrlKey || event.metaKey
  if (!ctrl || event.altKey) return
  const id = `${event.shiftKey ? 'Shift+' : ''}${codeOf(event)}`
  if (overlay.value === 'persian' || (overlay.value === 'settings' && id !== 'Comma')) return
  const map: Record<string, (() => void) | false | null | undefined> = {
    KeyN: actions.new.run, KeyO: actions.open.run, 'Shift+KeyO': actions.folder.run,
    KeyS: actions.save.run, 'Shift+KeyS': actions.saveAs.run, KeyW: actions.close.run,
    KeyP: () => (overlay.value = overlay.value === 'palette' ? null : 'palette'), 'Shift+KeyP': () => (overlay.value = 'palette'),
    KeyF: actions.find.run, KeyH: actions.replace.run, Comma: () => (overlay.value = overlay.value === 'settings' ? null : 'settings'),
    KeyE: () => swap(() => setMode(active.value?.mode.value === 'read' ? 'edit' : 'read')), Backslash: () => swap(() => setMode(active.value?.mode.value === 'split' ? 'edit' : 'split')),
    Period: actions.fit.run,
    'Shift+KeyT': reopenTab, 'Shift+PageUp': () => shiftTab(-1), 'Shift+PageDown': () => shiftTab(1),
    'Shift+KeyE': actions.sidebar.run, Tab: () => swap(() => cycle(1), 'next'), 'Shift+Tab': () => swap(() => cycle(-1), 'back'),
    Equal: () => size(1), 'Shift+Equal': () => size(1), NumpadAdd: () => size(1), Minus: () => size(-1), NumpadSubtract: () => size(-1), Digit0: () => set({ size: 17 }),
    KeyB: writing() && format((r) => r.wrap('**')), KeyI: writing() && format((r) => r.wrap('*')), KeyK: writing() && format((r) => r.link()),
    Digit1: writing() && format((r) => r.lines('h1')), Digit2: writing() && format((r) => r.lines('h2')),
    Digit3: writing() && format((r) => r.lines('h3')), Digit4: writing() && format((r) => r.lines('h4')),
  }
  const act = map[id]
  if (!act) return
  event.preventDefault()
  event.stopPropagation()
  act()
}
addEventListener('beforeunload', () => void persist())
