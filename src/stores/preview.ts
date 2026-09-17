import { defineStore } from 'pinia'
import { computed, ref } from 'vue'
import type { Assessment, Stage } from '../types/assessment'
import { previewService } from '../services/previewService'

export const usePreviewStore = defineStore('preview', () => {
  const assessment = ref<Assessment | null>(null)
  const stages = ref<Stage[]>([])
  const index = ref(0)
  const paused = ref(true)
  const current = computed(() => stages.value[index.value] || null)

  function open(value: Assessment, stageList: Stage[]) { const state = previewService.create(value, stageList); assessment.value = state.assessment; stages.value = state.stages; index.value = state.index; paused.value = state.paused }
  function next() { if (index.value < stages.value.length - 1) index.value += 1 }
  function previous() { if (index.value > 0) index.value -= 1 }
  function goTo(value: number) { if (value >= 0 && value < stages.value.length) index.value = value }
  function replay() { paused.value = true }
  function toggle() { paused.value = !paused.value }
  function clear() { assessment.value = null; stages.value = []; index.value = 0; paused.value = true }
  return { assessment, stages, index, current, paused, open, next, previous, goTo, replay, toggle, clear }
})
