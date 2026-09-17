<script setup lang="ts">
import type { Stage } from '../../types/assessment'
defineProps<{ stage: Stage }>()
</script>

<template>
  <div class="stage-text-presentation question-stage">
    <div class="stage-presentation__title">{{ stage.title }}</div>
    <div class="stage-presentation__description">{{ stage.instructionText || 'Waiting for the operator to continue.' }}</div>
  </div>
</template>
