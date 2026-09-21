<script setup lang="ts">
import type { Stage } from '../../types/assessment'

defineProps<{ stage: Stage; dragging?: boolean; disabled?: boolean; expanded?: boolean; editing?: boolean; mediaUrl?: string; mediaFilename?: string }>()
defineEmits<{ edit: []; cancelEdit: []; remove: []; pointerDragStart: [event: PointerEvent]; keyboardDrag: [event: KeyboardEvent] }>()
</script>

<template>
  <v-list-item class="stage-row" :class="{ 'stage-row--expanded': expanded, 'stage-row--editing': editing }" :data-stage-id="stage.id" :aria-label="editing ? `Editing stage ${stage.position + 1}` : `Stage ${stage.position + 1}: ${stage.title}`" tabindex="-1" :aria-grabbed="dragging">
    <template #prepend>
      <button class="stage-drag-handle" type="button" :aria-label="`Drag to reorder stage ${stage.position + 1}`" aria-roledescription="draggable stage" :disabled="disabled" @pointerdown="$emit('pointerDragStart', $event)" @keydown="$emit('keyboardDrag', $event)">
        <v-icon icon="mdi-drag-vertical" />
      </button>
    </template>
    <template #default>
      <div class="stage-row__content">
        <video v-if="mediaUrl" class="stage-row__thumbnail" :src="mediaUrl" muted preload="metadata" aria-hidden="true" tabindex="-1" />
        <div v-else-if="stage.stageType === 'VIDEO'" class="stage-row__thumbnail stage-row__thumbnail--empty" aria-hidden="true"><v-icon icon="mdi-video-off-outline" /></div>
        <div class="stage-row__text"><div class="stage-row__title">{{ stage.position + 1 }}. {{ stage.title }}</div><div v-if="mediaFilename" class="stage-row__filename">{{ mediaFilename }}</div><div class="stage-row__meta">{{ stage.stageType }}{{ stage.intervalDurationSeconds ? ` · ${Math.floor(stage.intervalDurationSeconds / 60)}m ${stage.intervalDurationSeconds % 60}s interval` : '' }}{{ stage.captionText ? ' · caption' : '' }}{{ stage.intervalReminders.length ? ` · ${stage.intervalReminders.length} reminder${stage.intervalReminders.length === 1 ? '' : 's'}` : '' }}</div></div>
      </div>
    </template>
    <template #append><div class="stage-row__actions">
      <v-btn v-if="editing" variant="outlined" size="small" :disabled="disabled" aria-label="Cancel editing stage" @click.stop="$emit('cancelEdit')"><v-icon start icon="mdi-close" />Cancel</v-btn>
      <v-btn variant="outlined" size="small" :disabled="disabled" aria-label="Edit stage" @click.stop="$emit('edit')"><v-icon start icon="mdi-pencil-outline" />Edit</v-btn>
      <v-btn icon="mdi-delete-outline" variant="text" size="small" :disabled="disabled" aria-label="Delete stage" @click.stop="$emit('remove')" />
    </div></template>
  </v-list-item>
</template>
