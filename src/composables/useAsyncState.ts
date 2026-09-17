import { ref } from 'vue'

export function useAsyncState<T>() {
  const loading = ref(false); const error = ref<Error | null>(null); const value = ref<T | null>(null)
  async function run(task: () => Promise<T>) { loading.value = true; error.value = null; try { value.value = await task(); return value.value } catch (cause) { error.value = cause as Error; throw cause } finally { loading.value = false } }
  return { loading, error, value, run }
}
