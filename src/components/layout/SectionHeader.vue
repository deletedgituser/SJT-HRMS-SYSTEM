<script setup lang="ts">
defineProps<{ title: string; description?: string }>()
</script>

<template>
  <div class="section-header d-flex justify-space-between align-center ga-3 mb-4">
    <div>
      <h2 class="text-h6 font-weight-bold">{{ title }}</h2>
      <p v-if="description" class="text-body-2 text-medium-emphasis mt-1">{{ description }}</p>
    </div>
    <slot name="actions" />
  </div>
</template>
