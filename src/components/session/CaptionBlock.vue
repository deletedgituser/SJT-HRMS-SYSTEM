<script setup lang="ts">
defineProps<{ text?: string; candidate?: boolean; interval?: boolean }>()
</script>

<template><div v-if="text" class="stage-caption" :class="{ 'stage-caption--candidate': candidate, 'stage-caption--interval': interval }" aria-live="polite">{{ text }}</div></template>
