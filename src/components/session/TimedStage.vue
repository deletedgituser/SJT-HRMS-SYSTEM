<script setup lang="ts">
import CircularCountdown from './CircularCountdown.vue'
import type { Stage } from '../../types/assessment'
defineProps<{ stage: Stage; remaining?: number | null; duration?: number | null; waiting?: boolean; candidate?: boolean }>()
</script>

<template>
  <div class="stage-text-presentation timed-stage"><div class="stage-presentation__title">{{ stage.title }}</div><div v-if="stage.instructionText" class="stage-presentation__description">{{ stage.instructionText }}</div><CircularCountdown :size="candidate ? 420 : 300" :remaining="remaining" :duration="duration" :waiting="waiting" /></div>
</template>
