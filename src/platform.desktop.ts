import { convertFileSrc, invoke } from '@tauri-apps/api/core'
import { listen } from '@tauri-apps/api/event'
import { getCurrentWebview } from '@tauri-apps/api/webview'
import { getCurrentWindow } from '@tauri-apps/api/window'
import * as dialog from '@tauri-apps/plugin-dialog'
import * as opener from '@tauri-apps/plugin-opener'
import { Conflict, isImage, resolvePath, type Boot, type FileData, type Platform, type Written } from './platform'

/** Tells the app the page is drawn; used by the installer's warm-up and by start-up timing. */
export const reportReady = () => invoke('ready', { opened: performance.timeOrigin, drawn: performance.timeOrigin + performance.now() })

export function desktop(): Platform {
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
    fonts: () => invoke('fonts'),
    backdrop: (material, scheme) => invoke('backdrop', { material, scheme }),
    window: {
      minimize: () => void getCurrentWindow().minimize(),
      maximize: () => void getCurrentWindow().toggleMaximize(),
      close: () => void getCurrentWindow().close(),
      snap: () => void invoke('snap_layouts'),
      watch(change) {
        const look = () => void getCurrentWindow().isMaximized().then(change, () => {})
        look()
        addEventListener('resize', look)
        return () => removeEventListener('resize', look)
      },
    },
  }
}
