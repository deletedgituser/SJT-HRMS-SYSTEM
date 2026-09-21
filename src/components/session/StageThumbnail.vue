<script setup lang="ts">
import type { Stage } from '../../types/assessment'
const props = defineProps<{ stage: Stage; active?: boolean; mediaUrl?: string; mediaFilename?: string; status?: string; stagePhase?: string; intervalRemaining?: number | null; paused?: boolean; loading?: boolean; presentationStarted?: boolean; candidateDisplayReady?: boolean }>()
defineEmits<{ select: []; startPresentation: []; startTimed: []; startResponse: []; startInstructionAnswer: []; stopInstructionAnswer: []; next: []; toggle: []; replay: [] }>()
</script>

<template>
  <div class="stage-thumbnail" :class="{ 'stage-thumbnail--active': active }" role="listitem">
    <button type="button" class="stage-thumbnail__select" :aria-label="`Play stage ${stage.position + 1}: ${stage.title}`" @click="$emit('select')">
      <span v-if="mediaUrl" class="stage-thumbnail__media"><video :src="mediaUrl" muted preload="metadata" aria-hidden="true" tabindex="-1" /></span>
      <span v-else class="stage-thumbnail__media stage-thumbnail__media--empty" aria-hidden="true"><v-icon :icon="stage.stageType === 'VIDEO' ? 'mdi-video-off-outline' : stage.stageType === 'TIMED' ? 'mdi-timer-outline' : 'mdi-message-text-outline'" /></span>
      <span class="stage-thumbnail-index">{{ stage.position + 1 }}</span>
      <span class="stage-thumbnail__copy"><span class="stage-thumbnail-title">{{ stage.title }}</span><span v-if="mediaFilename" class="stage-thumbnail-filename">{{ mediaFilename }}</span><span class="stage-thumbnail-type">{{ stage.stageType }}{{ stage.intervalDurationSeconds ? ` · ${Math.floor(stage.intervalDurationSeconds / 60)}m ${stage.intervalDurationSeconds % 60}s` : '' }}</span></span>
    </button>
    <div v-if="active" class="stage-thumbnail__actions">
      <v-btn v-if="status === 'PREPARED'" size="small" color="primary" :loading="loading" :disabled="loading || !candidateDisplayReady" @click="$emit('startPresentation')">Start presentation</v-btn>
      <v-btn v-else-if="stagePhase === 'TIMED_WAITING'" size="small" color="primary" :loading="loading" :disabled="loading" @click="$emit('startTimed')">Start timed stage</v-btn>
      <template v-else-if="stage.stageType === 'INSTRUCTION'">
        <v-btn v-if="stagePhase === 'INSTRUCTION_RESPONSE_INTERVAL'" size="small" color="error" variant="outlined" :loading="loading" :disabled="loading" @click="$emit('stopInstructionAnswer')">Stop answer</v-btn>
        <v-btn v-else-if="stagePhase === 'INSTRUCTION' && stage.responseDurationSeconds != null" size="small" color="primary" :loading="loading" :disabled="loading" @click="$emit('startInstructionAnswer')">Start answer</v-btn>
        <v-btn v-if="['INSTRUCTION', 'INSTRUCTION_TIMED_INTERVAL'].includes(stagePhase || '')" size="small" color="primary" :loading="loading" :disabled="loading" @click="$emit('next')">Continue</v-btn>
      </template>
      <v-btn v-else-if="stagePhase === 'QUESTION_WAITING'" size="small" color="primary" :loading="loading" :disabled="loading" @click="$emit('next')">Continue</v-btn>
      <v-btn v-else-if="stage.stageType === 'RESPONSE' && stagePhase !== 'RESPONSE_INTERVAL' && presentationStarted" size="small" color="primary" :loading="loading" :disabled="loading" @click="$emit('next')">Continue</v-btn>
      <v-btn v-else-if="stage.stageType === 'VIDEO' && !stage.autoContinue && stagePhase === 'VIDEO_INTERVAL' && intervalRemaining == null" size="small" color="primary" :loading="loading" :disabled="loading" @click="$emit('next')">Next</v-btn>
      <v-btn v-if="presentationStarted && ['RUNNING', 'PAUSED'].includes(status || '')" icon :aria-label="paused ? 'Resume presentation' : 'Pause presentation'" :disabled="loading" @click="$emit('toggle')"><v-icon :icon="paused ? 'mdi-play' : 'mdi-pause'" /></v-btn>
      <v-btn v-if="presentationStarted && status !== 'PREPARED'" icon="mdi-replay" :aria-label="`Replay ${stage.title}`" :disabled="loading" @click="$emit('replay')" />
    </div>
  </div>
</template>
