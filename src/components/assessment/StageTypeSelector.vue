<script setup lang="ts">
import type { StageType } from '../../types/assessment'

defineProps<{ modelValue: StageType }>()
defineEmits<{ 'update:modelValue': [value: StageType] }>()
</script>

<template><v-select :model-value="modelValue" label="Stage type" :items="['VIDEO', 'TIMED', 'QUESTION', 'RESPONSE', 'INSTRUCTION']" @update:model-value="$emit('update:modelValue', $event)" /></template>
