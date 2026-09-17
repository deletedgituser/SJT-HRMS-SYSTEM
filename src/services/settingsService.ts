import { command } from './tauri'
import type { AppSettings, AudioOutputStatus, BuiltInCue, CueAudio } from '../types/settings'

export const settingsService = {
  get: () => command<AppSettings>('get_settings'),
  update: (settings: AppSettings) => command<void>('update_settings', { settings }),
  cues: () => command<CueAudio[]>('list_cue_audio'),
  importCue: (sourcePath: string, displayName: string) => command<CueAudio>('import_cue_audio', { request: { sourcePath, displayName } }),
  removeCue: (cueId: string) => command<void>('remove_cue_audio', { cueId }),
  cueUrl: (cueId: string) => command<string>('get_cue_audio_url', { cueId }),
  cueBytes: (cueId: string) => command<{ mimeType: string; bytes: number[] }>('get_cue_audio_bytes', { cueId }),
  audioOutputStatus: () => command<AudioOutputStatus>('get_audio_output_status'),
  testCueAudio: () => command<void>('test_cue_audio'),
  builtInCues: () => command<BuiltInCue[]>('list_builtin_cues'),
}
