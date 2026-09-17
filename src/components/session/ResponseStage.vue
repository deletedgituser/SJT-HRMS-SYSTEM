<script setup lang="ts">
import type { Stage } from '../../types/assessment'

defineProps<{ stage: Stage; remaining?: number | null; candidate?: boolean }>()
</script>

<template>
  <div class="stage-text-presentation response-stage">
    <div class="text-overline">{{ stage.title }}</div>
    <div class="text-h1">SPEAK</div>
    <div v-if="!candidate" class="text-h2">
      {{ remaining == null ? `${stage.responseDurationSeconds ?? 0}s` : `${Math.ceil(remaining)}s` }}
    </div>
    <div>Please give your response.</div>
  </div>
</template>
