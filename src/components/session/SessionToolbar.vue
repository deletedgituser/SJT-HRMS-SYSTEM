<script setup lang="ts">
defineProps<{ paused: boolean; disabled?: boolean; responseStage?: boolean }>()
defineEmits<{ previous: []; replay: []; toggle: []; next: []; restart: []; complete: []; end: []; startResponse: [] }>()
</script>

<template>
  <div class="session-toolbar d-flex flex-wrap justify-center ga-2" aria-label="Session controls">
    <v-btn :disabled="disabled" icon="mdi-skip-previous" aria-label="Previous stage" @click="$emit('previous')" />
    <v-btn :disabled="disabled" icon="mdi-replay" aria-label="Replay stage" @click="$emit('replay')" />
    <v-btn :disabled="disabled" :icon="paused ? 'mdi-play' : 'mdi-pause'" :aria-label="paused ? 'Resume session' : 'Pause session'" @click="$emit('toggle')" />
    <v-btn :disabled="disabled" icon="mdi-skip-next" aria-label="Next stage" @click="$emit('next')" />
    <v-btn v-if="responseStage" :disabled="disabled" color="primary" @click="$emit('startResponse')">Start response</v-btn>
    <v-btn :disabled="disabled" variant="tonal" @click="$emit('restart')">Restart</v-btn>
    <v-btn :disabled="disabled" color="error" variant="tonal" @click="$emit('complete')">Complete</v-btn>
    <v-btn :disabled="disabled" color="error" variant="outlined" @click="$emit('end')">End session</v-btn>
  </div>
</template>
