<script setup lang="ts">
withDefaults(defineProps<{ label?: string }>(), { label: 'Loading…' })
</script>

<template><div class="state-panel d-flex align-center ga-3"><v-progress-circular indeterminate size="22" width="2" /><span>{{ label }}</span></div></template>
