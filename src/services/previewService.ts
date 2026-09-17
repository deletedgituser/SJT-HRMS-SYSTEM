import type { Assessment, Stage } from '../types/assessment'

export interface PreviewState { assessment: Assessment; stages: Stage[]; index: number; paused: boolean }

export const previewService = {
  create(assessment: Assessment, stages: Stage[]): PreviewState {
    return { assessment, stages: [...stages].sort((a, b) => a.position - b.position), index: 0, paused: true }
  },
}
