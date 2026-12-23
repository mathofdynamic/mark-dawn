import { useEffect, useMemo, useRef, useState } from 'preact/hooks'
import type { ComponentChildren } from 'preact'
import { actions, type Action } from '../actions'
import { openTour, overlay } from '../state'
import { platform } from '../platform'
import { ACCENTS, accentColour, reset, set, settings, systemAccent, theme, type Accent, type Settings } from '../settings'
import { num, t } from '../lib/i18n'
import { Icon, type IconName } from './icons'
import { Modal } from './Modal'
import { Segmented, swap } from './motion'

type Keys<T> = { [K in keyof Settings]: Settings[K] extends T ? K : never }[keyof Settings]
interface Row { label: string; help?: string; also?: string; wide?: boolean; when?: () => boolean; body: () => ComponentChildren }
interface Section { id: string; label: string; icon: IconName; tint: string; intro?: () => ComponentChildren; groups: { label?: string; rows: Row[] }[] }

// ---- Building blocks: one per kind of setting
const pick = <K extends keyof Settings>(name: K, label: string, options: [Settings[K] & (string | number), string][], more: Partial<Row> = {}, animate = false): Row => ({
  label, ...more, also: options.map(([, text]) => text).join(' '),
  body: () => (
    <Segmented label={t(label)} value={settings.value[name] as string | number} options={options.map(([value, text]) => ({ value, label: t(text) }))}
      onPick={(value) => (animate ? swap(() => set({ [name]: value }), 'theme') : set({ [name]: value }))} />
  ),
})
const toggle = (name: Keys<boolean>, label: string, help?: string, more: Partial<Row> = {}): Row => ({
  label, help, ...more,
  body: () => <input type="checkbox" role="switch" class="switch" aria-label={t(label)} checked={settings.value[name]} onChange={(e) => set({ [name]: e.currentTarget.checked })} />,
})
const slide = (name: Keys<number>, label: string, min: number, max: number, step: number, show: (v: number) => string, more: Partial<Row> = {}): Row => ({
  label, ...more,
  body: () => {
    const value = settings.value[name]
    return (
      <span class="slide" style={{ '--fill': `${((value - min) / (max - min)) * 100}%` }}>
        <input type="range" min={min} max={max} step={step} value={value} aria-label={t(label)} aria-valuetext={show(value)} onInput={(e) => set({ [name]: Number(e.currentTarget.value) })} />
        <output>{show(value)}</output>
      </span>
    )
  },
})

let fonts: Promise<string[]> | null = null
function FontPick({ name, label, first }: { name: 'readingFont' | 'persianFont'; label: string; first: [string, string][] }) {
  const [list, setList] = useState<string[]>([])
  useEffect(() => { void (fonts ??= platform.fonts()).then(setList, () => {}) }, [])
  const value = settings.value[name]
  const known = [...first.map(([id]) => id), ...list]
  return (
    <span class="select">
      <select aria-label={t(label)} value={value} onChange={(e) => set({ [name]: e.currentTarget.value })}>
        {first.map(([id, text]) => <option key={id} value={id}>{t(text)}</option>)}
        {!known.includes(value) && <option value={value}>{value}</option>}
        {list.length > 0 && <optgroup label={t('Installed fonts')}>{list.map((f) => <option key={f} value={f}>{f}</option>)}</optgroup>}
      </select>
      <Icon name="down" size={14} />
    </span>
  )
}

function Looks() {
  const { look } = settings.value
  return (
    <div class="looks" role="radiogroup" aria-label={t('Look')}>
      {([['windows', 'Windows'], ['dawn', 'Dawn'], ['paper', 'Paper']] as const).map(([id, label]) => (
        <button key={id} type="button" role="radio" aria-checked={look === id} onClick={() => swap(() => set({ look: id }), 'theme')}>
          <span class="mini" data-mini={id} data-dark={theme.value === 'dark' && id !== 'paper' ? '' : undefined}><b><i /><i /></b><em><i /><i /><i /><i /></em></span>
          <span>{t(label)}</span>
        </button>
      ))}
    </div>
  )
}
function Accents() {
  const { accent } = settings.value
  const dark = +(theme.value === 'dark')
  const auto = accent === 'auto' ? accentColour.value : (systemAccent.value?.[theme.value] ?? ACCENTS.blue[dark])
  const names: [Accent, string, string][] = [['auto', 'Automatic', auto], ['blue', 'Blue', ''], ['purple', 'Purple', ''], ['pink', 'Pink', ''], ['red', 'Red', ''], ['orange', 'Orange', ''], ['green', 'Green', ''], ['teal', 'Teal', ''], ['graphite', 'Graphite', '']]
  return (
    <div class="accents" role="radiogroup" aria-label={t('Accent colour')}>
      {names.map(([id, label, colour]) => (
        <button key={id} type="button" role="radio" aria-checked={accent === id} aria-label={t(label)} title={t(label)} data-auto={id === 'auto' ? '' : undefined}
          style={{ '--c': colour || ACCENTS[id as Exclude<Accent, 'auto'>][dark] }} onClick={() => set({ accent: id })} />
      ))}
    </div>
  )
}
const Sample = () => (
  <div class="sample prose" aria-hidden="true">
    <p dir="rtl">این نمونه نشان می‌دهد متن شما با <strong>Markdown</strong> چگونه دیده می‌شود.</p>
    <p dir="ltr">The quick brown fox <a>reads</a> every line with <code>care</code>.</p>
  </div>
)
const Shortcuts = () => (
  <div class="card keys">
    {Object.values(actions as Record<string, Action>).filter((a) => a.keys).map((a) => (
      <div class="setting" key={a.label}><span>{t(a.label)}</span><span class="keycaps" dir="ltr">{a.keys!.split('+').map((k) => <kbd key={k}>{k || '+'}</kbd>)}</span></div>
    ))}
  </div>
)
function About() {
  const [sure, setSure] = useState(false)
  return (
    <div class="about">
      <span class="mark" aria-hidden="true">#</span>
      <h4>mark-dawn</h4>
      <p>{t('Version {0}', __VERSION__)}</p>
      <p class="quiet">{t('Read and write Markdown, in Persian and English.')}</p>
      <div>
        <button type="button" class="btn" onClick={() => { overlay.value = null; void openTour() }}>{t('Quick tour')}</button>
        <button type="button" class={sure ? 'btn danger' : 'btn'} onBlur={() => setSure(false)} onClick={() => { if (sure) swap(reset, 'theme'); setSure(!sure) }}>{t(sure ? 'Click again to reset' : 'Reset all settings')}</button>
      </div>
    </div>
  )
}
declare const __VERSION__: string

