import { editorView } from './ui/Editor'
import { insertBlock, insertLink, TABLE, toggleLines, toggleWrap, type LineKind } from './lib/format'

/** Loaded together with the editor, so the reading view never pays for it. */
function run(make: (state: NonNullable<typeof editorView.current>['state']) => Parameters<NonNullable<typeof editorView.current>['dispatch']>[0]) {
  const view = editorView.current
  if (!view) return
  view.dispatch(make(view.state) as never)
  view.focus()
}
export const wrap = (marker: string) => run((s) => toggleWrap(s, marker))
export const lines = (kind: LineKind) => run((s) => toggleLines(s, kind))
export const link = () => run((s) => insertLink(s))
export const image = () => run((s) => insertLink(s, true))
export const table = () => run((s) => insertBlock(s, TABLE, [2, 8]))
export const divider = () => run((s) => insertBlock(s, '---'))
export const codeBlock = () =>
  run((s) => {
    const { from, to } = s.selection.main
    return insertBlock(s, `\`\`\`\n${s.sliceDoc(from, to)}\n\`\`\``, [3, 3])
  })
