import type { ComponentChildren } from 'preact'
import { useEffect, useRef } from 'preact/hooks'

/** Closing hands focus back at once; the dialog then fades out on its own (see motion.css). */
export function Modal({ label, cls, close, closing, children }: { label: string; cls: string; close: () => void; closing?: boolean; children: ComponentChildren }) {
  const ref = useRef<HTMLDialogElement>(null)
  useEffect(() => { ref.current!.showModal() }, [])
  useEffect(() => { if (closing) ref.current!.close() }, [closing])
  return (
    <dialog ref={ref} class={cls} aria-label={label} onCancel={(e) => { e.preventDefault(); close() }} onPointerDown={(e) => { if (e.target === ref.current) close() }}>
      <div class="sheet">{children}</div>
    </dialog>
  )
}
