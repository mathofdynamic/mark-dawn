import Editor from './Editor'
import { FormatBar } from './FormatBar'
/** The lazy chunk: editor plus its toolbar. */
export default function Writing({ hidden }: { hidden?: boolean }) {
  return (
    <section class="writing" hidden={hidden}>
      <FormatBar />
      <Editor />
    </section>
  )
}
