import { useMemo, useState } from 'preact/hooks'
import { active, editMany, overlay, say } from '../state'
import { compare, findFixes, type Rule } from '../lib/persian'
import { num, t } from '../lib/i18n'
import { Modal } from './Modal'

const RULES: [Rule, string, string][] = [
  ['letters', 'Letters', 'ي ← ی   ك ← ک'], ['spaces', 'Half-spaces', 'می روم ← می‌روم'],
  ['marks', 'Punctuation', ', ? ← ، ؟'], ['digits', 'Digits', '123 ← ۱۲۳'],
]
const SHOWN = 100

export function PersianSheet({ closing }: { closing: boolean }) {
  const doc = active.value!
  const [on, setOn] = useState<Rule[]>(['letters', 'spaces', 'marks'])
  const [skipped, setSkipped] = useState<number[]>([])
  const text = doc.text.value
  const fixes = useMemo(() => findFixes(text, on), [text, on])
  const chosen = fixes.filter((f) => !skipped.includes(f.line))
  const close = () => (overlay.value = null)
  const apply = () => {
    editMany(doc, chosen.map((f) => ({ from: f.from, to: f.from + f.before.length, insert: f.after })))
    close()
    say(t('{0} lines corrected', num(chosen.length)))
  }
  const words = (list: [string, boolean][], tag: 'del' | 'ins') => list.map(([word, changed], i) => (changed ? (tag === 'del' ? <del key={i}>{word}</del> : <ins key={i}>{word}</ins>) : word))
  return (
    <Modal label={t('Clean up Persian text')} cls="persian" close={close} closing={closing}>
      <h2>{t('Clean up Persian text')}</h2>
      <div class="rules">
        {RULES.map(([id, label, sample]) => (
          <label key={id}><input type="checkbox" checked={on.includes(id)} onChange={() => setOn(on.includes(id) ? on.filter((r) => r !== id) : [...on, id])} />
            <span>{t(label)}<small dir="rtl">{sample}</small></span></label>
        ))}
      </div>
      <div class="fixes" tabIndex={0}>
        {!fixes.length && <p class="hint">{t('Nothing to correct.')}</p>}
        {fixes.slice(0, SHOWN).map((f) => {
          const diff = compare(f.before.trim(), f.after.trim())
          return (
            <label key={f.line} class="fix">
              <input type="checkbox" checked={!skipped.includes(f.line)} aria-label={`${t('Line')} ${num(f.line + 1)}`}
                onChange={() => setSkipped(skipped.includes(f.line) ? skipped.filter((n) => n !== f.line) : [...skipped, f.line])} />
              <span dir="rtl"><span>{words(diff.before, 'del')}</span><span>{words(diff.after, 'ins')}</span></span>
            </label>
          )
        })}
        {fixes.length > SHOWN && <p class="hint">{t('And {0} more lines.', num(fixes.length - SHOWN))}</p>}
      </div>
      <div class="answers">
        <button type="button" class="btn" onClick={close}>{t('Cancel')}</button>
        <button type="button" class="btn primary" disabled={!chosen.length} onClick={apply}>{t('Correct {0} lines', num(chosen.length))}</button>
      </div>
    </Modal>
  )
}
