import { jump, openPath, rendered, type Doc } from './state'
import { platform, resolvePath } from './platform'

/** Follows a link from a document: heading, Markdown file, web page or other file. */
export function openLink(href: string, doc: Doc, findId?: (id: string) => Element | null) {
  if (href.startsWith('#')) {
    let id = href.slice(1)
    try { id = decodeURIComponent(id) } catch { /* already plain */ }
    const heading = rendered.peek().headings.find((h) => h.id === id.toLowerCase())
    if (heading) jump.value = { line: heading.line }
    else findId?.(id)?.scrollIntoView({ block: 'center' })
  } else if (/^[a-z][a-z+.-]+:/i.test(href) && !/^file:/i.test(href)) void platform.openExternal(href)
  else {
    const path = resolvePath(href.replace(/[#?].*$/, ''), doc.path.peek())
    if (/\.(md|markdown|mdown|mkd|txt)$/i.test(path)) void openPath(path)
    else void platform.openExternal(path)
  }
}
