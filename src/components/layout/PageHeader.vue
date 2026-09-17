<script setup lang="ts">
defineProps<{ title: string; description?: string }>()
</script>

<template>
  <div class="page-header d-flex justify-space-between align-start ga-4 mb-6">
    <div>
      <h1 class="text-h4 font-weight-bold">{{ title }}</h1>
      <p v-if="description" class="text-body-1 text-medium-emphasis mt-2">{{ description }}</p>
    </div>
    <div class="page-header-actions"><slot name="actions" /></div>
  </div>
</template>
