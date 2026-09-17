import { onBeforeUnmount, ref, watch } from 'vue'

export function useTransientFeedback() {
  const message = ref('')
  let timer: ReturnType<typeof setTimeout> | undefined
  function clearMessage() { message.value = ''; if (timer) { clearTimeout(timer); timer = undefined } }
  function showMessage(value: string, duration = 5000) { clearMessage(); message.value = value; timer = setTimeout(clearMessage, duration) }
  watch(message, (value) => { if (value) { if (timer) clearTimeout(timer); timer = setTimeout(clearMessage, 5000) } })
  onBeforeUnmount(clearMessage)
  return { message, showMessage, clearMessage }
}
