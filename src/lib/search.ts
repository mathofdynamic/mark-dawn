export interface Query {
  text: string
  matchCase: boolean
}
export type Span = [from: number, to: number]

/** Arabic and Persian keyboards type different ی and ک; readers expect both to match. */
const TWINS: Record<string, string> = { ی: '[یيى]', ي: '[یيى]', ى: '[یيى]', ک: '[کك]', ك: '[کك]' }

export function toPattern({ text, matchCase }: Query): RegExp | null {
  if (!text) return null
  const source = [...text]
    .map((c) => TWINS[c] ?? (c === ' ' ? '[ \\u00a0\\u200c]' : c.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')))
    .join('')
  return new RegExp(source, matchCase ? 'gu' : 'giu')
}

export function findAll(haystack: string, query: Query, limit = 5000): Span[] {
  const pattern = toPattern(query)
  if (!pattern) return []
  const out: Span[] = []
  for (const m of haystack.matchAll(pattern)) {
    out.push([m.index, m.index + m[0].length])
    if (out.length >= limit) break
  }
  return out
}
