/** Only the pane the person is using reports its position, so the two panes never fight. */
type Pane = 'editor' | 'reader'
let driver: Pane | null = null
const followers = new Map<Pane, (line: number) => void>()

export function drives(pane: Pane, el: HTMLElement) {
  const claim = () => (driver = pane)
  for (const type of ['wheel', 'pointerdown', 'pointermove', 'keydown', 'touchstart', 'focusin']) el.addEventListener(type, claim, { passive: true })
}
export const isDriver = (pane: Pane) => driver === pane || followers.size < 2
export function follow(pane: Pane, move: (line: number) => void) {
  followers.set(pane, move)
  return () => void followers.delete(pane)
}
export function report(pane: Pane, line: number) {
  for (const [other, move] of followers) if (other !== pane) move(line)
}
