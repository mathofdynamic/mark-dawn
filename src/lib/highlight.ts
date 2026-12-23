import { LanguageDescription } from '@codemirror/language'
import { languages } from '@codemirror/language-data'
import { highlightCode } from '@lezer/highlight'
import { tokens } from './tokens'

export async function paint(code: HTMLElement, lang: string) {
  const found = LanguageDescription.matchLanguageName(languages, lang, false)
  if (!found) return
  const { language } = await found.load()
  const text = code.textContent ?? ''
  const out = document.createDocumentFragment()
  highlightCode(
    text, language.parser.parse(text), tokens,
    (part, classes) => {
      if (!classes) return void out.append(part)
      const span = document.createElement('span')
      span.className = classes
      span.textContent = part
      out.append(span)
    },
    () => out.append('\n'),
  )
  code.replaceChildren(out)
}
