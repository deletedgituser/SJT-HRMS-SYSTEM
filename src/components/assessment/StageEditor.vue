<script setup lang="ts">
import { computed, reactive, ref, watch } from 'vue'
import type { StageRequest, StageType } from '../../types/assessment'
import type { MediaRecord } from '../../types/media'
import type { BuiltInCue, CueAudio } from '../../types/settings'
import StageTypeSelector from './StageTypeSelector.vue'
import MediaPicker from './MediaPicker.vue'
import { validateStageRequest } from '../../validation/stageValidation'
import { useSettingsStore } from '../../stores/settings'

const props = defineProps<{ modelValue: StageRequest; media: MediaRecord[]; cues?: CueAudio[]; builtInCues?: BuiltInCue[]; loading?: boolean }>()
const emit = defineEmits<{ save: [value: StageRequest]; cancel: []; importIntervalMedia: [value: StageRequest] }>()
const settingsStore = useSettingsStore()
let form = reactive<StageRequest>({ ...props.modelValue })
const formError = ref('')
watch(() => props.modelValue, (value) => Object.assign(form, value), { deep: true })
const intervalMinutes = computed({ get: () => Math.floor((form.intervalDurationSeconds || 0) / 60), set: (value: number) => { form.intervalDurationSeconds = Math.max(0, value || 0) * 60 + (form.intervalDurationSeconds || 0) % 60 } })
const intervalSeconds = computed({ get: () => (form.intervalDurationSeconds || 0) % 60, set: (value: number) => { form.intervalDurationSeconds = Math.max(0, intervalMinutes.value) * 60 + Math.min(59, Math.max(0, value || 0)) } })
const timedMinutes = computed({ get: () => Math.floor((form.responseDurationSeconds || 0) / 60), set: (value: number) => { form.responseDurationSeconds = Math.max(0, value || 0) * 60 + (form.responseDurationSeconds || 0) % 60 } })
const timedSeconds = computed({ get: () => (form.responseDurationSeconds || 0) % 60, set: (value: number) => { form.responseDurationSeconds = Math.max(0, timedMinutes.value) * 60 + Math.min(59, Math.max(0, value || 0)) } })
const intervalEnabled = computed({ get: () => Boolean(form.intervalDurationSeconds), set: (enabled: boolean) => { form.intervalDurationSeconds = enabled ? Math.max(60, form.intervalDurationSeconds || 60) : undefined } })
const reminderDurationSeconds = computed(() => {
  if (form.stageType === 'TIMED') return form.responseDurationSeconds || undefined
  return undefined
})
const reminderOptions = [{ secondsRemaining: 300, cueName: 'REMINDER_FIVE_MINUTES', label: '5 minutes remaining' }, { secondsRemaining: 240, cueName: 'REMINDER_FOUR_MINUTES', label: '4 minutes remaining' }, { secondsRemaining: 180, cueName: 'REMINDER_THREE_MINUTES', label: '3 minutes remaining' }, { secondsRemaining: 120, cueName: 'REMINDER_TWO_MINUTES', label: '2 minutes remaining' }]
const cueItems = computed(() => [...(props.builtInCues || settingsStore.builtInCues).map((cue) => ({ title: cue.label, value: cue.value })), ...(props.cues || settingsStore.cues).map((cue) => ({ title: cue.displayName, value: `CUSTOM:${cue.id}` }))])
function hasReminder(seconds: number) { return form.intervalReminders?.some((reminder) => reminder.secondsRemaining === seconds) ?? false }
function reminderCue(seconds: number, fallback: string) { return form.intervalReminders?.find((reminder) => reminder.secondsRemaining === seconds)?.cueName || fallback }
function toggleReminder(seconds: number, cueName: string, enabled: boolean) { const reminders = [...(form.intervalReminders || [])].filter((reminder) => reminder.secondsRemaining !== seconds); if (enabled) reminders.push({ secondsRemaining: seconds, cueName }); form.intervalReminders = reminders }
function setReminderCue(seconds: number, cueName: string) { const reminders = [...(form.intervalReminders || [])]; const reminder = reminders.find((item) => item.secondsRemaining === seconds); if (reminder) reminder.cueName = cueName; form.intervalReminders = reminders }
function reminderIsAvailable(seconds: number) { const duration = reminderDurationSeconds.value; return duration != null && seconds < duration }
function draftForImport(): StageRequest { return JSON.parse(JSON.stringify(form)) as StageRequest }
function save() {
  formError.value = ''
  const title = form.title.trim()
  const validReminders = (form.intervalReminders || []).filter((reminder) => reminderIsAvailable(reminder.secondsRemaining))
  const validationError = validateStageRequest({ ...form, intervalReminders: validReminders })
  if (validationError) { formError.value = validationError; return }
  const normalized: StageRequest = {
    stageType: form.stageType,
    title,
    instructionText: form.instructionText?.replace(/\r\n?/g, '\n').trim(),
    mediaId: form.stageType === 'VIDEO' ? form.mediaId : undefined,
    intervalMediaId: form.stageType === 'VIDEO' && intervalEnabled.value ? form.intervalMediaId : undefined,
    responseDurationSeconds: ['TIMED', 'RESPONSE'].includes(form.stageType) ? form.responseDurationSeconds : undefined,
    startCue: form.startCue,
    endCue: form.endCue,
    showCountdown: form.showCountdown,
    autoContinue: form.autoContinue,
    captionText: form.stageType === 'VIDEO' ? form.captionText?.replace(/\r\n?/g, '\n').trim() : undefined,
    captionIntervalSeconds: form.stageType === 'VIDEO' ? form.captionIntervalSeconds ?? 4 : undefined,
    intervalDurationSeconds: form.stageType === 'VIDEO' ? form.intervalDurationSeconds : undefined,
    intervalStartCue: form.stageType === 'VIDEO' ? form.intervalStartCue : undefined,
    intervalEndCue: form.stageType === 'VIDEO' ? form.intervalEndCue : undefined,
    intervalReminders: form.stageType === 'TIMED' ? validReminders : [],
    requiresOperatorStart: form.requiresOperatorStart,
  }
  emit('save', normalized)
}
</script>

