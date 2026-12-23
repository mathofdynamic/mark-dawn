import { computed, effect, signal } from '@preact/signals'

export type Mode = 'read' | 'edit' | 'split'
export interface Settings {
  theme: 'system' | 'light' | 'sepia' | 'dark'
  language: 'en' | 'fa'
  readingFont: 'sans' | 'serif'
  editorFont: 'mono' | 'sans'
  size: number
  width: 'narrow' | 'comfortable' | 'wide' | 'full'
  symbols: 'line' | 'always'
  lineNumbers: boolean
  autosave: boolean
  openIn: Mode
  sidebar: boolean
  sidebarTab: 'outline' | 'files'
  split: number
}

const KEY = 'mark-dawn:settings'
export const defaults: Settings = {
  theme: 'system', language: navigator.language.startsWith('fa') ? 'fa' : 'en', readingFont: 'sans', editorFont: 'mono', size: 17, width: 'comfortable',
  symbols: 'line', lineNumbers: false, autosave: false, openIn: 'read', sidebar: false, sidebarTab: 'outline', split: 0.5,
}

function load(): Settings {
  try {
    const saved = JSON.parse(localStorage.getItem(KEY) ?? '{}')
    // A hand-edited or older settings file must never stop the app from starting.
    const good = Object.entries(saved).filter(([k, v]) => k in defaults && typeof v === typeof defaults[k as keyof Settings])
    return { ...defaults, ...Object.fromEntries(good) }
  } catch {
    return defaults
  }
}

/** True on the very first start. The installer's unseen warm-up run does not count and must leave no trace. */
export const firstStart = (() => { try { return localStorage.getItem(KEY) === null } catch { return false } })()
const warm = (window as unknown as { __BOOT__?: { warm?: boolean } }).__BOOT__?.warm
export const settings = signal<Settings>(load())
export const set = (change: Partial<Settings>) => (settings.value = { ...settings.value, ...change })
export const SIZES = [13, 14, 15, 16, 17, 18, 20, 22, 25, 28]
export const stepSize = (by: number) => {
  const now = SIZES.findIndex((s) => s >= settings.value.size)
  set({ size: SIZES[Math.max(0, Math.min(SIZES.length - 1, now + by))] })
}

const night = matchMedia('(prefers-color-scheme: dark)')
const systemDark = signal(night.matches)
night.addEventListener('change', (e) => (systemDark.value = e.matches))
export const theme = computed(() => (settings.value.theme === 'system' ? (systemDark.value ? 'dark' : 'light') : settings.value.theme))

effect(() => {
  const s = settings.value
  try {
    if (!warm) localStorage.setItem(KEY, JSON.stringify(s))
  } catch { /* private mode: settings last for this session */ }
  const root = document.documentElement
  root.dataset.theme = theme.value
  root.lang = s.language
  root.dir = s.language === 'fa' ? 'rtl' : 'ltr'
  root.dataset.reading = s.readingFont
  root.dataset.width = s.width
  root.style.setProperty('--size', `${s.size}px`)
})
