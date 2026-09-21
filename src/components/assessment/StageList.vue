<script setup lang="ts">
import { onMounted, onUnmounted, ref } from 'vue'
import type { Stage } from '../../types/assessment'
import StageRow from './StageRow.vue'

const props = defineProps<{ stages: Stage[]; busy?: boolean; editingId?: string | null; mediaUrls?: Record<string, string>; mediaNames?: Record<string, string> }>()
const emit = defineEmits<{ edit: [stage: Stage]; cancelEdit: [stage: Stage]; remove: [stage: Stage]; reorder: [ids: string[]]; insert: [position: number] }>()
const dragId = ref<string | null>(null)
const dropIndex = ref<number | null>(null)
let pointerId: number | null = null

let keyboardDragId: string | null = null
let keyboardOrder: string[] = []

function startPointer(event: PointerEvent, stage: Stage) {
  if (props.busy) return
  event.preventDefault()
  dragId.value = stage.id
  pointerId = event.pointerId
  const handle = event.target as HTMLElement | null
  if (handle?.setPointerCapture) handle.setPointerCapture(event.pointerId)
  window.addEventListener('pointermove', updatePointer)
  window.addEventListener('pointerup', finishPointer, { once: true })
  window.addEventListener('pointercancel', cancelPointer, { once: true })
}

function updatePointer(event: PointerEvent) {
  if (!dragId.value || (pointerId !== null && event.pointerId !== pointerId)) return
  const rows = Array.from(document.querySelectorAll<HTMLElement>('.stage-flow-item'))
  const target = rows.findIndex((row) => {
    const rect = row.getBoundingClientRect()
    return event.clientY < rect.top + rect.height / 2
  })
  dropIndex.value = target < 0 ? props.stages.length : target
}

function finishPointer(event: PointerEvent) {
  if (!dragId.value || (pointerId !== null && event.pointerId !== pointerId)) return cancelPointer()
  updatePointer(event)
  const source = props.stages.findIndex((stage) => stage.id === dragId.value)
  const target = dropIndex.value
  if (source >= 0 && target !== null && target !== source && target !== source + 1) {
    const ids = props.stages.map((stage) => stage.id)
    const [moved] = ids.splice(source, 1)
    ids.splice(target > source ? target - 1 : target, 0, moved)
    emit('reorder', ids)
  }
  cancelPointer()
}

function cancelPointer() {
  dragId.value = null
  dropIndex.value = null
  pointerId = null
  window.removeEventListener('pointermove', updatePointer)
  window.removeEventListener('pointerup', finishPointer)
  window.removeEventListener('pointercancel', cancelPointer)
}

function onKeydown(event: KeyboardEvent) { if (event.key === 'Escape') cancelPointer() }
function keyboardDrag(event: KeyboardEvent, stage: Stage) {
  if (props.busy) return
  const index = keyboardDragId === stage.id ? keyboardOrder.indexOf(stage.id) : props.stages.findIndex((item) => item.id === stage.id)
  if (index < 0) return
  if (event.key === ' ' || event.key === 'Enter') {
    event.preventDefault()
    if (keyboardDragId === stage.id) {
      emit('reorder', keyboardOrder)
      keyboardDragId = null
      keyboardOrder = []
    } else {
      keyboardDragId = stage.id
      keyboardOrder = props.stages.map((item) => item.id)
    }
    return
  }
  if (!keyboardDragId || keyboardDragId !== stage.id) return
  const target = event.key === 'ArrowUp' ? index - 1 : event.key === 'ArrowDown' ? index + 1 : -1
  if (target < 0 || target >= keyboardOrder.length) return
  event.preventDefault()
  const [moved] = keyboardOrder.splice(index, 1)
  keyboardOrder.splice(target, 0, moved)
}
onMounted(() => { window.addEventListener('keydown', onKeydown); window.addEventListener('blur', cancelPointer) })
onUnmounted(() => { window.removeEventListener('keydown', onKeydown); window.removeEventListener('blur', cancelPointer); cancelPointer() })
</script>

<template>
  <v-list v-if="stages.length" lines="two" class="stage-flow-list" :aria-busy="busy">
    <div v-for="(stage, index) in stages" :key="stage.id" class="stage-flow-item" :class="[`stage-flow-item--${stage.stageType.toLowerCase()}`, { 'stage-flow-item--dragging': dragId === stage.id, 'stage-flow-item--drop-before': dropIndex === index, 'stage-flow-item--editing': editingId === stage.id }]">
      <StageRow :stage="stage" :media-url="stage.mediaId ? mediaUrls?.[stage.mediaId] : undefined" :media-filename="stage.mediaId ? mediaNames?.[stage.mediaId] : undefined" :dragging="dragId === stage.id" :expanded="editingId === stage.id" :editing="editingId === stage.id" :disabled="busy" @pointer-drag-start="startPointer($event, stage)" @keyboard-drag="keyboardDrag($event, stage)" @edit="emit('edit', stage)" @cancel-edit="emit('cancelEdit', stage)" @remove="emit('remove', stage)" />
      <slot name="editor" :stage="stage" />
      <button v-if="index < stages.length - 1 && !busy" class="stage-insert-control" type="button" :aria-label="`Add stage between stage ${index + 1} and stage ${index + 2}`" @click="emit('insert', index + 1)">
        <v-icon icon="mdi-plus-circle-outline" />
        <span>Add stage here</span>
      </button>
    </div>
    <div class="stage-drop-zone stage-drop-zone--last" :class="{ 'stage-flow-item--drop-before': dropIndex === stages.length }" aria-hidden="true" />
  </v-list>
  <v-alert v-else type="info" variant="tonal">No stages yet. Add a video, response, or instruction stage.</v-alert>
</template>
