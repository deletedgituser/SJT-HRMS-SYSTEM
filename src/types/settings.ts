export interface AppSettings { defaultResponseDuration: number; defaultStartCue: string; defaultEndCue: string; autoContinue: boolean; preferredDisplayId: string | null; fullscreen: boolean; showCountdown: boolean; mediaRoot: string; developerMode: boolean }
export interface CueAudio { id: string; displayName: string; originalFilename: string; mimeType: string; fileSizeBytes: number; builtIn: boolean }
export interface AudioOutputStatus { available: boolean; deviceName: string | null }
export interface BuiltInCue { value: string; label: string }
