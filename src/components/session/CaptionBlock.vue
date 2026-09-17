<script setup lang="ts">
defineProps<{ text?: string; candidate?: boolean }>()
</script>

<template><div v-if="text" class="stage-caption" :class="{ 'stage-caption--candidate': candidate }" aria-live="polite">{{ text }}</div></template>
