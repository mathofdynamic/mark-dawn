import { render } from 'preact'
import './styles/app.css'
import './styles/prose.css'
import './styles/editor.css'
import './styles/motion.css'
import { start, type Boot } from './platform'
import { reportReady } from './platform.desktop'
import { restore } from './state'
import { Shell } from './ui/Shell'

const boot = (window as unknown as { __BOOT__?: Boot }).__BOOT__
if (boot?.warm) void reportReady()
else {
  await start()
  await restore().catch((e) => console.error('restore', e))
  render(<Shell />, document.getElementById('app')!)
  performance.mark('app-ready')
  if (boot?.timing) requestAnimationFrame(() => setTimeout(reportReady))
}
