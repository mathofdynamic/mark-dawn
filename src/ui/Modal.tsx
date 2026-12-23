import type { ComponentChildren } from 'preact'
import { useEffect, useRef } from 'preact/hooks'

export function Modal({ label, cls, close, children }: { label: string; cls: string; close: () => void; children: ComponentChildren }) {
  const ref = useRef<HTMLDialogElement>(null)
  useEffect(() => {
    const back = document.activeElement as HTMLElement | null
    ref.current!.showModal()
    return () => back?.isConnected ? back.focus({ preventScroll: true }) : undefined
  }, [])
  return (
    <dialog ref={ref} class={cls} aria-label={label} onCancel={(e) => { e.preventDefault(); close() }} onPointerDown={(e) => { if (e.target === ref.current) close() }}>
      <div class="sheet">{children}</div>
    </dialog>
  )
}
