<script setup lang="ts">
import type { MediaRecord } from '../../types/media'

defineProps<{ modelValue?: string; media: MediaRecord[] }>()
defineEmits<{ 'update:modelValue': [value: string | undefined] }>()
</script>

<template><v-select :model-value="modelValue" label="Video or audio media" :items="media" item-title="originalFilename" item-value="id" clearable @update:model-value="$emit('update:modelValue', $event || undefined)" /></template>
