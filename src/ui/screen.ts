import { signal } from '@preact/signals'

const narrow = matchMedia('(max-width: 719px)')
export const small = signal(narrow.matches)
narrow.addEventListener('change', (e) => (small.value = e.matches))
