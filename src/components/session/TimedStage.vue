<script setup lang="ts">
import CircularCountdown from './CircularCountdown.vue'
import type { Stage } from '../../types/assessment'
defineProps<{ stage: Stage; remaining?: number | null; duration?: number | null; waiting?: boolean }>()
</script>

<template>
  <div class="stage-text-presentation timed-stage"><div class="timed-stage__description">{{ stage.instructionText || stage.title }}</div><CircularCountdown :remaining="remaining" :duration="duration" :waiting="waiting" /></div>
</template>
