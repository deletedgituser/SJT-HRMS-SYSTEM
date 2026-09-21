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
const introCharacters = Array.from('Simulation Exercise')
const completionCharacters = Array.from('Simulation complete.')
const media = ref<Record<string, string>>({})
const statusVideoUrl = ref<string | null>(null)
const message = ref('')
const initializing = ref(true)
let initializationToken = 0
const stage = computed(() => assessment.stages[session.snapshot.currentStageIndex])
const mediaUrl = computed(() => { const id = stage.value?.stageType === 'INSTRUCTION' ? stage.value.instructionMediaId : stage.value?.mediaId; return id ? media.value[id] : undefined })
const nextMediaUrl = computed(() => {
  const next = assessment.stages[session.snapshot.currentStageIndex + 1]
  return next?.mediaId ? media.value[next.mediaId] : undefined
})
const intervalMediaUrl = computed(() => stage.value?.intervalMediaId ? media.value[stage.value.intervalMediaId] : undefined)
async function loadStatusVideo(kind: 'SIMULATION_EXERCISE' | 'SIMULATION_COMPLETE', token: number, sessionId: string) {
  try {
    const url = await mediaService.builtinPresentationUrl(kind)
    if (token === initializationToken && route.query.sessionId === sessionId && session.snapshot.candidateWindowOpen) {
      statusVideoUrl.value = url
    }
  } catch {
    // The bundled video is optional at runtime; the accessible text fallback remains available.
  }
}
async function initialize(reason: 'initial' | 'route' | 'reopen' | 'retry' = 'initial') {
  const token = ++initializationToken
  let completed = false
  const isCurrent = (sessionId: string) => token === initializationToken
    && route.query.sessionId === sessionId
    && session.snapshot.candidateWindowOpen
  const isStale = (sessionId: string) => {
    if (isCurrent(sessionId)) return false
    if (import.meta.env.DEV) console.debug('[sjt-dev] candidate initialization ignored as stale')
    return true
  }
  initializing.value = true
  message.value = ''
  media.value = {}
  statusVideoUrl.value = null
  if (reason === 'reopen' && import.meta.env.DEV) console.debug('[sjt-dev] candidate reopen initialization started')
  try {
    const sessionId = typeof route.query.sessionId === 'string' ? route.query.sessionId : undefined
    if (!sessionId) throw new Error('Invalid candidate session.')
    await session.subscribe(sessionId)
    if (!session.snapshot.candidateWindowOpen) return
    if (isStale(sessionId)) return
    if (!session.snapshot.assessmentId) throw new Error('Candidate session is unavailable.')
    await loadStatusVideo(session.snapshot.status === 'COMPLETED' ? 'SIMULATION_COMPLETE' : 'SIMULATION_EXERCISE', token, sessionId)
    if (isStale(sessionId)) return
    if (session.snapshot.status === 'COMPLETED') {
      await session.candidateReady(sessionId)
      if (isStale(sessionId)) return
      completed = true
      return
    }
    await assessment.open(session.snapshot.assessmentId)
    if (isStale(sessionId)) return
    if (!assessment.selected) throw new Error('Candidate assessment is unavailable.')
    const records = await mediaService.list(session.snapshot.assessmentId)
    if (isStale(sessionId)) return
    const mediaIds = new Set(assessment.stages.flatMap((item) => [item.mediaId, item.intervalMediaId, item.instructionMediaId]).filter((value): value is string => Boolean(value)))
    for (const record of records) {
      if (!mediaIds.has(record.id)) continue
      if (isStale(sessionId)) return
      const url = await mediaService.assetUrl(record.id)
      if (isStale(sessionId)) return
      media.value[record.id] = url
    }
    await nextTick()
    if (isStale(sessionId)) return
    await session.candidateReady(sessionId)
    if (isStale(sessionId)) return
    completed = true
  } catch (cause) {
    if (token !== initializationToken) return
    const safeMessage = displayError(cause)
    message.value = safeMessage === 'Unable to complete the requested action.'
      ? 'Candidate display unavailable. The operator can retry or close this window.'
      : safeMessage
  } finally {
    if (token === initializationToken) initializing.value = false
    if (reason === 'reopen' && completed && token === initializationToken && import.meta.env.DEV) {
      console.debug('[sjt-dev] candidate reopen initialization completed')
    }
  }
}

onMounted(() => { void initialize('initial') })
watch(() => route.query.sessionId, () => { void initialize('route') })
watch(() => session.snapshot.status, (status) => {
  if (status !== 'COMPLETED' || !session.snapshot.candidateWindowOpen) return
  statusVideoUrl.value = null
  const sessionId = typeof route.query.sessionId === 'string' ? route.query.sessionId : undefined
  if (sessionId) void loadStatusVideo('SIMULATION_COMPLETE', initializationToken, sessionId)
})
watch(
  () => [session.snapshot.candidateWindowOpen, session.snapshot.candidateDisplayReady] as const,
  ([windowOpen, displayReady], [previousWindowOpen]) => {
    if (windowOpen && !displayReady && previousWindowOpen === false) {
      void initialize('reopen')
    }
  },
)
onUnmounted(() => { initializationToken++; session.dispose() })
</script>

<template>
  <div class="candidate-display">
    <div v-if="initializing" class="candidate-intro" aria-live="polite"><video v-if="statusVideoUrl" class="candidate-status-video" :src="statusVideoUrl" autoplay muted loop playsinline preload="auto" aria-label="Simulation Exercise" @error="statusVideoUrl = null" /><div v-else class="candidate-status-title candidate-intro__title" aria-label="Simulation Exercise"><span v-for="(character, index) in introCharacters" :key="`${character}-${index}`" aria-hidden="true" :style="{ '--wave-index': index }">{{ character }}</span></div></div>
    <div v-else-if="message" class="candidate-state text-h3">
      {{ message }}
      <v-btn class="d-block mx-auto mt-6" variant="outlined" @click="initialize('retry')">Retry</v-btn>
    </div>
    <div v-else-if="session.snapshot.status === 'IDLE' || session.snapshot.status === 'PREPARED'" class="candidate-intro" aria-live="polite"><video v-if="statusVideoUrl" class="candidate-status-video" :src="statusVideoUrl" autoplay muted loop playsinline preload="auto" aria-label="Simulation Exercise" @error="statusVideoUrl = null" /><div v-else class="candidate-status-title candidate-intro__title" aria-label="Simulation Exercise"><span v-for="(character, index) in introCharacters" :key="`${character}-${index}`" aria-hidden="true" :style="{ '--wave-index': index }">{{ character }}</span></div></div>
    <div v-else-if="session.snapshot.status === 'INTERRUPTED'" class="candidate-state text-h3">This session was interrupted.</div>
    <div v-else-if="session.snapshot.status === 'COMPLETED'" class="candidate-intro" aria-live="polite"><video v-if="statusVideoUrl" class="candidate-status-video" :src="statusVideoUrl" autoplay muted loop playsinline preload="auto" aria-label="Simulation complete." @error="statusVideoUrl = null" /><div v-else class="candidate-status-title candidate-intro__title" aria-label="Simulation complete."><span v-for="(character, index) in completionCharacters" :key="`complete-${character}-${index}`" aria-hidden="true" :style="{ '--wave-index': index }">{{ character }}</span></div></div>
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
      allow-ended-report
      @ended="session.ended"
      candidate
    />
    <div v-else class="candidate-state text-h3">Waiting for stage…</div>
  </div>
</template>
