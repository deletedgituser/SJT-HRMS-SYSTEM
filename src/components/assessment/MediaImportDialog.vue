<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import type { MediaCandidate } from '../../types/media'
import { mediaDebug } from '../../utils/mediaDiagnostics'

const props = defineProps<{ modelValue: boolean; candidates: MediaCandidate[]; loading?: boolean }>()
const emit = defineEmits<{ 'update:modelValue': [value: boolean]; import: [paths: string[]] }>()
const selected = ref<string[]>([])
watch(() => props.modelValue, (open) => { mediaDebug(open ? 'media import dialog opened' : 'media import dialog closed'); if (open) selected.value = props.candidates.map((candidate) => candidate.sourcePath) })
const allSelected = computed(() => selected.value.length === props.candidates.length && props.candidates.length > 0)
function toggleAll() { selected.value = allSelected.value ? [] : props.candidates.map((candidate) => candidate.sourcePath) }
</script>

<template>
  <v-dialog :model-value="modelValue" max-width="720" @update:model-value="emit('update:modelValue', $event)">
    <v-card>
      <v-card-title>Select media to import</v-card-title>
      <v-card-text>
        <v-checkbox :model-value="allSelected" label="Select all supported files" @update:model-value="toggleAll" />
        <v-list>
          <v-list-item v-for="candidate in candidates" :key="candidate.sourcePath">
            <template #prepend><v-checkbox v-model="selected" :value="candidate.sourcePath" hide-details /></template>
            <v-list-item-title>{{ candidate.originalFilename }}</v-list-item-title>
            <v-list-item-subtitle>{{ candidate.mediaType }} · {{ Math.round(candidate.fileSizeBytes / 1024) }} KB</v-list-item-subtitle>
          </v-list-item>
        </v-list>
        <v-alert v-if="!candidates.length" type="info" variant="tonal">No supported media files were found.</v-alert>
      </v-card-text>
      <v-card-actions>
        <v-spacer /><v-btn variant="text" @click="emit('update:modelValue', false)">Cancel</v-btn>
        <v-btn color="primary" :disabled="!selected.length" :loading="loading" @click="emit('import', selected)">Import selected</v-btn>
      </v-card-actions>
    </v-card>
  </v-dialog>
</template>
