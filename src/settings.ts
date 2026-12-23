import { computed, effect, signal } from '@preact/signals'

export type Mode = 'read' | 'edit' | 'split'
export type Accent = 'auto' | 'blue' | 'purple' | 'pink' | 'red' | 'orange' | 'green' | 'teal' | 'graphite'
export interface Settings {
  look: 'windows' | 'dawn' | 'paper'
  scheme: 'system' | 'light' | 'dark'
  accent: Accent
  material: 'mica' | 'tabbed' | 'acrylic' | 'none'
  glass: boolean
  motion: 'auto' | 'full' | 'gentle' | 'off'
  density: 'cozy' | 'compact'
  language: 'en' | 'fa'
  /** system, sans, serif, or the name of an installed font */
  readingFont: string
  persianFont: string
  editorFont: 'mono' | 'sans'
  size: number
  leading: number
  width: 'auto' | 'narrow' | 'comfortable' | 'wide' | 'fit'
  justify: boolean
  wrapCode: boolean
  progress: boolean
  symbols: 'line' | 'always'
  lineNumbers: boolean
  activeLine: boolean
  typewriter: boolean
  spellcheck: boolean
  formatBar: boolean
  indent: number
  autosave: boolean
  openIn: Mode
  reopen: boolean
  direction: 'auto' | 'rtl' | 'ltr'
  statusBar: boolean
  sidebar: boolean
  sidebarTab: 'outline' | 'files'
  split: number
}

const KEY = 'mark-dawn:settings'
export const defaults: Settings = {
  look: 'windows', scheme: 'system', accent: 'auto', material: 'mica', glass: true, motion: 'auto', density: 'cozy',
  language: navigator.language.startsWith('fa') ? 'fa' : 'en',
  readingFont: 'system', persianFont: 'Vazirmatn', editorFont: 'mono', size: 17, leading: 1.75, width: 'auto', justify: false, wrapCode: false, progress: true,
  symbols: 'line', lineNumbers: false, activeLine: false, typewriter: false, spellcheck: true, formatBar: true, indent: 2,
  autosave: false, openIn: 'read', reopen: true, direction: 'auto', statusBar: true,
  sidebar: false, sidebarTab: 'outline', split: 0.5,
}

/** 3.0 had one theme list and fixed widths; everything else kept its name. */
function upgrade(saved: Record<string, unknown>) {
  if ('theme' in saved && !('look' in saved)) {
    saved.look = saved.theme === 'sepia' ? 'paper' : 'windows'
    saved.scheme = saved.theme === 'sepia' ? 'system' : saved.theme
    if (saved.width === 'full') saved.width = 'fit'
    else if (saved.width === 'comfortable') delete saved.width
    if (saved.readingFont === 'sans') delete saved.readingFont
  }
  return saved
}
function load(): Settings {
  try {
    const saved = upgrade(JSON.parse(localStorage.getItem(KEY) ?? '{}'))
    // A hand-edited or older settings file must never stop the app from starting.
    const good = Object.entries(saved).filter(([k, v]) => k in defaults && typeof v === typeof defaults[k as keyof Settings])
    return { ...defaults, ...Object.fromEntries(good) }
  } catch {
    return defaults
  }
}

/** What the desktop app knows before the page loads. */
export interface Look { accent?: { light: string; dark: string } | null; material?: boolean; warm?: boolean }
const boot = (window as unknown as { __BOOT__?: Look }).__BOOT__
/** True on the very first start. The installer's unseen warm-up run does not count and must leave no trace. */
export const firstStart = (() => { try { return localStorage.getItem(KEY) === null } catch { return false } })()
export const settings = signal<Settings>(load())
export const set = (change: Partial<Settings>) => (settings.value = { ...settings.value, ...change })
export const reset = () => (settings.value = { ...defaults, language: settings.value.language, sidebar: settings.value.sidebar })
export const SIZES = [13, 14, 15, 16, 17, 18, 20, 22, 25, 28]
export const stepSize = (by: number) => {
  const now = SIZES.findIndex((s) => s >= settings.value.size)
  set({ size: SIZES[Math.max(0, Math.min(SIZES.length - 1, now + by))] })
}

