<script setup lang="ts">
import type { Stage } from '../../types/assessment'

defineProps<{ stage: Stage }>()
</script>

<template>
  <div class="stage-text-presentation instruction-stage">
    <div class="text-h4">{{ stage.title }}</div>
    <p v-if="stage.instructionText" class="text-h6 mt-5">{{ stage.instructionText }}</p>
  </div>
</template>
