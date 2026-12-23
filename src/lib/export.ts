import { clean, type Rendered } from './markdown'

const css = `body{font:17px/1.75 Vazirmatn,Inter,"Segoe UI",system-ui,sans-serif;max-width:44rem;margin:3rem auto;padding:0 1.25rem;color:#1d1e2b;background:#fff}
h1,h2,h3,h4{line-height:1.35;margin:2em 0 .6em}h1{font-size:2em;margin-top:0}h2{font-size:1.45em}h3{font-size:1.18em}a{color:#3f46b8;unicode-bidi:isolate}
[dir=rtl]{text-align:right}[dir=ltr]{text-align:left}.own{display:block;text-align:inherit}ul[dir=rtl] .own,ol[dir=rtl] .own{text-align:right}
code{font-family:"JetBrains Mono",Consolas,monospace;font-size:.88em;background:#f1f1f6;border-radius:4px;padding:.12em .35em;direction:ltr;unicode-bidi:isolate}
pre{background:#f5f5f9;border-radius:8px;padding:1em 1.2em;overflow:auto;line-height:1.55}pre code{background:none;padding:0}
blockquote{margin:1.4em 0;padding-inline-start:1.1em;border-inline-start:3px solid #d5a673;color:#55566a}img{max-width:100%;height:auto}
.table{overflow-x:auto}table{border-collapse:collapse;width:100%}th,td{padding:.55em .8em;border-bottom:1px solid #dddde6}ol[dir=rtl]{list-style:persian}.task{list-style:none}
@media print{body{margin:0;max-width:none}pre,blockquote,tr{break-inside:avoid}h1,h2,h3{break-after:avoid}}`

export function exportPage(title: string, { blocks, headings }: Rendered): string {
  const page = document.createElement('div')
  let next = 0
  for (const block of blocks) {
    const el = document.createElement('div')
    el.innerHTML = clean(block.html)
    const first = el.firstElementChild
    if (first && /^H[1-6]$/.test(first.tagName) && headings[next]?.line === block.line) first.id = headings[next++].id
    for (const node of el.querySelectorAll('[data-l],[data-task],[data-lang]')) for (const a of ['data-l', 'data-task', 'data-lang']) node.removeAttribute(a)
    el.querySelectorAll('input').forEach((i) => i.setAttribute('disabled', ''))
    page.append(...el.childNodes)
  }
  const name = document.createElement('span')
  name.textContent = title
  return `<!doctype html>\n<html><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><title>${name.innerHTML}</title><style>${css}</style></head><body>\n${page.innerHTML}\n</body></html>\n`
}
