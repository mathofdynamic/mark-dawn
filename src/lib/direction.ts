/** Text direction for mixed Persian/English documents. Shared by the reader and the editor. */
export type Dir = 'rtl' | 'ltr'
export type DirMode = 'auto' | Dir

const RTL = /[\u0590-\u08FF\uFB1D-\uFDFF\uFE70-\uFEFF]/
const WORD = /[\p{L}\p{M}\u200c]+/gu

/** Code, URLs, link targets and tags are always Latin, so they must not vote. */
function prose(text: string): string {
  return text
    .replace(/^(\s*(?:[-+*>]|\d+[.)])\s+)*\[[ xX]\]\s/, ' ')
    .replace(/`+[^`]*`+/g, ' ')
    .replace(/\]\([^)]*\)/g, '] ')
    .replace(/(?:https?:\/\/|www\.)\S+/g, ' ')
    .replace(/<[^>]*>/g, ' ')
}

/**
 * Browsers pick direction from the first strong letter, which puts
 * «Markdown یک زبان ساده است» the wrong way round. Words vote instead, and a
 * sentence that opens in Persian needs less of a majority.
 * Returns null when there are no letters at all.
 */
export function detectDir(text: string): Dir | null {
  let rtl = 0
  let ltr = 0
  let first: Dir | null = null
  for (const [word] of prose(text).matchAll(WORD)) {
    const dir: Dir = RTL.test(word) ? 'rtl' : 'ltr'
    first ??= dir
    if (dir === 'rtl') rtl++
    else ltr++
  }
  if (!first) return null
  const share = rtl / (rtl + ltr)
  return share >= (first === 'rtl' ? 0.3 : 0.5) ? 'rtl' : 'ltr'
}

const memory = new Map<string, Dir | null>()
export function remembered(line: string): Dir | null {
  let dir = memory.get(line)
  if (dir === undefined) {
    dir = detectDir(line)
    if (memory.size > 50_000) memory.clear()
    memory.set(line, dir)
  }
  return dir
}

/**
 * Direction for each source line. Blank and symbol-only lines follow the line
 * above so the caret does not jump sides; fenced code always stays LTR.
 */
export function lineDirs(lines: Iterable<string>): Dir[] {
  return listSides([...lines])
}

const ITEM = /^\s*(?:[-+*]|\d{1,9}[.)])\s+(?:\[[ xX]\]\s+)?/
/** Where the text of a list item starts, or 0 when the line is not one. */
export const itemStart = (line: string) => ITEM.exec(line)?.[0].length ?? 0
/** Items stay on one side, chosen by the list as a whole, as they do in the reading view. */
function listSides(lines: string[]): Dir[] {
  const out = ownDirs(lines)
  for (let i = 0; i < lines.length; i++) {
    if (!ITEM.test(lines[i])) continue
    let end = i
    while (end + 1 < lines.length && ITEM.test(lines[end + 1])) end++
    if (end > i && out.slice(i, end + 1).some((d) => d !== out[i])) {
      const side = detectDir(lines.slice(i, end + 1).map((l) => prose(l.replace(ITEM, ''))).join(' ')) ?? out[i]
      out.fill(side, i, end + 1)
      for (let next = end + 1; next < lines.length && !lines[next].trim(); next++) out[next] = side
    }
    i = end
  }
  return out
}

function ownDirs(lines: Iterable<string>): Dir[] {
  const out: Dir[] = []
  let fence: string | null = null
  let previous: Dir = 'ltr'
  for (const line of lines) {
    const mark = /^\s{0,3}(`{3,}|~{3,})/.exec(line)?.[1]
    if (fence) {
      if (mark && mark[0] === fence[0] && mark.length >= fence.length) fence = null
      out.push('ltr')
      continue
    }
    if (mark) {
      fence = mark
      out.push('ltr')
      continue
    }
    previous = remembered(line) ?? previous
    out.push(previous)
  }
  return out
}
