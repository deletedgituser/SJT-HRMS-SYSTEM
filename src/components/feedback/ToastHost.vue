<script setup lang="ts">
import { ref } from 'vue'

const visible = ref(false)
const message = ref('')
const color = ref<'success' | 'error' | 'info'>('info')

function showToast(text: string, tone: 'success' | 'error' | 'info' = 'info') {
  message.value = text
  color.value = tone
  visible.value = true
}
</script>

<template><v-snackbar v-model="visible" :color="color" timeout="3500">{{ message }}</v-snackbar></template>
