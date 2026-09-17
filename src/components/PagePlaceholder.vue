<script setup lang="ts">
defineProps<{ title: string; description: string; icon?: string }>();
</script>
<template>
  <v-card class="pa-8 text-center" variant="outlined"
    ><v-icon v-if="icon" :icon="icon" size="48" color="primary" class="mb-4" />
    <div class="text-h5 mb-2">{{ title }}</div>
    <div class="text-body-1 text-medium-emphasis">{{ description }}</div>
    <slot
  /></v-card>
</template>
