<script setup lang="ts">
defineProps<{ message: string; retryLabel?: string }>()
defineEmits<{ retry: [] }>()
</script>

<template>
  <v-alert type="error" variant="tonal" role="alert">
    <div class="d-flex align-center justify-space-between ga-4">
      <span>{{ message }}</span>
      <v-btn v-if="retryLabel" size="small" variant="text" @click="$emit('retry')">{{ retryLabel }}</v-btn>
    </div>
  </v-alert>
</template>
