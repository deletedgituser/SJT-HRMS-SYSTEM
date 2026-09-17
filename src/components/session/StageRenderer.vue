<script setup lang="ts">
import type { Stage } from '../../types/assessment'
import VideoStage from './VideoStage.vue'
import ResponseStage from './ResponseStage.vue'
import InstructionStage from './InstructionStage.vue'
import TimedStage from './TimedStage.vue'
import QuestionStage from './QuestionStage.vue'
defineProps<{ stage: Stage; responseRemaining?: number | null; intervalRemaining?: number | null; intervalDuration?: number | null; lastFrameVisible?: boolean; mediaUrl?: string; nextMediaUrl?: string; intervalMediaUrl?: string; mediaCommand?: string | null; mediaCommandSequence?: number; candidate?: boolean; audible?: boolean; interactive?: boolean; stagePhase?: string }>()
const emit = defineEmits<{ position: [position: number, duration: number | null]; ended: [] }>()
</script>
<template><VideoStage v-if="stage.stageType === 'VIDEO'" :stage="stage" :media-url="mediaUrl" :next-media-url="nextMediaUrl" :interval-media-url="intervalMediaUrl" :stage-phase="stagePhase" :interval-remaining="intervalRemaining" :interval-duration="intervalDuration" :last-frame-visible="lastFrameVisible" :media-command="mediaCommand" :media-command-sequence="mediaCommandSequence || 0" :candidate="candidate" :audible="audible" :interactive="interactive" @position="(position, duration) => emit('position', position, duration)" @ended="emit('ended')" /><ResponseStage v-else-if="stage.stageType === 'RESPONSE'" :stage="stage" :remaining="responseRemaining" :candidate="candidate" /><TimedStage v-else-if="stage.stageType === 'TIMED'" :stage="stage" :remaining="intervalRemaining" :duration="intervalDuration || stage.responseDurationSeconds" :waiting="stagePhase === 'TIMED_WAITING'" :candidate="candidate" /><QuestionStage v-else-if="stage.stageType === 'QUESTION'" :stage="stage" /><InstructionStage v-else :stage="stage" /></template>
