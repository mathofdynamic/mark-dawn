/** Everything that touches the computer goes through here, so the UI also runs in a plain browser for review. */
export interface FileData { path: string; name: string; text: string; encoding: string; eol: string; stamp: string }
export interface Entry { path: string; name: string; dir: boolean }
export interface SavedTab { path: string | null; name: string; draft: string | null; stamp: string; encoding: string; eol: string; mode: string; line: number; dir: string }
export interface Session { tabs: SavedTab[]; active: number; folder: string | null; recent: string[] }
export interface Boot { session: Session | null; files: FileData[] }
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

async function desktop(): Promise<Platform> {
  const [{ invoke, convertFileSrc }, { listen }, { getCurrentWebview }, { getCurrentWindow }, dialog, opener] = await Promise.all([
    import('@tauri-apps/api/core'), import('@tauri-apps/api/event'), import('@tauri-apps/api/webview'),
    import('@tauri-apps/api/window'), import('@tauri-apps/plugin-dialog'), import('@tauri-apps/plugin-opener'),
  ])
  const filters = [{ name: 'Markdown', extensions: ['md', 'markdown', 'mdown', 'mkd', 'txt'] }, { name: '*', extensions: ['*'] }]
  const read = (path: string) => invoke<FileData>('read_file', { path })
  return {
    desktop: true,
    boot: async () => (window as unknown as { __BOOT__?: Boot }).__BOOT__ ?? { session: null, files: [] },
    saveSession: (session) => invoke('save_session', { session }),
    read,
    write: (path, text, encoding, eol, stamp) =>
      invoke<Written>('write_file', { path, text, encoding, eol, stamp }).catch((e) => {
        throw String(e).includes('conflict') ? new Conflict() : new Error(String(e))
      }),
    stamp: (path) => invoke('file_stamp', { path }),
    changed: (path) => invoke('file_changed', { path }),
    addImage: (docPath, image) =>
      'path' in image
        ? invoke('import_image', { document: docPath, source: image.path })
        : invoke('save_image', image.data, { headers: { document: encodeURIComponent(docPath), name: encodeURIComponent(image.name) } }),
    list: (path) => invoke('list_folder', { path }),
    pickFile: async () => Promise.all(((await dialog.open({ multiple: true, filters })) ?? []).map(read)),
    pickFolder: () => dialog.open({ directory: true }) as Promise<string | null>,
    pickSave: (name, kind) => dialog.save({ defaultPath: name, filters: kind === 'html' ? [{ name: 'HTML', extensions: ['html'] }] : filters }),
    openExternal: (url) => (/^(https?|mailto):/i.test(url) ? opener.openUrl(url) : opener.revealItemInDir(url)),
    imageUrl: (src, doc) => (/^(https?:|data:)/i.test(src) ? src : convertFileSrc(resolvePath(src, doc))),
    onOpen(open, hover, image) {
      // Windows can activate the window without giving the page the keyboard; shortcuts must work without a click.
      const grab = async () => {
        if (!document.hasFocus() && (await getCurrentWindow().isFocused())) await getCurrentWebview().setFocus()
      }
      void grab().catch(() => {})
      void getCurrentWindow().onFocusChanged(({ payload }) => { if (payload) void grab().catch(() => {}) })
      listen<FileData[]>('open-files', (e) => e.payload.forEach(open))
      getCurrentWebview().onDragDropEvent(async ({ payload }) => {
        hover(payload.type === 'enter' || payload.type === 'over')
        if (payload.type === 'drop') for (const path of payload.paths) isImage(path) ? image({ path }) : await read(path).then(open, () => {})
      })
    },
    setTitle: (title) => void getCurrentWindow().setTitle(title),
    fullscreen: (on) => getCurrentWindow().setFullscreen(on),
  }
}

