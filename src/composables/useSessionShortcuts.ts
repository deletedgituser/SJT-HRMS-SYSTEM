import { onMounted, onUnmounted } from 'vue'

export function useSessionShortcuts(actions: { toggle: () => void; replay: () => void; previous: () => void; next: () => void }) {
  function onKeydown(event: KeyboardEvent) {
    const target = event.target as HTMLElement | null
    if (target && ['INPUT', 'TEXTAREA', 'SELECT'].includes(target.tagName)) return
    if (event.code === 'Space') { event.preventDefault(); actions.toggle() }
    if (event.key.toLowerCase() === 'r') actions.replay()
    if (event.key === 'ArrowLeft') actions.previous()
    if (event.key === 'ArrowRight') actions.next()
  }
  onMounted(() => window.addEventListener('keydown', onKeydown))
  onUnmounted(() => window.removeEventListener('keydown', onKeydown))
}