const isWindowsLook = () => settings.value.look === 'windows'
const SECTIONS: Section[] = [
  {
    id: 'appearance', label: 'Appearance', icon: 'palette', tint: '#7a5af5', intro: Looks,
    groups: [
      {
        rows: [
          pick('scheme', 'Colour mode', [['system', 'System'], ['light', 'Light'], ['dark', 'Dark']], { when: () => settings.value.look !== 'paper' }, true),
          { label: 'Accent colour', wide: true, body: Accents },
          pick('material', 'Window backdrop', [['mica', 'Mica'], ['tabbed', 'Mica Alt'], ['acrylic', 'Acrylic'], ['none', 'Solid']], { when: isWindowsLook, help: 'How your desktop shows through the window, as in Windows itself.' }),
          toggle('glass', 'Frosted glass', 'Menus and panels blur what is behind them.'),
        ],
      },
      {
        label: 'Interface',
        rows: [
          pick('motion', 'Animations', [['auto', 'Automatic'], ['full', 'Lively'], ['gentle', 'Gentle'], ['off', 'Off']], { help: 'Automatic follows the animation setting in Windows.' }),
          pick('density', 'Spacing', [['cozy', 'Relaxed'], ['compact', 'Compact']]),
          toggle('statusBar', 'Status bar', 'Saved state and word count at the bottom.'),
        ],
      },
    ],
  },
  {
    id: 'reading', label: 'Reading', icon: 'read', tint: '#0a84ff', intro: Sample,
    groups: [
      {
        label: 'Text',
        rows: [
          { label: 'Latin font', body: () => <FontPick name="readingFont" label="Latin font" first={[['system', 'Windows (Segoe UI)'], ['sans', 'Inter'], ['serif', 'Georgia']]} /> },
          { label: 'Persian font', body: () => <FontPick name="persianFont" label="Persian font" first={[['Vazirmatn', 'Vazirmatn']]} /> },
          slide('size', 'Text size', 13, 28, 1, (v) => num(v)),
          slide('leading', 'Line spacing', 1.4, 2.3, 0.05, (v) => num(Math.round(v * 100) / 100)),
          toggle('justify', 'Justified paragraphs', 'Straight edges on both sides.'),
        ],
      },
      {
        label: 'Page',
        rows: [
          pick('width', 'Page width', [['auto', 'Automatic'], ['narrow', 'Narrow'], ['comfortable', 'Comfortable'], ['wide', 'Wide'], ['fit', 'Fit']], { wide: true, help: 'Automatic grows with the window. Fit uses all of it.' }),
          toggle('wrapCode', 'Wrap long code lines', 'No sideways scrolling in code blocks.'),
          toggle('progress', 'Reading progress', 'A thin line at the top of the page.'),
        ],
      },
    ],
  },
  {
    id: 'editing', label: 'Editing', icon: 'edit', tint: '#ff7a1a',
    groups: [
      {
        rows: [
          pick('symbols', 'Markdown symbols', [['line', 'Only on the current line'], ['always', 'Always']]),
          pick('editorFont', 'Source font', [['mono', 'Mono'], ['sans', 'Sans']], { help: 'Used in Split view and when symbols are always shown.' }),
          toggle('formatBar', 'Format bar', 'The floating toolbar while you write.'),
        ],
      },
      {
        label: 'While you type',
        rows: [
          toggle('typewriter', 'Typewriter scrolling', 'Keeps the line you are writing in the middle.'),
          toggle('activeLine', 'Highlight the current line'),
          toggle('lineNumbers', 'Line numbers'),
          toggle('spellcheck', 'Check spelling'),
          pick('indent', 'Indent width', [[2, '2 spaces'], [4, '4 spaces']]),
        ],
      },
    ],
  },
  {
    id: 'files', label: 'Files', icon: 'folder', tint: '#30b0c7',
    groups: [{
      rows: [
        pick('openIn', 'Open files in', [['read', 'Read'], ['edit', 'Edit'], ['split', 'Split']]),
        toggle('reopen', 'Reopen last documents', 'Unsaved work always comes back, whatever you choose here.'),
        toggle('autosave', 'Save automatically', 'Saves files a moment after you stop typing.'),
      ],
    }],
  },
  {
    id: 'language', label: 'Language', icon: 'globe', tint: '#34a853',
    groups: [{
      rows: [
        pick('language', 'Language', [['en', 'English'], ['fa', 'فارسی']], {}, true),
        pick('direction', 'Text direction', [['auto', 'Automatic'], ['rtl', 'Right to left'], ['ltr', 'Left to right']], { help: 'Automatic decides for every paragraph. Applies to documents you open from now on.' }),
      ],
    }],
  },
  { id: 'shortcuts', label: 'Shortcuts', icon: 'keyboard', tint: '#8e8e93', intro: Shortcuts, groups: [] },
  { id: 'about', label: 'About', icon: 'info', tint: '#f2994a', intro: About, groups: [] },
]

