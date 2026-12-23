// @vitest-environment jsdom
import { expect, it, vi } from 'vitest'
import { readdirSync, readFileSync } from 'node:fs'

vi.stubGlobal('matchMedia', () => ({ matches: false, addEventListener() {} }))

it('every interface text has a Persian translation', async () => {
  const { fa } = await import('../src/lib/i18n')
  const files = readdirSync('src', { recursive: true }).map(String).filter((f) => /\.tsx?$/.test(f) && !f.endsWith('i18n.ts'))
  const missing = new Set<string>()
  for (const file of files) {
    const code = readFileSync(`src/${file}`, 'utf8')
    const used = [...code.matchAll(/\bt\('([^']+)'/g), ...code.matchAll(/\b(?:pick|toggle|slide)\([^']*'[^']+', '([^']+)'(?:, '([^']+)')?/g), ...code.matchAll(/\b(?:label|help)(?:=|: )["']([A-Z][^"']+)["']/g)]
    for (const [, ...keys] of used) for (const key of keys) if (key && !(key in fa)) missing.add(key)
  }
  expect([...missing]).toEqual([])
})