const watch = (query: string) => {
  const list = matchMedia(query)
  const on = signal(list.matches)
  list.addEventListener('change', (e) => (on.value = e.matches))
  return on
}
const systemDark = watch('(prefers-color-scheme: dark)')
const lessMotion = watch('(prefers-reduced-motion: reduce)')
export const theme = computed<'light' | 'dark'>(() => {
  const { look, scheme } = settings.value
  if (look === 'paper') return 'light'
  return scheme === 'system' ? (systemDark.value ? 'dark' : 'light') : scheme
})
export const motion = computed(() => {
  const { motion } = settings.value
  return motion === 'auto' ? (lessMotion.value ? 'gentle' : 'full') : motion
})

// ---- Accent: text and buttons must stay readable whatever colour Windows is set to.
export const ACCENTS: Record<Exclude<Accent, 'auto'>, [light: string, dark: string]> = {
  blue: ['#0067c0', '#4cc2ff'], purple: ['#744da9', '#c3a5f0'], pink: ['#b4155f', '#ff9cc4'], red: ['#b3261e', '#ff99a4'],
  orange: ['#944600', '#ffb26b'], green: ['#0f6b0f', '#7fd47f'], teal: ['#00666d', '#5fd3da'], graphite: ['#5a5a5a', '#c4c4c4'],
}
export const systemAccent = signal(boot?.accent ?? null)
const parse = (hex: string) => [1, 3, 5].map((i) => parseInt(hex.slice(i, i + 2), 16))
const lum = (rgb: number[]) => rgb.map((v) => ((v /= 255) <= 0.04045 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4)).reduce((s, v, i) => s + v * [0.2126, 0.7152, 0.0722][i], 0)
export const contrast = (a: string, b: string) => {
  const [x, y] = [lum(parse(a)), lum(parse(b))]
  return (Math.max(x, y) + 0.05) / (Math.min(x, y) + 0.05)
}
export function readable(colour: string, page: string): string {
  const towards = lum(parse(page)) > 0.4 ? 0 : 255
  let rgb = parse(colour)
  const hex = () => '#' + rgb.map((v) => Math.round(v).toString(16).padStart(2, '0')).join('')
  for (let i = 0; i < 20 && contrast(hex(), page) < 4.8; i++) rgb = rgb.map((v) => v + (towards - v) * 0.1)
  return hex()
}
const PAGE = { windows: { light: '#f6f6f6', dark: '#2b2b2b' }, dawn: { light: '#f1f1f6', dark: '#1b1c27' }, paper: { light: '#ece1cf', dark: '#ece1cf' } }
const OWN = { windows: ['#0067c0', '#4cc2ff'], dawn: ['#4249b5', '#aab4f8'], paper: ['#7d4712', '#7d4712'] }
export const accentColour = computed(() => {
  const { look, accent } = settings.value
  const dark = theme.value === 'dark'
  const chosen = accent !== 'auto' ? ACCENTS[accent][+dark] : look === 'windows' && systemAccent.value ? systemAccent.value[theme.value] : OWN[look][+dark]
  return readable(chosen, PAGE[look][theme.value])
})

/** True when the real Windows backdrop is behind the page, so the page must not paint over it. */
export const seeThrough = computed(() => settings.value.look === 'windows' && settings.value.material !== 'none' && (boot?.material ?? !('__TAURI_INTERNALS__' in window)))

const FONTS: Record<string, string> = {
  system: "'Segoe UI Variable Text', 'Segoe UI', 'Inter Variable'", sans: "'Inter Variable'", serif: "Georgia, 'Times New Roman'",
}
effect(() => {
  const s = settings.value
  try {
    if (!boot?.warm) localStorage.setItem(KEY, JSON.stringify(s))
  } catch { /* private mode: settings last for this session */ }
  const root = document.documentElement
  Object.assign(root.dataset, {
    look: s.look, theme: theme.value, motion: motion.value, width: s.width, density: s.density,
    glass: s.glass ? 'on' : 'off', material: seeThrough.value ? 'on' : 'off', wrap: s.wrapCode ? 'on' : 'off', justify: s.justify ? 'on' : 'off',
  })
  root.lang = s.language
  root.dir = s.language === 'fa' ? 'rtl' : 'ltr'
  const latin = FONTS[s.readingFont] ?? `'${s.readingFont.replace(/['\\]/g, '')}'`
  const persian = `'${s.persianFont.replace(/['\\]/g, '')}', Vazirmatn`
  const style = {
    '--size': `${s.size}px`, '--leading': String(s.leading), '--accent': accentColour.value,
    '--read-ltr': `${latin}, ${persian}, sans-serif`, '--read-rtl': `${persian}, ${latin}, sans-serif`,
  }
  for (const [name, value] of Object.entries(style)) root.style.setProperty(name, value)
})
