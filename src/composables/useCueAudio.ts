import type { Ref } from 'vue'

/**
 * Session cues are played by Rust so packaged WebViews are not subject to
 * browser autoplay or custom-scheme decoding restrictions. This compatibility
 * composable intentionally has no browser audio side effects.
 */
export function useCueAudio(_sessionId: Ref<string | undefined>, _options: { enabled?: boolean; onError?: (message: string) => void } = {}) {
  return { playCue: async (_cue: string) => undefined }
}
