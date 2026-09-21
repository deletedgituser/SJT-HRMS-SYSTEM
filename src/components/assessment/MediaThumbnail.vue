<script setup lang="ts">
import { onBeforeUnmount, onMounted, ref, watch } from 'vue'
import type { MediaRecord } from '../../types/media'
import { mediaDebug } from '../../utils/mediaDiagnostics'

const props = withDefaults(defineProps<{
  media: MediaRecord
  mediaUrl?: string
  size?: 'small' | 'medium'
}>(), { size: 'medium' })
const root = ref<HTMLElement | null>(null)
const visible = ref(false)
const ready = ref(false)
const failed = ref(false)
const sourceUrl = ref<string>()
let observer: IntersectionObserver | undefined

function activate() {
  if (visible.value) return
  visible.value = true
  sourceUrl.value = props.mediaUrl
  mediaDebug('thumbnail became visible')
}

function observe() {
  if (typeof window === 'undefined' || !('IntersectionObserver' in window)) {
    activate()
    return
  }
  observer = new IntersectionObserver((entries) => {
    if (entries.some((entry) => entry.isIntersecting)) {
      activate()
      observer?.disconnect()
      observer = undefined
    }
  }, { rootMargin: '120px' })
  if (root.value) observer.observe(root.value)
}

function onReady() {
  ready.value = true
  mediaDebug('thumbnail ready')
}

function onError() {
  failed.value = true
  mediaDebug('thumbnail failed')
}

watch(() => props.mediaUrl, (url) => {
  if (!visible.value) return
  if (sourceUrl.value === url) return
  sourceUrl.value = url
  ready.value = false
  failed.value = false
})

onMounted(observe)
onBeforeUnmount(() => observer?.disconnect())
</script>

<template>
  <div ref="root" class="media-thumbnail" :class="[`media-thumbnail--${size}`, { 'media-thumbnail--ready': ready }]" :title="media.originalFilename">
    <v-icon v-if="media.mediaType === 'AUDIO'" icon="mdi-music-note" aria-hidden="true" />
    <v-icon v-else-if="!sourceUrl || failed" icon="mdi-video-off-outline" aria-hidden="true" />
    <video
      v-else
      :src="sourceUrl"
      muted
      playsinline
      :preload="visible ? 'metadata' : 'none'"
      :class="{ 'media-thumbnail__video--ready': ready }"
      tabindex="-1"
      aria-hidden="true"
      @loadedmetadata="onReady"
      @loadeddata="onReady"
      @error="onError"
    />
  </div>
</template>
