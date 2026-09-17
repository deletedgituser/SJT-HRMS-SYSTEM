<script setup lang="ts">
import type { AssessmentRequest } from '../../types/assessment'

defineProps<{ modelValue: AssessmentRequest; loading?: boolean }>()
defineEmits<{ save: []; 'update:modelValue': [value: AssessmentRequest] }>()
</script>

<template>
  <v-card class="pa-5">
    <v-text-field :model-value="modelValue.title" label="Title" required @update:model-value="$emit('update:modelValue', { ...modelValue, title: $event })" />
    <v-textarea :model-value="modelValue.description" label="Description" rows="3" @update:model-value="$emit('update:modelValue', { ...modelValue, description: $event })" />
    <v-textarea :model-value="modelValue.instructions" label="Instructions" rows="3" @update:model-value="$emit('update:modelValue', { ...modelValue, instructions: $event })" />
    <v-btn color="primary" :loading="loading" @click="$emit('save')">Save assessment</v-btn>
  </v-card>
</template>
