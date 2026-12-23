import { baseName, Conflict, isImage, type Entry, type FileData, type Platform, type Session } from './platform'

export function browser(): Platform {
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
    fonts: async () => ['Arial', 'Georgia', 'Tahoma', 'Times New Roman', 'Verdana'],
    // The browser has no Mica; app.css paints a stand-in so the look can be judged.
    backdrop: async () => void (document.documentElement.dataset.preview = 'on'),
    async fullscreen(on) {
      if (on) await document.documentElement.requestFullscreen?.()
      else if (document.fullscreenElement) await document.exitFullscreen()
    },
  }
}
