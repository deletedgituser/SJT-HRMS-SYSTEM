<script setup lang="ts">
defineProps<{ percent: number; current: number; total: number }>()
</script>

<template><section class="presentation-progress" aria-label="Presentation progress"><div class="d-flex justify-space-between text-caption mb-1"><span>Presentation progress</span><span>Stage {{ Math.min(current + 1, total || 1) }} of {{ total }}</span></div><v-progress-linear :model-value="percent" color="primary" rounded height="8" /><div class="text-caption text-medium-emphasis mt-1">{{ Math.round(percent) }}% complete</div></section></template>
