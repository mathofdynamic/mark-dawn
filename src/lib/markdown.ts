import MarkdownIt from 'markdown-it'
import footnote from 'markdown-it-footnote'
import DOMPurify from 'dompurify'
import { detectDir, type Dir, type DirMode } from './direction'

type Token = ReturnType<InstanceType<typeof MarkdownIt>['parse']>[number]
type Env = Record<string, unknown>

export interface Block {
  /** Unsanitised: call clean() before use. Position-independent, so unchanged blocks can keep their DOM nodes. */
  html: string
  /** Zero-based source line where the block starts. */
  line: number
}
export interface Heading {
  level: number
  text: string
  line: number
  id: string
  dir: Dir
}
export interface Rendered {
  blocks: Block[]
  headings: Heading[]
}

// Raw HTML that READMEs really use. Anything else, such as <Button> written in
// prose, is shown literally instead of becoming a live element.
const TAGS = new Set(
  ('a abbr b br caption center code dd del details div dl dt em figcaption figure h1 h2 h3 h4 h5 h6 hr i img ins kbd li ' +
    'mark ol p picture pre q s samp small source span strong sub summary sup table tbody td tfoot th thead tr u ul blockquote').split(' '),
)
const knownTag = (html: string) => {
  const tag = /^\s*<\/?\s*([a-zA-Z][\w-]*)/.exec(html)?.[1]
  return html.trimStart().startsWith('<!--') || (!!tag && TAGS.has(tag))
}

const md = new MarkdownIt({ html: true, linkify: true, breaks: false }).use(footnote)
md.linkify.set({ fuzzyLink: false, fuzzyEmail: false })
const esc = md.utils.escapeHtml

md.renderer.rules.html_block = md.renderer.rules.html_inline = (tokens, i) => {
  const raw = tokens[i].content
  return knownTag(raw) ? raw : esc(raw)
}
md.renderer.rules.fence = (tokens, i, _o, _e, self) => {
  const token = tokens[i]
  const lang = token.info.trim().split(/\s+/)[0] ?? ''
  token.attrSet('class', 'code')
  token.attrSet('data-lang', lang)
  return `<pre${self.renderAttrs(token)} dir="ltr"><code>${esc(token.content)}</code></pre>\n`
}
md.renderer.rules.code_block = (tokens, i, _o, _e, self) =>
  `<pre class="code"${self.renderAttrs(tokens[i])} dir="ltr"><code>${esc(tokens[i].content)}</code></pre>\n`
md.renderer.rules.table_open = (tokens, i, _o, _e, self) =>
  `<div class="table"${self.renderAttrs(tokens[i])}><table>`
md.renderer.rules.table_close = () => '</table></div>\n'
// Footnotes carry their own numbering; the default "[1]" adds bracket noise that bidi mirrors.
md.renderer.rules.footnote_caption = (tokens, i) => {
  const { id, subId } = tokens[i].meta as { id: number; subId: number }
  return `${id + 1}${subId > 0 ? `:${subId}` : ''}`
}

const plain = (token: Token): string =>
  (token.children ?? []).map((c) => (c.type === 'softbreak' || c.type === 'hardbreak' ? ' ' : c.type === 'html_inline' ? '' : c.content)).join('')
const voting = (token: Token): string =>
  (token.children ?? []).map((c) => (c.type === 'code_inline' || c.type === 'html_inline' || c.markup === 'linkify' ? ' ' : c.content || ' ')).join('')

/** GitHub-style anchors that keep Persian letters. */
export function slugger() {
  const seen = new Map<string, number>()
  return (text: string) => {
    const base = text.trim().toLowerCase().replace(/[^\p{L}\p{M}\p{N}\u200c_ -]/gu, '').replace(/ /g, '-')
    const n = seen.get(base) ?? 0
    seen.set(base, n + 1)
    return n ? `${base}-${n}` : base
  }
}

function closing(tokens: Token[], open: number): number {
  let depth = 0
  for (let i = open; i < tokens.length; i++) {
    depth += tokens[i].nesting
    if (depth === 0) return i
  }
  return tokens.length - 1
}

const CONTAINERS = new Set(['bullet_list_open', 'ordered_list_open', 'blockquote_open', 'table_open'])

