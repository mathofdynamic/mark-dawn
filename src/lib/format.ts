import { EditorSelection, type ChangeSpec, type EditorState, type TransactionSpec } from '@codemirror/state'

export type LineKind = 'bullet' | 'number' | 'task' | 'quote' | 'h1' | 'h2' | 'h3' | 'h4' | 'h5' | 'h6'

const spec = (extra: TransactionSpec): TransactionSpec => ({ userEvent: 'input.format', scrollIntoView: true, ...extra })

/** How many marker characters touch the selection edge, so * and ** are told apart. */
const run = (text: string, char: string, fromEnd: boolean) => {
  let n = 0
  while (n < text.length && text[fromEnd ? text.length - 1 - n : n] === char) n++
  return n
}
const has = (count: number, marker: string) =>
  marker === '*' ? count === 1 || count === 3 : marker === '**' ? count >= 2 : count >= marker.length

/** Bold, italic, strike and code. Pressing twice undoes it; no selection means the current word. */
export function toggleWrap(state: EditorState, marker: string): TransactionSpec {
  const size = marker.length
  return spec(
    state.changeByRange((range) => {
      let { from, to } = range
      const caret = range.empty
      if (caret) {
        const word = state.wordAt(from)
        if (word) ({ from, to } = word)
      }
      // Keep spaces outside the markers; "** text **" is not bold in Markdown.
      const raw = state.sliceDoc(from, to)
      if (raw.trim()) {
        from += raw.length - raw.trimStart().length
        to -= raw.length - raw.trimEnd().length
      }
      const text = state.sliceDoc(from, to)
      const char = marker[0]
      const before = run(state.sliceDoc(Math.max(0, from - 3), from), char, true)
      const after = run(state.sliceDoc(to, to + 3), char, false)

      if (has(before, marker) && has(after, marker)) {
        return {
          changes: [{ from: from - size, to: from }, { from: to, to: to + size }],
          range: caret ? EditorSelection.cursor(range.from - size) : EditorSelection.range(from - size, to - size),
        }
      }
      if (text.length > size * 2 && has(run(text, char, false), marker) && has(run(text, char, true), marker)) {
        return {
          changes: [{ from, to: from + size }, { from: to - size, to }],
          range: EditorSelection.range(from, to - size * 2),
        }
      }
      return {
        changes: [{ from, insert: marker }, { from: to, insert: marker }],
        range: caret ? EditorSelection.cursor(range.from + size) : EditorSelection.range(from + size, to + size),
      }
    }),
  )
}

const PREFIX = /^(\s*)((?:[-+*]|\d{1,9}[.)])\s+\[[ xX]\]\s+|(?:[-+*]|\d{1,9}[.)])\s+|>\s?|#{1,6}\s+)?/
const kindOf = (mark: string | undefined): LineKind | null =>
  !mark ? null
  : /\[/.test(mark) ? 'task'
  : mark[0] === '>' ? 'quote'
  : mark[0] === '#' ? (`h${mark.trim().length}` as LineKind)
  : /\d/.test(mark) ? 'number' : 'bullet'
const markFor = (kind: LineKind, n: number) =>
  kind === 'bullet' ? '- ' : kind === 'number' ? `${n}. ` : kind === 'task' ? '- [ ] ' : kind === 'quote' ? '> ' : '#'.repeat(+kind[1]) + ' '

/** Headings, lists and quotes over every selected line. Switches kind, or removes it if already set. */
export function toggleLines(state: EditorState, kind: LineKind): TransactionSpec {
  const lines = new Map<number, string>()
  for (const { from, to } of state.selection.ranges) {
    for (let pos = from; ; ) {
      const line = state.doc.lineAt(pos)
      if (line.text.trim() || from === to) lines.set(line.from, line.text)
      if (line.to >= to) break
      pos = line.to + 1
    }
  }
  const parsed = [...lines].map(([from, text]) => ({ from, m: PREFIX.exec(text)! }))
  const off = parsed.every(({ m }) => kindOf(m[2]) === kind)
  let n = 1
  const changes: ChangeSpec[] = parsed.map(({ from, m }) => {
    const at = from + m[1].length
    return { from: at, to: at + (m[2]?.length ?? 0), insert: off ? '' : markFor(kind, n++) }
  })
  const set = state.changes(changes)
  return spec({ changes: set, selection: state.selection.map(set, 1) })
}

export function insertLink(state: EditorState, image = false): TransactionSpec {
  const { from, to } = state.selection.main
  const text = state.sliceDoc(from, to)
  const url = /^(https?:\/\/|www\.)\S+$/.test(text)
  const bang = image ? '!' : ''
  const insert = url ? `${bang}[](${text})` : `${bang}[${text}](https://)`
  const at = from + bang.length + 1
  const link = at + text.length + 2
  return spec({
    changes: { from, to, insert },
    selection: url || !text ? { anchor: at } : { anchor: link, head: link + 8 },
  })
}

/** Inserts a block on its own, with exactly one blank line around it. */
export function insertBlock(state: EditorState, block: string, select?: [number, number]): TransactionSpec {
  const { from, to } = state.selection.main
  const before = state.sliceDoc(Math.max(0, from - 2), from)
  const after = state.sliceDoc(to, to + 2)
  const lead = from === 0 || before === '\n\n' ? '' : before.endsWith('\n') ? '\n' : '\n\n'
  const trail = after === '\n\n' ? '' : after.startsWith('\n') || !after ? '\n' : '\n\n'
  const start = from + lead.length
  return spec({
    changes: { from, to, insert: lead + block + trail },
    selection: select ? { anchor: start + select[0], head: start + select[1] } : { anchor: start + block.length },
  })
}

export const TABLE = '| Column | Column | Column |\n| --- | --- | --- |\n|  |  |  |\n|  |  |  |'

/** Cells copied from Excel or Sheets arrive as tab-separated text. */
export function tableFromTsv(text: string): string | null {
  const rows = text.replace(/\r/g, '').replace(/\n+$/, '').split('\n').map((r) => r.split('\t'))
  const width = Math.max(...rows.map((r) => r.length))
  if (rows.length < 2 || width < 2 || !rows.every((r) => r.length > 1)) return null
  const row = (cells: string[]) =>
    `| ${Array.from({ length: width }, (_, i) => (cells[i] ?? '').trim().replace(/\|/g, '\\|')).join(' | ')} |`
  return [row(rows[0]), `|${' --- |'.repeat(width)}`, ...rows.slice(1).map(row)].join('\n')
}
