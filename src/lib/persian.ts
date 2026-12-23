/** Tidies Persian prose. Code, links, addresses and tags are never touched. */
export type Rule = 'letters' | 'spaces' | 'marks' | 'digits'
export interface Fix { line: number; from: number; before: string; after: string }

const FA = '\\u0621-\\u063A\\u0641-\\u064A\\u0671-\\u06D3\\u06D5\\u0654'
const ZWNJ = '\u200c'
const RULES: Record<Rule, [RegExp, string | ((...m: string[]) => string)][]> = {
  letters: [[/[يى]/g, 'ی'], [/ك/g, 'ک'], [/[٤٥٦]/g, (d) => '۴۵۶'['٤٥٦'.indexOf(d)]], [/[٠-٣٧-٩]/g, (d) => '۰۱۲۳۴۵۶۷۸۹'['٠١٢٣٤٥٦٧٨٩'.indexOf(d)]]],
  spaces: [
    [new RegExp(`(^|[^${FA}${ZWNJ}])(ن?می) +(?=[${FA}]{2})`, 'g'), `$1$2${ZWNJ}`],
    [new RegExp(`([${FA}]) +(ها|های|هایی|هایم|هایت|هایش|هایمان|هایشان|ترین)(?![${FA}${ZWNJ}])`, 'g'), `$1${ZWNJ}$2`],
    [new RegExp(`(ه) +(ام|ای|اند|ایم|اید)(?![${FA}${ZWNJ}])`, 'g'), `$1${ZWNJ}$2`],
    [new RegExp(`${ZWNJ}{2,}`, 'g'), ZWNJ],
    [new RegExp(`${ZWNJ}(?= )|(?<= )${ZWNJ}`, 'g'), ''],
  ],
  marks: [
    [new RegExp(`(?<=[${FA}»)۰-۹]) *,(?=\\s|$|[${FA}])`, 'g'), '،'],
    [new RegExp(`(?<=[${FA}»)۰-۹]) *;(?=\\s|$|[${FA}])`, 'g'), '؛'],
    [new RegExp(`(?<=[${FA}»)۰-۹]) *\\?`, 'g'), '؟'],
    [new RegExp(`(?<=[${FA}»)۰-۹]) +(?=[،؛؟!:.](?:\\s|$))`, 'g'), ''],
    [new RegExp(`([،؛؟])(?=[${FA}])`, 'g'), '$1 '],
  ],
  // A number belongs to the Persian text only when Persian words surround it, not in "Node 22".
  digits: [[new RegExp(`(?<=(?:^|[${FA}،:(]) *)\\d+(?:[./]\\d+)*(?= *(?:$|[${FA}،؛؟.!:)٪%]))`, 'g'), (n) => n.replace(/\d/g, (d) => '۰۱۲۳۴۵۶۷۸۹'[+d])]],
}
const PROTECTED = /(`+)[^`]*?\1|\]\([^)]*\)|\]:\s*\S+|<[^>]*>|(?:https?:\/\/|www\.)\S+|[\w.+-]+@[\w-]+\.\w+|!\[|^\s*(?:[-+*]|\d{1,9}[.)])\s+(?:\[[ xX]\]\s+)?|^\s*#{1,6}\s+/g

function tidy(line: string, rules: Rule[]): string {
  // Protected parts step aside as private-use characters that no rule matches.
  const kept: string[] = []
  let text = line.replace(PROTECTED, (part) => String.fromCharCode(0xe000 + kept.push(part) - 1))
  if (kept.length > 6000) return line
  for (const rule of rules) for (const [find, put] of RULES[rule]) text = text.replace(find, put as string)
  return text.replace(/[\ue000-\uf8ff]/g, (c) => kept[c.charCodeAt(0) - 0xe000] ?? c)
}

export function findFixes(source: string, rules: Rule[]): Fix[] {
  const out: Fix[] = []
  let fence: string | null = null
  let from = 0
  source.split('\n').forEach((text, line) => {
    const mark = /^\s{0,3}(`{3,}|~{3,})/.exec(text)?.[1]
    if (fence ? mark?.startsWith(fence) : mark) fence = fence ? null : mark!
    else if (!fence && /[\u0600-\u06FF]/.test(text)) {
      const after = tidy(text, rules)
      if (after !== text) out.push({ line, from, before: text, after })
    }
    from += text.length + 1
  })
  return out
}

/** Word-by-word comparison for the preview: [text, changed]. */
export function compare(before: string, after: string): { before: [string, boolean][]; after: [string, boolean][] } {
  const a = before.split(/(?= )/)
  const b = after.split(/(?= )/)
  if (a.length * b.length > 40_000) return { before: [[before, false]], after: [[after, false]] }
  const long = Array.from({ length: a.length + 1 }, () => new Uint16Array(b.length + 1))
  for (let i = a.length - 1; i >= 0; i--)
    for (let j = b.length - 1; j >= 0; j--) long[i][j] = a[i] === b[j] ? long[i + 1][j + 1] + 1 : Math.max(long[i + 1][j], long[i][j + 1])
  const left: [string, boolean][] = []
  const right: [string, boolean][] = []
  let i = 0
  let j = 0
  while (i < a.length || j < b.length) {
    if (i < a.length && j < b.length && a[i] === b[j]) { left.push([a[i++], false]); right.push([b[j++], false]) }
    else if (j >= b.length || (i < a.length && long[i + 1][j] >= long[i][j + 1])) left.push([a[i++], true])
    else right.push([b[j++], true])
  }
  return { before: left, after: right }
}
