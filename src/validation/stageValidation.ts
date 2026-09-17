import type { StageRequest } from '../types/assessment'

export function validateStageRequest(request: StageRequest): string | null {
  if (!request.title.trim()) return 'Enter a stage title.'
  if (!['VIDEO', 'TIMED', 'QUESTION', 'RESPONSE', 'INSTRUCTION'].includes(request.stageType)) return 'Select a valid stage type.'
  for (const value of [request.captionText, request.instructionText]) {
    if (value && value.replace(/\r\n?/g, '\n').length > 4000 || value?.split('').some((char) => /[\u0000-\u0008\u000B\u000C\u000E-\u001F\u007F]/.test(char))) return 'Stage text contains unsupported characters or is too long.'
  }
  if (request.responseDurationSeconds !== undefined && (!Number.isFinite(request.responseDurationSeconds) || request.responseDurationSeconds <= 0)) return 'Enter a positive duration.'
  if (request.captionIntervalSeconds !== undefined && (!Number.isFinite(request.captionIntervalSeconds) || request.captionIntervalSeconds < 0.5 || request.captionIntervalSeconds > 60)) return 'Seconds per sentence must be between 0.5 and 60.'
  if (request.intervalDurationSeconds !== undefined && (!Number.isFinite(request.intervalDurationSeconds) || request.intervalDurationSeconds <= 0)) return 'Enter a positive interval duration.'
  const reminders = request.stageType === 'TIMED' ? request.intervalReminders || [] : []
  const reminderDuration = request.stageType === 'TIMED' ? request.responseDurationSeconds : undefined
  if (reminders.some((reminder) => ![120, 180, 240, 300].includes(reminder.secondsRemaining) || reminder.secondsRemaining <= 0 || reminderDuration === undefined || reminder.secondsRemaining >= reminderDuration)) return 'Reminder times must be shorter than the configured duration.'
  return null
}
