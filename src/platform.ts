import { desktop } from './platform.desktop'

/** Everything that touches the computer goes through here, so the UI also runs in a plain browser for review. */
export interface FileData { path: string; name: string; text: string; encoding: string; eol: string; stamp: string }
export interface Entry { path: string; name: string; dir: boolean }
export interface SavedTab { path: string | null; name: string; draft: string | null; stamp: string; encoding: string; eol: string; mode: string; line: number; dir: string }
export interface Session { tabs: SavedTab[]; active: number; folder: string | null; recent: string[]; theme: string; material: string }
export interface Boot {
  session: Session | null
  files: FileData[]
  /** Files of the reopened tabs, sent along so nothing has to be asked for before drawing. */
  disk?: Record<string, FileData>
  /** Settings of mark-dawn 2.x, sent on the first start after updating from it. */
  previous?: { language: string; theme: string | null; auto_theme: boolean; dark: boolean; recent_files: string[] } | null
  warm?: boolean
  timing?: boolean
}
export interface Written { stamp: string; encoding: string }
export class Conflict extends Error {}

export interface Platform {
  desktop: boolean
  boot(): Promise<Boot>
  saveSession(session: Session): Promise<void>
  read(path: string): Promise<FileData>
  /** Fails with Conflict when the file no longer matches `stamp`. */
  write(path: string, text: string, encoding: string, eol: string, stamp: string | null): Promise<Written>
  stamp(path: string): Promise<string | null>
  /** Cheap change marker (time and size), safe to ask for every second. */
  changed(path: string): Promise<string | null>
  /** Stores a picture in "images" beside the document and returns the path to write in the text. */
  addImage(docPath: string, image: { name: string; data: Uint8Array } | { path: string }): Promise<string>
  list(path: string): Promise<Entry[]>
  pickFile(): Promise<FileData[]>
  pickFolder(): Promise<string | null>
  pickSave(name: string, kind: 'md' | 'html'): Promise<string | null>
  openExternal(url: string): Promise<void>
  imageUrl(src: string, docPath: string | null): string
  onOpen(open: (file: FileData) => void, hover: (over: boolean) => void, image: (image: { name: string; data: Uint8Array } | { path: string }) => void): void
  setTitle(title: string): void
  fullscreen(on: boolean): Promise<void>
  /** Families installed on this computer. */
  fonts(): Promise<string[]>
  /** Puts the chosen system backdrop behind the window; `scheme` null follows Windows. */
  backdrop(material: string, scheme: 'light' | 'dark' | null): Promise<void>
  /** Present when the app draws its own title bar buttons. */
  window?: { minimize(): void; maximize(): void; close(): void; snap(): void; watch(change: (maximized: boolean) => void): () => void }
}

export const isImage = (name: string) => /\.(png|jpe?g|gif|webp|svg|avif|bmp)$/i.test(name)
const absolute = (p: string) => /^([a-zA-Z]:[\\/]|[\\/])/.test(p)
export const baseName = (p: string) => p.split(/[\\/]/).pop() || p
export const dirName = (p: string) => p.replace(/[\\/][^\\/]*$/, '')
export function resolvePath(target: string, docPath: string | null): string {
  let path = target
  try { path = decodeURIComponent(target) } catch { /* a literal % in a file name */ }
  path = path.replace(/^file:\/{2,3}(?=[a-zA-Z]:)/, '').replace(/^file:\/\//, '')
  if (absolute(path) || !docPath) return path
  const sep = docPath.includes('\\') ? '\\' : '/'
  const parts = dirName(docPath).split(/[\\/]/)
  for (const part of path.split(/[\\/]/)) {
    if (part === '..') parts.pop()
    else if (part !== '.') parts.push(part)
  }
  return parts.join(sep)
}

export let platform: Platform
declare const __DESKTOP__: boolean
/** The desktop half is part of the first file, so starting needs no further loading. */
export const start = async () => (platform = __DESKTOP__ ? desktop() : (await import('./platform.web')).browser())
