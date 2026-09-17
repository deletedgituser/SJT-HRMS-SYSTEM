<script setup lang="ts">
import { computed, nextTick, onMounted, onUnmounted, ref, watch } from 'vue'
import { useRoute } from 'vue-router'
import { useAssessmentStore } from '../../stores/assessment'
import { mediaService } from '../../services/mediaService'
import { useSessionStore } from '../../stores/session'
import StageRenderer from '../../components/session/StageRenderer.vue'
import { displayError } from '../../services/errorMapper'

const route = useRoute()
const session = useSessionStore()
const assessment = useAssessmentStore()
const media = ref<Record<string, string>>({})
const message = ref('')
const initializing = ref(true)
const stage = computed(() => assessment.stages[session.snapshot.currentStageIndex])
const mediaUrl = computed(() => stage.value?.mediaId ? media.value[stage.value.mediaId] : undefined)
const nextMediaUrl = computed(() => {
  const next = assessment.stages[session.snapshot.currentStageIndex + 1]
  return next?.mediaId ? media.value[next.mediaId] : undefined
})
const intervalMediaUrl = computed(() => stage.value?.intervalMediaId ? media.value[stage.value.intervalMediaId] : undefined)

async function initialize() {
  initializing.value = true
  message.value = ''
  media.value = {}
  try {
    const sessionId = typeof route.query.sessionId === 'string' ? route.query.sessionId : undefined
    if (!sessionId) throw new Error('Invalid candidate session.')
    await session.subscribe(sessionId)
    if (!session.snapshot.assessmentId) throw new Error('Candidate session is unavailable.')
    await assessment.open(session.snapshot.assessmentId)
    if (!assessment.selected) throw new Error('Candidate assessment is unavailable.')
    const records = await mediaService.list(session.snapshot.assessmentId)
    const mediaIds = new Set(assessment.stages.flatMap((item) => [item.mediaId, item.intervalMediaId]).filter((value): value is string => Boolean(value)))
    for (const record of records) {
      if (mediaIds.has(record.id)) media.value[record.id] = await mediaService.assetUrl(record.id)
    }
    await nextTick()
    await session.candidateReady(sessionId)
  } catch (cause) {
    const safeMessage = displayError(cause)
    message.value = safeMessage === 'Unable to complete the requested action.'
      ? 'Candidate display unavailable. The operator can retry or close this window.'
      : safeMessage
  } finally {
    initializing.value = false
  }
}

onMounted(initialize)
watch(() => route.query.sessionId, () => { void initialize() })
onUnmounted(() => session.dispose())
</script>

<template>
  <div class="candidate-display">
    <div v-if="initializing" class="candidate-state text-h3">Preparing candidate display…</div>
    <div v-else-if="message" class="candidate-state text-h3">
      {{ message }}
      <v-btn class="d-block mx-auto mt-6" variant="outlined" @click="initialize">Retry</v-btn>
    </div>
    <div v-else-if="session.snapshot.status === 'IDLE' || session.snapshot.status === 'PREPARED'" class="candidate-state text-h3">Waiting for presentation…</div>
    <div v-else-if="session.snapshot.status === 'INTERRUPTED'" class="candidate-state text-h3">This session was interrupted.</div>
    <div v-else-if="session.snapshot.status === 'COMPLETED'" class="candidate-state text-h3">Session complete.</div>
    <StageRenderer
      v-else-if="stage"
      :stage="stage"
      :stage-phase="session.snapshot.stagePhase"
      :response-remaining="session.snapshot.responseRemainingSeconds"
      :interval-remaining="session.snapshot.intervalRemainingSeconds"
      :interval-duration="session.snapshot.intervalDurationSeconds"
      :last-frame-visible="session.snapshot.lastFrameVisible"
      :media-command="session.snapshot.mediaCommand"
      :media-command-sequence="session.snapshot.mediaCommandSequence"
      :media-url="mediaUrl"
      :next-media-url="nextMediaUrl"
      :interval-media-url="intervalMediaUrl"
      :audible="true"
      candidate
    />
    <div v-else class="candidate-state text-h3">Waiting for stage…</div>
  </div>
</template>
