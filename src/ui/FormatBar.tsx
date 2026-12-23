import { useState } from 'preact/hooks'
import * as run from '../commands'
import { t } from '../lib/i18n'
import type { LineKind } from '../lib/format'
import { Icon, type IconName } from './icons'
import { Popover } from './Popover'

const Tool = ({ icon, label, keys, act }: { icon: IconName; label: string; keys?: string; act: () => void }) => (
  <button class="tool" type="button" aria-label={t(label)} title={keys ? `${t(label)}  ${keys}` : t(label)}
    onMouseDown={(e) => e.preventDefault()} onClick={act}>
    <Icon name={icon} />
  </button>
)

export function FormatBar() {
  const [open, setOpen] = useState(false)
  return (
    <div class="format" role="toolbar" aria-label={t('Formatting')}>
      <div class="group">
        <Popover open={open} setOpen={setOpen} label={t('Heading')} button={<Icon name="heading" />} cls="tool">
          {[1, 2, 3, 4].map((n) => (
            <button key={n} role="menuitem" class={`item head${n}`} onClick={() => { setOpen(false); run.lines(`h${n}` as LineKind) }}>
              <span>{t(`Heading ${n}`)}</span><kbd>Ctrl+{n}</kbd>
            </button>
          ))}
        </Popover>
        <Tool icon="bold" label="Bold" keys="Ctrl+B" act={() => run.wrap('**')} />
        <Tool icon="italic" label="Italic" keys="Ctrl+I" act={() => run.wrap('*')} />
        <Tool icon="strike" label="Strikethrough" act={() => run.wrap('~~')} />
        <Tool icon="code" label="Inline code" act={() => run.wrap('`')} />
      </div>
      <div class="group">
        <Tool icon="bullet" label="Bulleted list" act={() => run.lines('bullet')} />
        <Tool icon="number" label="Numbered list" act={() => run.lines('number')} />
        <Tool icon="task" label="Task list" act={() => run.lines('task')} />
        <Tool icon="quote" label="Quote" act={() => run.lines('quote')} />
      </div>
      <div class="group">
        <Tool icon="link" label="Link" keys="Ctrl+K" act={run.link} />
        <Tool icon="image" label="Image" act={run.image} />
        <Tool icon="table" label="Table" act={run.table} />
        <Tool icon="codeblock" label="Code block" act={run.codeBlock} />
      </div>
    </div>
  )
}
