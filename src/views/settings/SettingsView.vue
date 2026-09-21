<script setup lang="ts">
import { computed, onMounted, reactive, ref } from 'vue'
import { open } from '@tauri-apps/plugin-dialog'
import { useSettingsStore } from '../../stores/settings'
import { DEFAULT_DURATION_SECONDS } from '../../types/settings'
import { sessionService } from '../../services/sessionService'
import type { DisplayInfo } from '../../types/session'
import PageHeader from '../../components/layout/PageHeader.vue'
import LoadingState from '../../components/feedback/LoadingState.vue'
import { useTransientFeedback } from '../../composables/useTransientFeedback'
import { settingsService } from '../../services/settingsService'

const store = useSettingsStore()
const message = useTransientFeedback().message
const error = useTransientFeedback().message
const displays = ref<DisplayInfo[]>([])
const audioOutput = ref({ available: false, deviceName: null as string | null })
const form = reactive({ defaultResponseDuration: DEFAULT_DURATION_SECONDS, defaultStartCue: 'PING', defaultEndCue: 'PING', autoContinue: true, preferredDisplayId: null as string | null, fullscreen: false, showCountdown: true, mediaRoot: '', developerMode: false })
const cueName = ref('')
const cueError = useTransientFeedback().message
const cueMessage = useTransientFeedback().message
const cueItems = computed(() => [...store.builtInCues.map((cue) => ({ title: cue.label, value: cue.value })), ...store.cues.map((cue) => ({ title: cue.displayName, value: `CUSTOM:${cue.id}` }))])

onMounted(async () => { try { await store.load(); displays.value = await sessionService.displays(); audioOutput.value = await settingsService.audioOutputStatus(); if (store.settings) Object.assign(form, store.settings) } catch (cause) { error.value = (cause as Error).message } })
async function save() { message.value = ''; error.value = ''; try { await store.save({ ...form }); message.value = 'Settings saved successfully.' } catch (cause) { error.value = (cause as Error).message } }
async function addCue() { cueError.value = ''; cueMessage.value = ''; if (!cueName.value.trim()) { cueError.value = 'Enter a name for this cue.'; return } const selected = await open({ multiple: false, filters: [{ name: 'Audio', extensions: ['wav', 'mp3', 'ogg', 'webm'] }] }); if (typeof selected !== 'string') return; try { await store.addCue(selected, cueName.value.trim()); cueName.value = ''; cueMessage.value = 'Cue audio added.' } catch (cause) { cueError.value = (cause as Error).message } }
async function removeCue(id: string) { cueError.value = ''; try { await store.removeCue(id); cueMessage.value = 'Cue audio removed.' } catch (cause) { cueError.value = (cause as Error).message } }
async function testCue() { cueError.value = ''; try { await settingsService.testCueAudio(); cueMessage.value = 'Test cue sent to the current Windows default output.' } catch (cause) { cueError.value = (cause as Error).message } }
</script>

<template>
  <PageHeader title="Settings" description="Manage playback, display, and application preferences." />
  <LoadingState v-if="store.loading && !store.settings" label="Loading settings…" />
  <template v-else>
    <v-alert v-if="error" type="error" variant="tonal" class="mb-4">{{ error }}</v-alert>
    <v-alert v-if="message" type="success" variant="tonal" class="mb-4">{{ message }}</v-alert>
    <v-row>
      <v-col cols="12" md="6">
        <v-card class="pa-6"><div class="text-h6 mb-4">Playback</div><v-text-field v-model.number="form.defaultResponseDuration" type="number" min="1" label="Default response duration (seconds)" /><v-select v-model="form.defaultStartCue" label="Start cue" :items="cueItems" item-title="title" item-value="value" /><v-select v-model="form.defaultEndCue" label="End cue" :items="cueItems" item-title="title" item-value="value" /><v-switch v-model="form.autoContinue" label="Automatically continue" /><v-divider class="my-4" /><div class="text-subtitle-1">Cue output</div><div class="text-body-2 mb-2">{{ audioOutput.available ? `Current cue output: ${audioOutput.deviceName || 'Windows default device'}` : 'No Windows default audio output detected.' }}</div><div class="text-body-2 text-medium-emphasis mb-3">Cue audio follows the Windows default playback device. To play cues through HDMI, set the HDMI device as the Windows default output.</div><v-btn variant="outlined" color="primary" @click="testCue">Test cue</v-btn></v-card>
        <v-card class="pa-6 mt-5"><div class="text-h6 mb-2">Cue audio</div><div class="text-body-2 text-medium-emphasis mb-4">Built-in cues are included in the application. Add reusable custom cues for stage editing.</div><v-list density="compact"><v-list-item v-for="cue in store.builtInCues" :key="cue.value" :title="cue.label" subtitle="Built-in cue"><template #prepend><v-icon icon="mdi-volume-high" /></template></v-list-item></v-list><v-alert v-if="cueError" type="error" variant="tonal" class="mb-3">{{ cueError }}</v-alert><v-alert v-if="cueMessage" type="success" variant="tonal" class="mb-3">{{ cueMessage }}</v-alert><v-text-field v-model="cueName" label="Custom cue name" /><v-btn color="primary" variant="outlined" @click="addCue"><v-icon start icon="mdi-upload" />Add audio cue</v-btn><v-list v-if="store.cues.length" class="mt-3"><v-list-item v-for="cue in store.cues" :key="cue.id" :title="cue.displayName" :subtitle="cue.originalFilename"><template #append><v-btn icon="mdi-delete-outline" variant="text" aria-label="Remove cue audio" @click="removeCue(cue.id)" /></template></v-list-item></v-list><div v-else class="text-body-2 text-medium-emphasis mt-3">No custom cue audio has been added.</div></v-card>
      </v-col>
      <v-col cols="12" md="6"><v-card class="pa-6"><div class="text-h6 mb-4">Display</div><v-select v-model="form.preferredDisplayId" label="Preferred candidate display" :items="displays" item-title="name" item-value="id" clearable /><v-switch v-model="form.fullscreen" label="Candidate fullscreen" /><v-switch v-model="form.showCountdown" label="Show response countdown" /><v-divider class="my-4" /><div class="text-h6 mb-4">Application</div><v-text-field v-model="form.mediaRoot" label="Managed media storage" readonly hint="Media is managed inside the application data directory." persistent-hint /><v-switch v-model="form.developerMode" label="Developer/test mode" /><v-alert v-if="form.developerMode" type="warning" variant="tonal" class="mb-4">Developer mode changes timing for local testing only.</v-alert><v-btn color="primary" :loading="store.loading" @click="save">Save settings</v-btn></v-card></v-col>
    </v-row>
  </template>
</template>
