<script setup lang="ts">
import { computed } from 'vue'
import type { Stage } from '../../types/assessment'
import CircularCountdown from './CircularCountdown.vue'

const props = defineProps<{ stage: Stage; mediaUrl?: string; stagePhase?: string; remaining?: number | null; duration?: number | null; candidate?: boolean }>()
const answerActive = computed(() => props.stagePhase === 'INSTRUCTION_RESPONSE_INTERVAL')
const timedInstructionActive = computed(() => props.stagePhase === 'INSTRUCTION_TIMED_INTERVAL')
</script>

<template>
  <div class="stage-text-presentation instruction-stage">
    <template v-if="!answerActive">
      <div v-if="!mediaUrl" class="stage-presentation__title">{{ stage.title }}</div>
      <p v-if="stage.instructionText" class="stage-presentation__description">{{ stage.instructionText }}</p>
    </template>
    <p v-else-if="stage.instructionAnswerText" class="stage-presentation__description stage-answer-prompt">{{ stage.instructionAnswerText }}</p>
    <CircularCountdown v-if="answerActive" :remaining="remaining" :duration="duration || stage.responseDurationSeconds" :waiting="false" :candidate="candidate" />
    <div v-else-if="timedInstructionActive" class="instruction-timed-countdown">
      <CircularCountdown :size="candidate ? 180 : 140" :remaining="remaining" :duration="duration || stage.instructionDurationSeconds" :waiting="false" :candidate="candidate" />
    </div>
  </div>
</template>
