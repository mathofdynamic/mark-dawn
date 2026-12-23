import Editor from './Editor'
import { FormatBar } from './FormatBar'
import { settings } from '../settings'
/** The lazy chunk: editor plus its toolbar. */
export default function Writing({ hidden }: { hidden?: boolean }) {
  return (
    <section class="writing" hidden={hidden}>
      {settings.value.formatBar && <FormatBar />}
      <Editor />
    </section>
  )
}