<template>
  <v-card class="pa-5">
    <div class="text-h6 mb-4">Stage details</div>
    <v-alert v-if="formError" type="error" variant="tonal" class="mb-4">{{ formError }}</v-alert>
    <StageTypeSelector :model-value="form.stageType" @update:model-value="form.stageType = $event as StageType" />
    <v-text-field v-model="form.title" label="Title" required />
    <MediaPicker v-if="form.stageType === 'VIDEO'" v-model="form.mediaId" :media="media" />
    <v-textarea v-if="form.stageType === 'VIDEO'" v-model="form.captionText" label="Caption below video" rows="4" hint="Paste the complete caption. Sentences appear cumulatively during playback." persistent-hint />
    <v-text-field v-if="form.stageType === 'VIDEO'" v-model.number="form.captionIntervalSeconds" type="number" min="0.5" max="60" step="0.5" label="Seconds per sentence" hint="Default: 4 seconds. This controls presentation only." persistent-hint />
    <v-switch v-if="form.stageType === 'VIDEO'" v-model="intervalEnabled" label="Add interviewer answer interval" />
    <v-row v-if="form.stageType === 'VIDEO' && intervalEnabled">
      <v-col cols="6"><v-text-field v-model.number="intervalMinutes" type="number" min="0" label="Minutes" /></v-col>
      <v-col cols="6"><v-text-field v-model.number="intervalSeconds" type="number" min="0" max="59" label="Seconds" /></v-col>
    </v-row>
    <template v-if="form.stageType === 'VIDEO' && intervalEnabled">
      <v-select v-model="form.intervalStartCue" label="Interval start cue" :items="cueItems" item-title="title" item-value="value" />
      <v-select v-model="form.intervalEndCue" label="Interval end cue" :items="cueItems" item-title="title" item-value="value" />
      <v-select v-model="form.intervalMediaId" label="Interval waiting video (optional)" :items="[{ title: 'No waiting video', value: undefined }, ...media.filter((item) => item.mediaType === 'VIDEO').map((item) => ({ title: item.originalFilename, value: item.id }))]" clearable />
      <v-btn variant="outlined" size="small" class="mb-2" @click="emit('importIntervalMedia', draftForImport())"><v-icon start icon="mdi-upload" />Import waiting video</v-btn>
    </template>
    <template v-if="form.stageType === 'TIMED'">
      <div class="text-subtitle-2 mt-2">Spoken reminders</div>
      <div v-for="option in reminderOptions" :key="option.secondsRemaining" class="d-flex align-center ga-2"><v-checkbox :model-value="hasReminder(option.secondsRemaining)" :disabled="!reminderIsAvailable(option.secondsRemaining)" :label="option.label" hide-details @update:model-value="toggleReminder(option.secondsRemaining, reminderCue(option.secondsRemaining, option.cueName), Boolean($event))" /><v-select v-if="hasReminder(option.secondsRemaining)" :model-value="reminderCue(option.secondsRemaining, option.cueName)" :items="cueItems" item-title="title" item-value="value" density="compact" hide-details @update:model-value="setReminderCue(option.secondsRemaining, $event)" /></div>
    </template>
    <v-textarea v-if="form.stageType === 'QUESTION'" v-model="form.instructionText" label="Question text (optional)" rows="4" hint="The stage title is used when this is empty." persistent-hint />
    <v-textarea v-if="form.stageType === 'INSTRUCTION'" v-model="form.instructionText" label="Instruction text (optional)" rows="4" />
    <v-textarea v-if="form.stageType === 'TIMED'" v-model="form.instructionText" label="Timed-stage description (optional)" rows="3" hint="Shown to the candidate above the timer." persistent-hint />
    <v-row v-if="form.stageType === 'TIMED'"><v-col cols="6"><v-text-field v-model.number="timedMinutes" type="number" min="0" label="Minutes" hint="Configure before starting." persistent-hint /></v-col><v-col cols="6"><v-text-field v-model.number="timedSeconds" type="number" min="0" max="59" label="Seconds" /></v-col></v-row>
    <template v-if="form.stageType === 'TIMED'">
      <v-select v-model="form.startCue" label="Timed stage start cue" :items="cueItems" item-title="title" item-value="value" />
      <v-select v-model="form.endCue" label="Timed stage end cue" :items="cueItems" item-title="title" item-value="value" />
      <v-switch v-model="form.requiresOperatorStart" label="Require operator to start timer" />
    </template>
    <v-text-field v-if="form.stageType === 'RESPONSE'" v-model.number="form.responseDurationSeconds" type="number" min="1" label="Response duration (seconds, optional)" />
    <v-select v-if="form.stageType === 'RESPONSE'" v-model="form.startCue" label="Start cue" :items="cueItems" item-title="title" item-value="value" />
    <v-select v-if="form.stageType === 'RESPONSE'" v-model="form.endCue" label="End cue" :items="cueItems" item-title="title" item-value="value" />
    <v-switch v-if="form.stageType === 'RESPONSE'" v-model="form.showCountdown" label="Show countdown" />
    <v-switch v-model="form.autoContinue" label="Automatically continue" />
    <div class="d-flex justify-end ga-2 mt-4"><v-btn variant="text" @click="emit('cancel')">Cancel</v-btn><v-btn color="primary" :loading="loading" @click="save">Save stage</v-btn></div>
  </v-card>
</template>
