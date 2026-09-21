<script setup lang="ts">
import { computed, ref, toRef } from 'vue'
import type { Stage } from '../../types/assessment'
import CaptionBlock from './CaptionBlock.vue'
import IntervalStatus from './IntervalStatus.vue'
import CircularCountdown from './CircularCountdown.vue'
import { useMediaPlayback } from '../../composables/useMediaPlayback'

const props = defineProps<{ stage: Stage; mediaUrl?: string; nextMediaUrl?: string; intervalMediaUrl?: string; stagePhase?: string; intervalRemaining?: number | null; intervalDuration?: number | null; lastFrameVisible?: boolean; mediaCommand?: string | null; mediaCommandSequence: number; candidate?: boolean; audible?: boolean; interactive?: boolean; allowEndedReport?: boolean; loopOnly?: boolean; presentationText?: string; instructionAnswerText?: string }>()
const emit = defineEmits<{ position: [stageId: string, position: number, duration: number | null]; ended: [] }>()
const mainVideo = ref<HTMLVideoElement | null>(null)
const nextVideo = ref<HTMLVideoElement | null>(null)
const intervalVideo = ref<HTMLVideoElement | null>(null)
const mediaError = ref(false)
const intervalMediaActive = computed(() => (props.stagePhase === 'VIDEO_INTERVAL' || props.stagePhase === 'VIDEO_POST_INTERVAL_PAUSE') && Boolean(props.intervalMediaUrl))
const intervalVisible = computed(() => !props.candidate && (props.lastFrameVisible || props.intervalRemaining != null))
const showIntervalCaption = computed(() => props.stagePhase === 'VIDEO_INTERVAL')
const instructionAnswerActive = computed(() => Boolean(props.loopOnly) && props.stagePhase === 'INSTRUCTION_RESPONSE_INTERVAL')
const instructionTimedActive = computed(() => Boolean(props.loopOnly) && props.stagePhase === 'INSTRUCTION_TIMED_INTERVAL')
const displayedCaption = computed(() => {
  if (props.loopOnly) return instructionAnswerActive.value ? (props.instructionAnswerText ?? '') : (props.presentationText ?? props.stage.instructionText ?? '')
  return showIntervalCaption.value ? props.stage.captionText.replace(/\r\n?/g, '\n').trim() : ''
})
const { activeSlot } = useMediaPlayback(
  mainVideo,
  computed(() => props.stage.id),
  toRef(props, 'mediaUrl'),
  toRef(props, 'mediaCommand'),
  toRef(props, 'mediaCommandSequence'),
  (stageId, position, duration) => emit('position', stageId, position, duration),
  () => emit('ended'),
  nextVideo,
  toRef(props, 'nextMediaUrl'),
  intervalVideo,
  toRef(props, 'intervalMediaUrl'),
  intervalMediaActive,
  computed(() => intervalMediaActive.value ? 0.8 : 1),
  computed(() => Boolean(props.audible)),
  computed(() => Boolean(props.candidate) && props.allowEndedReport !== false && !intervalMediaActive.value && !props.loopOnly),
  computed(() => Boolean(props.loopOnly)),
)

function markError() { if (activeSlot.value === 'main') mediaError.value = true }
</script>

<template>
  <div v-if="mediaUrl || intervalMediaUrl" class="video-stage" :class="{ 'video-stage--candidate': candidate }">
    <video ref="mainVideo" class="stage-video stage-video--slot" :class="{ 'stage-video--candidate': candidate, 'stage-video--active': activeSlot === 'main' }" playsinline preload="auto" :loop="Boolean(loopOnly)" :muted="activeSlot !== 'main' || !audible || loopOnly" :volume="activeSlot === 'main' && audible && !loopOnly ? 1 : 0" :controls="activeSlot === 'main' && !candidate && interactive !== false && !loopOnly" :tabindex="activeSlot === 'main' && !candidate && interactive !== false && !loopOnly ? 0 : -1" @contextmenu.prevent @error="markError" />
    <video ref="nextVideo" class="stage-video stage-video--slot" :class="{ 'stage-video--candidate': candidate, 'stage-video--active': activeSlot === 'next' }" aria-hidden="true" tabindex="-1" muted playsinline preload="auto" />
    <video ref="intervalVideo" class="stage-video stage-video--slot" :class="{ 'stage-video--candidate': candidate, 'stage-video--active': activeSlot === 'interval' }" aria-hidden="true" tabindex="-1" muted playsinline preload="auto" />
    <v-alert v-if="mediaError" type="error" variant="tonal" class="mt-3">Unable to load this video. Check that the managed media file is available.</v-alert>
    <CaptionBlock :text="displayedCaption" :candidate="candidate" :interval="showIntervalCaption" />
    <IntervalStatus :visible="intervalVisible" :show-countdown="stage.showCountdown" :remaining="intervalRemaining" :duration="intervalDuration" />
    <div v-if="instructionAnswerActive" class="instruction-answer-countdown"><CircularCountdown :remaining="intervalRemaining" :duration="intervalDuration || stage.responseDurationSeconds" :waiting="false" /></div>
    <div v-else-if="instructionTimedActive" class="instruction-timed-countdown"><CircularCountdown :size="candidate ? 180 : 140" :remaining="intervalRemaining" :duration="intervalDuration || stage.instructionDurationSeconds" :waiting="false" /></div>
  </div>
  <div v-else class="stage-empty"><v-icon icon="mdi-video-off-outline" size="56" /><div>{{ stage.title }}</div><small>Media unavailable</small></div>
</template>