function decorate(tokens: Token[], base: number, mode: DirMode) {
  const stack: { dir: Dir; type: string }[] = []
  for (let i = 0; i < tokens.length; i++) {
    const token = tokens[i]
    if (token.map && token.nesting >= 0 && token.type !== 'inline') token.attrSet('data-l', String(token.map[0] - base))

    if (CONTAINERS.has(token.type)) {
      const end = closing(tokens, i)
      const text = tokens.slice(i, end).filter((t) => t.type === 'inline').map(voting).join(' ')
      const outer = stack.at(-1)?.dir ?? 'ltr'
      const dir = mode === 'auto' ? (detectDir(text) ?? outer) : mode
      token.attrSet('dir', dir)
      stack.push({ dir, type: token.type.replace('_open', '_close') })
      continue
    }
    if (stack.length && token.type === stack.at(-1)!.type) {
      stack.pop()
      continue
    }
    if (token.type !== 'inline') continue

    const open = tokens[i - 1]
    const outer = stack.at(-1)?.dir
    const dir = mode === 'auto' ? (detectDir(voting(token)) ?? outer ?? 'ltr') : mode

    // Task list items: "[ ] " becomes a checkbox that remembers its source line.
    if (tokens[i - 2]?.type === 'list_item_open' && token.children?.[0]?.type === 'text') {
      const first = token.children[0]
      const task = /^\[([ xX])\](?:\s+|$)/.exec(first.content)
      if (task) {
        first.content = first.content.slice(task[0].length)
        tokens[i - 2].attrJoin('class', 'task')
        const box = new (token.constructor as new (t: string, tag: string, n: 0) => Token)('html_inline', '', 0)
        const checked = task[1] !== ' ' ? ' checked' : ''
        box.content = `<input type="checkbox"${checked} data-task="${token.map![0] - base}">`
        box.type = 'task_box'
        token.children.unshift(box)
      }
    }

    if (open.type === 'td_open' || open.type === 'th_open') open.attrSet('dir', dir)
    else if (!open.hidden) open.attrSet('dir', dir)
    else if (outer && dir !== outer) token.meta = { ...token.meta, own: dir }
  }
}
md.renderer.rules.task_box = (tokens, i) => tokens[i].content

// An item written in the other language keeps the list's side but reads in its own direction.
const inline = md.renderer.renderInline.bind(md.renderer)
const renderTokens = (tokens: Token[], env: Env): string => {
  let html = ''
  tokens.forEach((token, i) => {
    if (token.type === 'inline') {
      const body = inline(token.children ?? [], md.options, env)
      html += token.meta?.own ? `<span class="own" dir="${token.meta.own}">${body}</span>` : body
    } else {
      const rule = md.renderer.rules[token.type]
      html += rule ? rule(tokens, i, md.options, env, md.renderer) : md.renderer.renderToken(tokens, i, md.options)
    }
  })
  return html
}

const cache = new Map<string, string>()
/** Every block must pass through here before it becomes DOM or leaves the app. */
export function clean(html: string): string {
  let safe = cache.get(html)
  if (safe === undefined) {
    safe = DOMPurify.sanitize(html, {
      ADD_ATTR: ['data-l', 'data-lang', 'data-task', 'dir', 'target'],
      FORBID_TAGS: ['style', 'form', 'button', 'textarea', 'select', 'iframe', 'object', 'embed'],
      FORBID_ATTR: ['style', 'autoplay'],
    })
    if (cache.size > 4000) cache.clear()
    cache.set(html, safe)
  }
  return safe
}

const FRONT = /^---[ \t]*\n([\s\S]*?)\n(?:---|\.\.\.)[ \t]*(?:\n|$)/

export function render(source: string, mode: DirMode = 'auto'): Rendered {
  const env: Env = {}
  const blocks: Block[] = []
  const headings: Heading[] = []
  const slug = slugger()

  const front = FRONT.exec(source)
  if (front && /^[\w-]+\s*:/m.test(front[1])) {
    blocks.push({ line: 0, html: `<pre class="front" data-l="0" dir="ltr">${esc(front[1])}</pre>` })
    // Blank the lines instead of removing them, so line numbers still match.
    source = front[0].replace(/[^\n]/g, '') + source.slice(front[0].length)
  }

  const tokens = md.parse(source, env)
  let last = 0
  for (let i = 0; i < tokens.length; ) {
    const end = closing(tokens, i)
    const group = tokens.slice(i, end + 1)
    const line = group[0].map?.[0] ?? last
    last = line
    decorate(group, line, mode)
    if (group[0].type === 'heading_open') {
      const text = plain(group[1])
      const id = slug(text)
      headings.push({ level: Number(group[0].tag[1]), text, line, id, dir: (group[0].attrGet('dir') as Dir) ?? 'ltr' })
    }
    blocks.push({ line, html: renderTokens(group, env) })
    i = end + 1
  }
  return { blocks, headings }
}

/** Flip "[ ]" and "[x]" on one source line. Returns the character to replace, or null. */
export function taskEdit(source: string, line: number): { at: number; insert: string } | null {
  let start = 0
  for (let n = 0; n < line; n++) {
    start = source.indexOf('\n', start) + 1
    if (!start) return null
  }
  const end = source.indexOf('\n', start)
  const text = source.slice(start, end < 0 ? undefined : end)
  const found = /^[\s>]*(?:(?:[-+*]|\d{1,9}[.)])\s+)+\[([ xX])\]/.exec(text)
  if (!found) return null
  return { at: start + found[0].length - 2, insert: found[1] === ' ' ? 'x' : ' ' }
}

export function countWords(text: string): number {
  return text.replace(/^([\s>]*(?:[-+*]|\d+[.)])\s+)\[[xX]\]/gm, '$1').match(/[\p{L}\p{N}][\p{L}\p{M}\p{N}\u200c'’_-]*/gu)?.length ?? 0
}
