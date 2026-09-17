<script setup lang="ts">
import type { Stage } from '../../types/assessment'
defineProps<{ stage: Stage }>()
</script>

<template>
  <div class="stage-text-presentation question-stage">
    <div class="text-overline">Question</div>
    <div class="text-h3">{{ stage.instructionText || stage.title }}</div>
    <div class="text-body-2 text-medium-emphasis mt-4">Waiting for the next stage.</div>
  </div>
</template>
