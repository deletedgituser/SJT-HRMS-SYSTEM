<script setup lang="ts">
defineProps<{ title: string; message: string; actionLabel?: string }>()
defineEmits<{ action: [] }>()
</script>

<template>
  <v-card class="state-panel pa-6 text-center">
    <div class="text-h6">{{ title }}</div>
    <p class="text-body-2 text-medium-emphasis mt-2">{{ message }}</p>
    <v-btn v-if="actionLabel" class="mt-4" color="primary" @click="$emit('action')">{{ actionLabel }}</v-btn>
  </v-card>
</template>
