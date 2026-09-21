<script setup lang="ts">
import type { Stage } from '../../types/assessment'
import StageThumbnail from './StageThumbnail.vue'
import SessionSummaryPanel from './SessionSummaryPanel.vue'

const props = defineProps<{ stages: Stage[]; activeIndex: number; mediaUrls?: Record<string, string>; mediaNames?: Record<string, string>; status?: string; stagePhase?: string; intervalRemaining?: number | null; paused?: boolean; loading?: boolean; presentationStarted?: boolean; candidateDisplayReady?: boolean; summaryTitle?: string; summaryStageType?: string | null; summaryElapsed?: string; summaryRemaining?: string; summaryCandidateOpen?: boolean; summaryCandidateStatus?: string }>()
defineEmits<{ select: [index: number]; startPresentation: []; startTimed: []; startResponse: []; startInstructionAnswer: []; stopInstructionAnswer: []; next: []; toggle: []; replay: [] }>()
</script>

<template>
  <div class="stage-timeline" role="list" aria-label="Assessment stages">
    <div v-for="(stage, index) in stages" :key="stage.id" class="stage-timeline__row" :class="{ 'stage-timeline__row--active': index === activeIndex }">
      <StageThumbnail :stage="stage" :active="index === activeIndex" :media-url="stage.mediaId ? props.mediaUrls?.[stage.mediaId] : undefined" :media-filename="stage.mediaId ? props.mediaNames?.[stage.mediaId] : undefined" :status="status" :stage-phase="stagePhase" :interval-remaining="intervalRemaining" :paused="paused" :loading="loading" :presentation-started="presentationStarted" :candidate-display-ready="candidateDisplayReady" @select="$emit('select', index)" @start-presentation="$emit('startPresentation')" @start-timed="$emit('startTimed')" @start-response="$emit('startResponse')" @start-instruction-answer="$emit('startInstructionAnswer')" @stop-instruction-answer="$emit('stopInstructionAnswer')" @next="$emit('next')" @toggle="$emit('toggle')" @replay="$emit('replay')" />
      <SessionSummaryPanel v-if="index === activeIndex" class="stage-timeline__summary" :title="summaryTitle || stage.title" :stage-type="summaryStageType || stage.stageType" :elapsed="summaryElapsed" :remaining="summaryRemaining" :candidate-open="summaryCandidateOpen ?? false" :candidate-status="summaryCandidateStatus" />
    </div>
  </div>
</template>