async function browser(): Promise<Platform> {
  const samples = import.meta.glob('./samples/**/*.md', { query: '?raw', import: 'default' }) as Record<string, () => Promise<string>>
  const root = '/Samples'
  const key = (path: string) => path.replace(root, './samples')
  const disk = new Map<string, string>()
  const pictures = new Map<string, string>()
  const stampOf = (text: string) => `${text.length}:${[...text].reduce((h, c) => (h * 31 + c.codePointAt(0)!) | 0, 7)}`
  const load = async (path: string) => {
    if (!disk.has(path)) {
      const get = samples[key(path)]
      if (!get) throw new Error('not found')
      disk.set(path, (await get()).replace(/\r\n/g, '\n'))
    }
    return disk.get(path)!
  }
  const wrap = (path: string, text: string): FileData => ({ path, name: baseName(path), text, encoding: 'UTF-8', eol: '\n', stamp: stampOf(text) })
  const read = async (path: string) => wrap(path, await load(path))
  const fromBlob = async (file: File) => {
    const path = `/${file.name}`
    disk.set(path, (await file.text()).replace(/\r\n/g, '\n'))
    return read(path)
  }
  const download = (name: string, text: string) => {
    const a = Object.assign(document.createElement('a'), { href: URL.createObjectURL(new Blob([text])), download: name })
    a.click()
    setTimeout(() => URL.revokeObjectURL(a.href), 5000)
  }
  return {
    desktop: false,
    boot: async () => {
      const wanted = new URLSearchParams(location.search).get('open')
      let session: Session | null = null
      try { session = JSON.parse(localStorage.getItem('mark-dawn:session') ?? 'null') } catch { /* start fresh */ }
      return { session: wanted === null ? session : null, files: wanted ? await Promise.all(wanted.split(',').map((n) => read(`${root}/${n}`))) : [] }
    },
    saveSession: async (s) => localStorage.setItem('mark-dawn:session', JSON.stringify(s)),
    read,
    async write(path, text, _encoding, _eol, stamp) {
      if (stamp !== null && disk.has(path) && stampOf(disk.get(path)!) !== stamp) throw new Conflict()
      disk.set(path, text)
      if (!path.startsWith(root)) download(baseName(path), text)
      return { stamp: stampOf(text), encoding: 'UTF-8' }
    },
    stamp: async (path) => load(path).then(stampOf, () => null),
    changed: async (path) => load(path).then(stampOf, () => null),
    async addImage(_doc, image) {
      if (!('data' in image)) throw new Error('unsupported')
      const path = `images/${image.name}`
      pictures.set(path, URL.createObjectURL(new Blob([image.data as BlobPart], { type: image.name.endsWith('.svg') ? 'image/svg+xml' : undefined })))
      return path
    },
    async list(path) {
      const under = Object.keys(samples).map((k) => k.replace('./samples', root)).filter((p) => p.startsWith(`${path}/`))
      const seen = new Map<string, Entry>()
      for (const p of under) {
        const [name, ...rest] = p.slice(path.length + 1).split('/')
        seen.set(name, { path: `${path}/${name}`, name, dir: rest.length > 0 })
      }
      return [...seen.values()].sort((a, b) => +b.dir - +a.dir || a.name.localeCompare(b.name))
    },
    pickFile: () => new Promise((done) => {
      const input = Object.assign(document.createElement('input'), { type: 'file', multiple: true, accept: '.md,.markdown,.txt' })
      input.onchange = async () => done(await Promise.all([...(input.files ?? [])].map(fromBlob)))
      input.oncancel = () => done([])
      input.click()
    }),
    pickFolder: async () => root,
    pickSave: async (name) => `/${name}`,
    openExternal: async (url) => { if (/^(https?|mailto):/i.test(url)) window.open(url, '_blank', 'noopener') },
    imageUrl: (src) => pictures.get(src) ?? src,
    onOpen(open, hover, image) {
      let depth = 0
      addEventListener('dragenter', () => hover(++depth > 0))
      addEventListener('dragleave', () => hover(--depth > 0))
      addEventListener('dragover', (e) => e.preventDefault())
      addEventListener('drop', async (e) => {
        e.preventDefault()
        hover((depth = 0) > 0)
        for (const file of e.dataTransfer?.files ?? []) isImage(file.name) ? image({ name: file.name, data: new Uint8Array(await file.arrayBuffer()) }) : open(await fromBlob(file))
      })
    },
    setTitle: (title) => void (document.title = title),
    async fullscreen(on) {
      if (on) await document.documentElement.requestFullscreen?.()
      else if (document.fullscreenElement) await document.exitFullscreen()
    },
  }
}

export let platform: Platform
export const start = async () => (platform = await ('__TAURI_INTERNALS__' in window ? desktop() : browser()))
