<script setup lang="ts">
import { computed, ref, toRef, watch } from 'vue'
import type { Stage } from '../../types/assessment'
import CaptionBlock from './CaptionBlock.vue'
import IntervalStatus from './IntervalStatus.vue'
import { useMediaPlayback } from '../../composables/useMediaPlayback'
import { splitCaptionSentences } from '../../utils/captionText'

const props = defineProps<{ stage: Stage; mediaUrl?: string; nextMediaUrl?: string; intervalMediaUrl?: string; stagePhase?: string; intervalRemaining?: number | null; intervalDuration?: number | null; lastFrameVisible?: boolean; mediaCommand?: string | null; mediaCommandSequence: number; candidate?: boolean; audible?: boolean; interactive?: boolean }>()
const emit = defineEmits<{ position: [position: number, duration: number | null]; ended: [] }>()
const video = ref<HTMLVideoElement | null>(null)
const standbyVideo = ref<HTMLVideoElement | null>(null)
const intervalStandbyVideo = ref<HTMLVideoElement | null>(null)
const mediaError = ref(false)
const captionPlaybackStarted = ref(false)
const intervalMediaActive = computed(() => (props.stagePhase === 'VIDEO_INTERVAL' || props.stagePhase === 'VIDEO_POST_INTERVAL_PAUSE') && Boolean(props.intervalMediaUrl))
const activeMediaUrl = computed(() => intervalMediaActive.value ? props.intervalMediaUrl : props.mediaUrl)
const mediaUrl = activeMediaUrl; const mediaCommand = toRef(props, 'mediaCommand'); const commandSequence = toRef(props, 'mediaCommandSequence'); const playbackRate = computed(() => intervalMediaActive.value ? 0.6 : 1)
const intervalVisible = computed(() => !props.candidate && (props.lastFrameVisible || props.intervalRemaining != null))
const playbackPosition = ref(0)
const allCaptionText = computed(() => props.stage.captionText || '')
const captionSentences = computed(() => splitCaptionSentences(allCaptionText.value))
const isCaptionHoldPhase = computed(() => props.stagePhase === 'VIDEO_INTERVAL' || props.stagePhase === 'VIDEO_POST_INTERVAL_PAUSE')
const displayedCaption = computed(() => { if (!captionSentences.value.length) return ''; if (intervalMediaActive.value || isCaptionHoldPhase.value) return captionSentences.value.join('\n'); if (!captionPlaybackStarted.value) return ''; const secondsPerSentence = Math.max(0.5, Math.min(60, props.stage.captionIntervalSeconds || 4)); const visibleCount = Math.min(captionSentences.value.length, Math.floor(Math.max(0, playbackPosition.value) / secondsPerSentence) + 1); return captionSentences.value.slice(0, visibleCount).join('\n') })
watch([() => props.stage.id, mediaUrl], () => { mediaError.value = false; playbackPosition.value = 0; captionPlaybackStarted.value = false })
watch(mediaCommand, (command) => { if (command === 'REPLAY') { playbackPosition.value = 0; captionPlaybackStarted.value = false } })
useMediaPlayback(video, mediaUrl, mediaCommand, commandSequence, (position, duration) => { playbackPosition.value = position; emit('position', position, duration) }, () => emit('ended'), standbyVideo, toRef(props, 'nextMediaUrl'), intervalStandbyVideo, toRef(props, 'intervalMediaUrl'), playbackRate, computed(() => !intervalMediaActive.value))
</script>

<template><div v-if="mediaUrl" class="video-stage" :class="{ 'video-stage--candidate': candidate }"><video ref="video" class="stage-video" :class="{ 'stage-video--candidate': candidate }" playsinline preload="auto" :loop="intervalMediaActive" :muted="!audible || intervalMediaActive" :volume="audible && !intervalMediaActive ? 1 : 0" :controls="!candidate && interactive !== false" :tabindex="!candidate && interactive !== false ? 0 : -1" :src="mediaUrl" @playing="captionPlaybackStarted = true" @contextmenu.prevent @error="mediaError = true" /><video ref="standbyVideo" v-if="nextMediaUrl" class="stage-video-preload" aria-hidden="true" tabindex="-1" muted playsinline preload="auto" /><video ref="intervalStandbyVideo" v-if="intervalMediaUrl" class="stage-video-preload" aria-hidden="true" tabindex="-1" muted playsinline preload="auto" /><v-alert v-if="mediaError" type="error" variant="tonal" class="mt-3">Unable to load this video. Check that the managed media file is available.</v-alert><CaptionBlock :text="displayedCaption" :candidate="candidate" /><IntervalStatus :visible="intervalVisible" :show-countdown="stage.showCountdown" :remaining="intervalRemaining" :duration="intervalDuration" /></div><div v-else class="stage-empty"><v-icon icon="mdi-video-off-outline" size="56" /><div>{{ stage.title }}</div><small>Media unavailable</small></div></template>
