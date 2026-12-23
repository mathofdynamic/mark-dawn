import { render } from 'preact'
import './styles/app.css'
import './styles/prose.css'
import './styles/editor.css'
import { start } from './platform'
import { restore } from './state'
import { Shell } from './ui/Shell'

await start()
await restore().catch((e) => console.error('restore', e))
render(<Shell />, document.getElementById('app')!)
performance.mark('app-ready')
