<script setup lang="ts">
import { onMounted, onUnmounted, computed, reactive, ref } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { useAssessmentStore } from '../../stores/assessment'
import { usePreviewPlayback } from '../../composables/usePreviewPlayback'
import { mediaService } from '../../services/mediaService'
import StageRenderer from '../../components/session/StageRenderer.vue'
import StageTimeline from '../../components/session/StageTimeline.vue'

const route = useRoute(); const router = useRouter(); const assessmentStore = useAssessmentStore(); const preview = usePreviewPlayback(); const mediaUrls = reactive<Record<string, string>>({}); const loading = ref(true); const error = ref(''); const stage = computed(() => preview.current)
onMounted(async () => { const id = String(route.params.id); try { await assessmentStore.open(id); if (!assessmentStore.selected) { error.value = 'The requested assessment was not found.'; return } preview.open(assessmentStore.selected, assessmentStore.stages); for (const media of await mediaService.list(id)) mediaUrls[media.id] = await mediaService.assetUrl(media.id) } catch { error.value = 'Unable to load assessment preview.' } finally { loading.value = false } })
onUnmounted(() => preview.clear())
const mediaUrl = computed(() => { const id = stage.value?.stageType === 'INSTRUCTION' ? stage.value.instructionMediaId : stage.value?.mediaId; return id ? mediaUrls[id] : undefined })
const nextMediaUrl = computed(() => { const next = preview.stages[preview.index + 1]; return next?.mediaId ? mediaUrls[next.mediaId] : undefined })
const intervalMediaUrl = computed(() => stage.value?.intervalMediaId ? mediaUrls[stage.value.intervalMediaId] : undefined)
</script>

<template>
  <div class="page-header d-flex justify-space-between align-start ga-4 mb-6"><div><div class="text-overline text-primary">PREVIEW MODE</div><h1 class="text-h4">{{ preview.assessment?.title || 'Assessment preview' }}</h1><p class="text-body-2 text-medium-emphasis mt-2">Preview does not create a session or save events.</p></div><v-btn variant="text" @click="router.back()">Back to editor</v-btn></div>
  <v-progress-circular v-if="loading" indeterminate color="primary" />
  <v-alert v-else-if="error" type="error" variant="tonal">{{ error }}</v-alert>
  <v-row v-else-if="stage"><v-col cols="12" md="8"><v-card class="pa-3"><StageRenderer :stage="stage" :media-url="mediaUrl" :next-media-url="nextMediaUrl" :interval-media-url="intervalMediaUrl" :audible="false" /></v-card></v-col><v-col cols="12" md="4"><v-card class="pa-4"><StageTimeline :stages="preview.stages" :active-index="preview.index" @select="preview.goTo" /><div class="d-flex justify-center ga-2 mt-5"><v-btn icon="mdi-skip-previous" aria-label="Previous" @click="preview.previous" /><v-btn icon="mdi-replay" aria-label="Replay" @click="preview.replay" /><v-btn icon="mdi-skip-next" aria-label="Next" @click="preview.next" /></div></v-card></v-col></v-row>
  <v-alert v-else type="info" variant="tonal">This assessment has no stages to preview.</v-alert>
</template>
