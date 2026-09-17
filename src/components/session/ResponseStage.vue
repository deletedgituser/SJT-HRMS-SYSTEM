<script setup lang="ts">
import type { Stage } from '../../types/assessment'

defineProps<{ stage: Stage; remaining?: number | null; candidate?: boolean }>()
</script>

<template>
  <div class="stage-text-presentation response-stage">
    <div class="stage-presentation__title">{{ stage.title }}</div>
    <div v-if="!candidate" class="stage-presentation__description">
      {{ remaining == null ? `${stage.responseDurationSeconds ?? 0}s` : `${Math.ceil(remaining)}s` }}
    </div>
    <div class="stage-presentation__description">{{ stage.instructionText || 'Please give your response.' }}</div>
  </div>
</template>
