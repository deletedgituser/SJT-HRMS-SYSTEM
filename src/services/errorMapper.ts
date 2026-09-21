import type { AppErrorCode } from '../types/api'

const messages: Partial<Record<AppErrorCode | 'MEDIA_NOT_FOUND' | 'DISPLAY_UNAVAILABLE' | 'CANDIDATE_WINDOW_CLOSED' | 'SESSION_INTERRUPTED', string>> = {
  DATABASE_ERROR: 'Unable to access local application data.',
  VALIDATION_FAILED: 'Please review the entered information.',
  ACTIVE_SESSION_EXISTS: 'Another session is still active. End or discard it before starting a new session.',
  AUTHENTICATION_FAILED: 'Unable to complete sign in.',
  UNAUTHENTICATED: 'Your session has ended. Sign in again.',
  MEDIA_NOT_FOUND: 'Unable to load the selected media.',
  DISPLAY_UNAVAILABLE: 'The selected display is no longer available.',
  CANDIDATE_WINDOW_CLOSED: 'The candidate display was closed.',
  SESSION_INTERRUPTED: 'The previous session was interrupted and must be restarted.',
  COMMAND_TIMEOUT: 'The candidate display is still starting. Retry opening it or close the session.',
  ASSESSMENT_NOT_FOUND: 'Assessment was not found.',
  ASSESSMENT_IN_USE: 'This assessment is used by session history and cannot be deleted. Archive it instead.',
  ASSESSMENT_DELETE_FAILED: 'Unable to delete the assessment. No data was removed.',
  ASSESSMENT_ARCHIVE_FAILED: 'Unable to archive the assessment. Please try again.',
  STAGE_TITLE_REQUIRED: 'Enter a stage title.',
  STAGE_TYPE_INVALID: 'Select a valid stage type.',
  STAGE_TEXT_INVALID: 'Stage text contains unsupported characters or is too long.',
  STAGE_DURATION_INVALID: 'Enter a positive duration for this stage.',
  STAGE_MEDIA_INVALID: 'The selected video is unavailable.',
  STAGE_CUE_INVALID: 'Select a supported cue.',
  STAGE_REMINDER_INVALID: 'Review the interval reminder settings.',
  STAGE_NOT_READY: 'Configure this stage before starting the session.',
  SESSION_NOT_FOUND: 'Session was not found.',
  SESSION_DELETE_FAILED: 'Unable to delete the session. No data was removed.',
  ACTIVE_SESSION_DELETE_REQUIRES_CONFIRMATION: 'This active session must be explicitly stopped before its history can be deleted.',
  CUE_AUDIO_UNAVAILABLE: 'Cue audio is unavailable. The presentation will continue.',
  CUE_AUDIO_NOT_FOUND: 'The configured cue file is unavailable. The presentation will continue.',
  CUE_AUDIO_DECODE_FAILED: 'The configured cue file could not be played. The presentation will continue.',
  CANDIDATE_DISPLAY_NOT_READY: 'The candidate display is still preparing. Please wait a moment.',
}

export function displayError(error: unknown): string {
  if (typeof error === 'object' && error !== null && 'code' in error) {
    const code = (error as { code: string }).code as keyof typeof messages
    if (messages[code]) return messages[code] as string
  }
  if (error instanceof Error && error.message && !/[\\/:]|SQL|SQLite|panic|stack/i.test(error.message)) return error.message
  return 'Unable to complete the requested action.'
}
