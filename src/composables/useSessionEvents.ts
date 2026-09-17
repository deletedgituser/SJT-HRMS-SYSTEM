import { onBeforeUnmount, watch, type Ref } from 'vue'
import { listen, type UnlistenFn } from '@tauri-apps/api/event'

export interface SessionCueEvent {
  sessionId: string
  stageId: string | null
  cueName: string
  cueSequence: number
  eventType: string
}

const debugCue = (...values: unknown[]) => {
  if (import.meta.env.DEV) console.debug('[cue-debug]', ...values)
}

export function useSessionCueEvents(sessionId: Ref<string | undefined>, onCue: (event: SessionCueEvent) => void, enabled = true) {
  let unlisten: UnlistenFn | undefined
  let subscriptionVersion = 0

  async function subscribe() {
    if (!enabled || !sessionId.value) return
    const version = ++subscriptionVersion
    debugCue('session-cue listener registration started')
    unlisten?.()
    unlisten = undefined
    try {
      const stop = await listen<SessionCueEvent>('session-cue', (event) => {
        if (event.payload.sessionId !== sessionId.value) {
          debugCue('cue event ignored because session ID differs', { cueSequence: event.payload.cueSequence })
          return
        }
        debugCue('cue event received', {
          cueName: event.payload.cueName,
          cueSequence: event.payload.cueSequence,
          eventType: event.payload.eventType,
          stageId: event.payload.stageId,
        })
        onCue(event.payload)
      })
      if (version === subscriptionVersion) {
        unlisten = stop
        debugCue('session-cue listener registered')
      } else {
        stop()
      }
    } catch {
      debugCue('session-cue listener registration failed')
    }
  }

  watch(sessionId, () => { void subscribe() }, { immediate: true })
  onBeforeUnmount(() => {
    subscriptionVersion += 1
    unlisten?.()
    unlisten = undefined
    debugCue('session-cue listener removed')
  })
}
