import { defineStore } from 'pinia'
import { ref } from 'vue'
import { assessmentService } from '../services/assessmentService'
import type { Assessment, AssessmentRequest, Stage, StageRequest } from '../types/assessment'

export const useAssessmentStore = defineStore('assessment', () => {
  const assessments = ref<Assessment[]>([])
  const selected = ref<Assessment | null>(null)
  const stages = ref<Stage[]>([])
  const loading = ref(false)
  const error = ref<Error | null>(null)

  async function list() {
    loading.value = true; error.value = null
    try { assessments.value = await assessmentService.list(); return assessments.value }
    catch (cause) { error.value = cause as Error; throw cause }
    finally { loading.value = false }
  }

  async function open(id: string) {
    loading.value = true; error.value = null
    selected.value = null; stages.value = []
    try { selected.value = await assessmentService.get(id); stages.value = selected.value ? await assessmentService.stages(id) : []; return selected.value }
    catch (cause) { error.value = cause as Error; throw cause }
    finally { loading.value = false }
  }

  async function create(request: AssessmentRequest) {
    loading.value = true; error.value = null
    try { const assessment = await assessmentService.create(request); assessments.value = [assessment, ...assessments.value]; selected.value = assessment; stages.value = []; return assessment }
    catch (cause) { error.value = cause as Error; throw cause }
    finally { loading.value = false }
  }

  async function update(id: string, request: AssessmentRequest) {
    loading.value = true; error.value = null
    try { const assessment = await assessmentService.update(id, request); const index = assessments.value.findIndex((value) => value.id === id); if (index >= 0) assessments.value[index] = assessment; selected.value = assessment; return assessment }
    catch (cause) { error.value = cause as Error; throw cause }
    finally { loading.value = false }
  }

  async function duplicate(id: string) { loading.value = true; error.value = null; try { const copy = await assessmentService.duplicate(id); assessments.value = [copy, ...assessments.value]; return copy } catch (cause) { error.value = cause as Error; throw cause } finally { loading.value = false } }
  async function archive(id: string) { loading.value = true; error.value = null; try { await assessmentService.archive(id); const value = assessments.value.find((item) => item.id === id); if (value) value.status = 'ARCHIVED' } catch (cause) { error.value = cause as Error; throw cause } finally { loading.value = false } }
  async function remove(id: string) { loading.value = true; error.value = null; try { await assessmentService.remove(id); assessments.value = assessments.value.filter((value) => value.id !== id); if (selected.value?.id === id) { selected.value = null; stages.value = [] } } catch (cause) { error.value = cause as Error; throw cause } finally { loading.value = false } }

  async function addStage(id: string, request: StageRequest) { const stage = await assessmentService.createStage(id, request); stages.value = [...stages.value, stage].sort((a, b) => a.position - b.position); return stage }
  async function createVideoStages(id: string, mediaIds: string[]) { stages.value = await assessmentService.createVideoStages(id, mediaIds); return stages.value }
  async function updateStage(id: string, request: StageRequest) { const stage = await assessmentService.updateStage(id, request); const index = stages.value.findIndex((value) => value.id === id); if (index >= 0) stages.value[index] = stage; stages.value.sort((a, b) => a.position - b.position); return stage }
  async function removeStage(id: string) {
    await assessmentService.removeStage(id)
    const assessmentId = selected.value?.id
    stages.value = assessmentId ? await assessmentService.stages(assessmentId) : []
  }
  async function reorder(id: string, ids: string[]) { await assessmentService.reorder(id, ids); stages.value = await assessmentService.stages(id) }
  function resetSelection() { selected.value = null; stages.value = [] }

  return { assessments, selected, stages, loading, error, list, open, create, update, duplicate, archive, remove, addStage, createVideoStages, updateStage, removeStage, reorder, resetSelection }
})
