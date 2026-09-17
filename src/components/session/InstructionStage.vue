<script setup lang="ts">
import type { Stage } from '../../types/assessment'

defineProps<{ stage: Stage }>()
</script>

<template>
  <div class="stage-text-presentation instruction-stage">
    <div class="stage-presentation__title">{{ stage.title }}</div>
    <p v-if="stage.instructionText" class="stage-presentation__description">{{ stage.instructionText }}</p>
  </div>
</template>
