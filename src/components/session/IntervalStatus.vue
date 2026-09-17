<script setup lang="ts">
import { computed } from 'vue'
const props = defineProps<{ remaining?: number | null; duration?: number | null; visible?: boolean; showCountdown?: boolean }>()
const remainingLabel = computed(() => Math.max(0, Math.ceil(props.remaining ?? props.duration ?? 0)))
</script>

<template><div v-if="visible && showCountdown !== false" class="interval-status" role="status">Response time remaining: <strong>{{ remainingLabel }} seconds</strong></div></template>
