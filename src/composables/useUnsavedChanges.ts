import { computed, onBeforeUnmount, ref } from 'vue'
import { onBeforeRouteLeave } from 'vue-router'

export function useUnsavedChanges(isDirty: () => boolean) {
  const enabled = ref(true)
  const dirty = computed(() => enabled.value && isDirty())
  function beforeUnload(event: BeforeUnloadEvent) { if (!dirty.value) return; event.preventDefault(); event.returnValue = '' }
  window.addEventListener('beforeunload', beforeUnload)
  onBeforeRouteLeave(() => dirty.value ? window.confirm('You have unsaved changes. Leave this page?') : true)
  onBeforeUnmount(() => { enabled.value = false; window.removeEventListener('beforeunload', beforeUnload) })
  return { dirty, markClean: () => { enabled.value = false } }
}
