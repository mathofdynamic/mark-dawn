import { tagHighlighter, tags as t } from '@lezer/highlight'

/** One set of classes for the editor and for code blocks in the reader. */
export const tokens = tagHighlighter([
  { tag: t.heading1, class: 'tk-h1' },
  { tag: t.heading2, class: 'tk-h2' },
  { tag: [t.heading3, t.heading4, t.heading5, t.heading6], class: 'tk-h3' },
  { tag: t.strong, class: 'tk-strong' },
  { tag: t.emphasis, class: 'tk-em' },
  { tag: t.strikethrough, class: 'tk-strike' },
  { tag: [t.processingInstruction, t.contentSeparator], class: 'tk-mark' },
  { tag: t.quote, class: 'tk-quote' },
  { tag: [t.link, t.url], class: 'tk-link' },
  { tag: t.monospace, class: 'tk-mono' },
  { tag: [t.keyword, t.operatorKeyword, t.modifier, t.controlKeyword], class: 'tk-key' },
  { tag: [t.string, t.special(t.string), t.regexp, t.character], class: 'tk-str' },
  { tag: [t.number, t.bool, t.null, t.atom, t.unit], class: 'tk-num' },
  { tag: [t.comment, t.lineComment, t.blockComment, t.docComment], class: 'tk-com' },
  { tag: [t.function(t.variableName), t.function(t.propertyName), t.definition(t.function(t.variableName))], class: 'tk-fn' },
  { tag: [t.typeName, t.className, t.namespace, t.tagName], class: 'tk-type' },
  { tag: [t.propertyName, t.attributeName, t.labelName], class: 'tk-prop' },
])
