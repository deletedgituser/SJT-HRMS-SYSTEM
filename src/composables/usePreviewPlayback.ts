import { onUnmounted } from 'vue'
import { usePreviewStore } from '../stores/preview'

export function usePreviewPlayback() {
  const preview = usePreviewStore()
  function onKeydown(event: KeyboardEvent) {
    const target = event.target as HTMLElement | null
    if (target && ['INPUT', 'TEXTAREA', 'SELECT'].includes(target.tagName)) return
    if (event.code === 'Space') { event.preventDefault(); preview.toggle() }
    if (event.key === 'ArrowRight') preview.next()
    if (event.key === 'ArrowLeft') preview.previous()
    if (event.key.toLowerCase() === 'r') preview.replay()
  }
  window.addEventListener('keydown', onKeydown)
  onUnmounted(() => window.removeEventListener('keydown', onKeydown))
  return preview
}
