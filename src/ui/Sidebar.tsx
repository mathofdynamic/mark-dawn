import { useEffect, useLayoutEffect, useRef, useState } from 'preact/hooks'
import { active, folder, jump, openFolder, openPath, rendered, topLine } from '../state'
import { baseName, platform, type Entry } from '../platform'
import { set, settings } from '../settings'
import { t } from '../lib/i18n'
import { FileName } from './FileName'
import { Icon } from './icons'
import { Presence, Segmented } from './motion'
import { small } from './screen'

const picked = () => { if (small.value) set({ sidebar: false }) }

function Folder({ path, depth }: { path: string; depth: number }) {
  const [list, setList] = useState<Entry[] | null>(null)
  const [open, setOpen] = useState<Record<string, boolean>>({})
  useEffect(() => {
    let alive = true
    const load = () => platform.list(path).then((l) => alive && setList(l), () => alive && setList([]))
    load()
    addEventListener('focus', load)
    return () => { alive = false; removeEventListener('focus', load) }
  }, [path])
  if (!list) return null
  if (!list.length) return <p class="hint">{t('No Markdown files in this folder.')}</p>
  return (
    <ul>
      {list.map((e) => (
        <li key={e.path}>
          <button type="button" class={`row${active.value?.path.value === e.path ? ' on' : ''}`} style={{ '--depth': depth }} aria-expanded={e.dir ? !!open[e.path] : undefined}
            onClick={() => { if (e.dir) setOpen({ ...open, [e.path]: !open[e.path] }); else { openPath(e.path); picked() } }}>
            {e.dir ? <Icon name="chevron" size={14} /> : <Icon name="file" size={15} />}<FileName name={e.name} />
          </button>
          {e.dir && <Presence when={open[e.path]}>{(closing) => <div class={closing ? 'fold closing' : 'fold'}><div><Folder path={e.path} depth={depth + 1} /></div></div>}</Presence>}
        </li>
      ))}
    </ul>
  )
}

function Outline() {
  const { headings } = rendered.value
  const list = useRef<HTMLUListElement>(null)
  const here = headings.findLastIndex((h) => h.line <= topLine.value + 0.9)
  useLayoutEffect(() => {
    const row = list.current?.querySelector<HTMLElement>('[aria-current]')
    if (!row || !list.current) return
    row.scrollIntoView({ block: 'nearest' })
    list.current.style.setProperty('--y', `${row.offsetTop}px`)
    list.current.style.setProperty('--h', `${row.offsetHeight}px`)
  }, [here, headings])
  if (!active.value || !headings.length) return <p class="hint">{t('Headings appear here as you write them.')}</p>
  const top = Math.min(...headings.map((h) => h.level))
  return (
    <ul ref={list} class="outline">
      {here >= 0 && <li class="marker" aria-hidden="true" />}
      {headings.map((h, i) => (
        <li key={h.id}>
          <button type="button" class={i === here ? 'row heading here' : 'row heading'} aria-current={i === here ? 'location' : undefined} dir={h.dir} style={{ '--depth': h.level - top }} onClick={() => { jump.value = { line: h.line }; picked() }}><span>{h.text}</span></button>
        </li>
      ))}
    </ul>
  )
}

export function Sidebar({ closing }: { closing: boolean }) {
  const tab = settings.value.sidebarTab
  return (
    <>
      <div class={closing ? 'scrim closing' : 'scrim'} onClick={() => set({ sidebar: false })} />
      <aside class={closing ? 'side closing' : 'side'} aria-label={t(tab === 'files' ? 'Files' : 'Outline')}>
        <Segmented cls="sidetabs" label={t('Show or hide sidebar')} value={tab} onPick={(k) => set({ sidebarTab: k })}
          options={[{ value: 'outline', label: t('Outline') }, { value: 'files', label: t('Files') }]} />
        <nav key={tab} class={tab === 'files' ? 'enter-end' : 'enter-start'}>
          {tab === 'outline' ? <Outline /> : folder.value ? (
            <>
              <div class="foldername"><b dir="auto" title={folder.value}>{baseName(folder.value)}</b>
                <button type="button" class="tool" aria-label={t('Close folder')} title={t('Close folder')} onClick={() => (folder.value = null)}><Icon name="close" size={14} /></button></div>
              <Folder path={folder.value} depth={0} key={folder.value} />
            </>
          ) : (
            <div class="hint"><p>{t('Open a folder to keep its Markdown files at hand.')}</p><button type="button" class="btn small" onClick={openFolder}>{t('Open folder…')}</button></div>
          )}
        </nav>
      </aside>
    </>
  )
}
