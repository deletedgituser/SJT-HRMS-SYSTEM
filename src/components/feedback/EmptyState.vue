<script setup lang="ts">
defineProps<{ title: string; description?: string; icon?: string }>()
</script>

<template>
  <div class="state-panel text-center py-10">
    <v-icon v-if="icon" :icon="icon" size="40" class="mb-3" />
    <div class="text-h6">{{ title }}</div>
    <p v-if="description" class="text-body-2 text-medium-emphasis mt-2">{{ description }}</p>
    <div class="mt-4"><slot /></div>
  </div>
</template>