const SettingRow = ({ row }: { row: Row }) => (
  <div class={row.wide ? 'setting wide' : 'setting'}>
    <span>{t(row.label)}{row.help && <small>{t(row.help)}</small>}</span>{row.body()}
  </div>
)
const Card = ({ rows, label }: { rows: Row[]; label?: string }) => {
  const shown = rows.filter((r) => !r.when || r.when())
  return shown.length ? <>{label && <h3>{t(label)}</h3>}<div class="card">{shown.map((r) => <SettingRow key={r.label} row={r} />)}</div></> : null
}

export function SettingsSheet({ closing }: { closing: boolean }) {
  const [at, setAt] = useState(0)
  const [way, setWay] = useState('enter-up')
  const [query, setQuery] = useState('')
  const body = useRef<HTMLDivElement>(null)
  const close = () => (overlay.value = null)
  const go = (i: number) => { setWay(i > at ? 'enter-up' : 'enter-down'); setAt(i); setQuery('') }
  useEffect(() => { body.current?.scrollTo(0, 0) }, [at, query])
  const want = query.trim().toLowerCase()
  const found = useMemo(() => want ? SECTIONS.map((s) => ({
    s, rows: s.groups.flatMap((g) => g.rows).filter((r) => [r.label, r.help ?? '', ...(r.also ?? '').split(' ')].some((x) => x && (t(x).toLowerCase().includes(want) || x.toLowerCase().includes(want))) || t(s.label).toLowerCase().includes(want)),
  })).filter((x) => x.rows.length) : [], [want, settings.value.language])
  const section = SECTIONS[at]
  return (
    <Modal label={t('Settings')} cls="prefs" close={close} closing={closing}>
      <aside>
        <label class="search"><Icon name="search" size={15} /><input type="text" dir="auto" value={query} placeholder={t('Search settings')} aria-label={t('Search settings')} onInput={(e) => setQuery(e.currentTarget.value)} /></label>
        <div role="tablist" aria-orientation="vertical" aria-label={t('Settings')} onKeyDown={(e) => {
          const by = { ArrowDown: 1, ArrowUp: -1 }[e.key]
          if (!by) return
          e.preventDefault()
          const next = (at + by + SECTIONS.length) % SECTIONS.length
          go(next)
          ;(e.currentTarget.children[next] as HTMLElement).focus()
        }}>
          {SECTIONS.map((s, i) => (
            <button key={s.id} type="button" role="tab" aria-selected={!want && i === at} tabIndex={i === at ? 0 : -1} autofocus={i === 0} onClick={() => go(i)}>
              <span class="badge" style={{ '--tint-colour': s.tint }}><Icon name={s.icon} size={15} /></span><span>{t(s.label)}</span>
            </button>
          ))}
        </div>
      </aside>
      <section>
        <header><h2>{want ? t('Search results') : t(section.label)}</h2><button type="button" class="tool" aria-label={t('Close')} title={`${t('Close')}  Esc`} onClick={close}><Icon name="close" size={16} /></button></header>
        <div class="prefbody" ref={body}>
          {want ? (
            <div key="search" class="enter-fade">
              {!found.length && <p class="hint">{t('Nothing matches')}</p>}
              {found.map(({ s, rows }) => <Card key={s.id} label={s.label} rows={rows} />)}
            </div>
          ) : (
            <div key={section.id} class={way}>
              {section.intro && <section.intro />}
              {section.groups.map((g, i) => <Card key={g.label ?? i} label={g.label} rows={g.rows} />)}
            </div>
          )}
        </div>
      </section>
    </Modal>
  )
}
