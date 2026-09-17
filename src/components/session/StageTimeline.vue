<script setup lang="ts">
import type { Stage } from '../../types/assessment'
import StageThumbnail from './StageThumbnail.vue'

const props = defineProps<{ stages: Stage[]; activeIndex: number; mediaUrls?: Record<string, string>; mediaNames?: Record<string, string>; status?: string; stagePhase?: string; intervalRemaining?: number | null; paused?: boolean; loading?: boolean; presentationStarted?: boolean; candidateDisplayReady?: boolean }>()
defineEmits<{ select: [index: number]; startPresentation: []; startTimed: []; startResponse: []; next: []; toggle: []; replay: [] }>()
</script>

<template>
  <div class="stage-timeline" role="list" aria-label="Assessment stages">
    <StageThumbnail v-for="(stage, index) in stages" :key="stage.id" :stage="stage" :active="index === activeIndex" :media-url="stage.mediaId ? props.mediaUrls?.[stage.mediaId] : undefined" :media-filename="stage.mediaId ? props.mediaNames?.[stage.mediaId] : undefined" :status="status" :stage-phase="stagePhase" :interval-remaining="intervalRemaining" :paused="paused" :loading="loading" :presentation-started="presentationStarted" :candidate-display-ready="candidateDisplayReady" @select="$emit('select', index)" @start-presentation="$emit('startPresentation')" @start-timed="$emit('startTimed')" @start-response="$emit('startResponse')" @next="$emit('next')" @toggle="$emit('toggle')" @replay="$emit('replay')" />
  </div>
</template>
