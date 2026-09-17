import { defineStore } from 'pinia'
import { ref } from 'vue'
import { listen } from '@tauri-apps/api/event'
import { sessionService } from '../services/sessionService'
import type { SessionSnapshot, StartSessionRequest } from '../types/session'

const empty: SessionSnapshot = {
  sessionId: null, assessmentId: null, status: 'IDLE', currentStageIndex: 0,
  currentStageId: null, stageType: null, mediaPositionSeconds: 0,
  mediaDurationSeconds: null, responseRemainingSeconds: null, paused: false,
  startedAt: null, completedAt: null, candidateWindowOpen: false,
  candidateDisplayReady: false,
  presentationStarted: false, stagePhase: 'WAITING', intervalRemainingSeconds: null,
  intervalDurationSeconds: null, lastFrameVisible: false, stageCount: 0,
  completedStageCount: 0, progressPercent: 0, mediaCommand: null,
  mediaCommandSequence: 0, activeCue: null, cueSequence: 0,
}

export const useSessionStore = defineStore('session', () => {
  const snapshot = ref<SessionSnapshot>({ ...empty })
  const loading = ref(false)
  const error = ref<Error | null>(null)
  let unlisten: (() => void) | null = null
  let subscribedSessionId: string | undefined

  async function refresh(sessionId?: string) {
    snapshot.value = await sessionService.snapshot(sessionId)
    return snapshot.value
  }

  async function subscribe(sessionId?: string, refreshSnapshot = true) {
    if (unlisten && subscribedSessionId !== sessionId) {
      unlisten()
      unlisten = null
    }
    subscribedSessionId = sessionId
    if (!unlisten) {
      const requestedSessionId = sessionId
      try {
        const stop = await listen<SessionSnapshot>('session-state', (event) => {
        if (!requestedSessionId || event.payload.sessionId === requestedSessionId) snapshot.value = event.payload
        })
        if (subscribedSessionId === requestedSessionId) unlisten = stop
        else stop()
      } catch (cause) {
        if (subscribedSessionId === requestedSessionId) error.value = cause as Error
      }
    }
    if (refreshSnapshot) await refresh(sessionId)
  }

  async function start(request: StartSessionRequest) {
    loading.value = true; error.value = null
    try {
      snapshot.value = await sessionService.start(request)
      const sessionId = snapshot.value.sessionId
      if (!sessionId) throw new Error('The prepared session has no identifier.')
      try {
        await sessionService.openCandidate(sessionId, request.displayId)
        snapshot.value = await sessionService.snapshot(sessionId)
      } catch (cause) {
        error.value = cause as Error
        try { await sessionService.discardPrepared(sessionId) } catch { /* Rust startup recovery handles stale state. */ }
        throw cause
      }
      return snapshot.value
    } catch (cause) { error.value = cause as Error; throw cause } finally { loading.value = false }
  }

  async function call(action: () => Promise<SessionSnapshot>) {
    loading.value = true; error.value = null
    try { snapshot.value = await action(); return snapshot.value }
    catch (cause) { error.value = cause as Error; throw cause }
    finally { loading.value = false }
  }

  async function windowAction(action: () => Promise<void>) {
    loading.value = true; error.value = null
    try { await action(); await refresh(snapshot.value.sessionId || undefined); return snapshot.value }
    catch (cause) { error.value = cause as Error; throw cause }
    finally { loading.value = false }
  }

  async function removeSession(sessionId: string) {
    loading.value = true; error.value = null
    try { await sessionService.delete(sessionId); if (snapshot.value.sessionId === sessionId) { snapshot.value = { ...empty } }; return true }
    catch (cause) { error.value = cause as Error; throw cause }
    finally { loading.value = false }
  }

  function dispose() { unlisten?.(); unlisten = null; subscribedSessionId = undefined; error.value = null }
  return {
    snapshot, loading, error, start, subscribe, refresh, dispose, removeSession,
    startPresentation: () => call(sessionService.startPresentation),
    startCurrentStage: () => call(sessionService.startCurrentStage),
    next: () => call(sessionService.next), previous: () => call(sessionService.previous),
    goTo: (index: number) => call(() => sessionService.goTo(index)),
    replay: () => call(sessionService.replay), pause: () => call(sessionService.pause),
    resume: () => call(sessionService.resume), restart: () => call(sessionService.restart),
    startResponse: () => call(sessionService.startResponse), endResponse: () => call(sessionService.endResponse),
    ended: () => call(sessionService.ended), complete: () => call(sessionService.complete),
    end: () => call(sessionService.end),
    candidateReady: (sessionId: string) => call(() => sessionService.candidateReady(sessionId)),
    reportPosition: (position: number, duration: number | null) => {
      void sessionService.reportPosition(position, duration)
        .then((value) => { snapshot.value = value })
        .catch((cause) => { error.value = cause as Error })
    },
    openCandidate: () => windowAction(() => { const id = snapshot.value.sessionId; return id ? sessionService.openCandidate(id) : Promise.reject(new Error('No active session.')) }),
    focusCandidate: () => windowAction(() => { const id = snapshot.value.sessionId; return id ? sessionService.focusCandidate(id) : Promise.reject(new Error('No active session.')) }),
    closeCandidate: () => windowAction(() => { const id = snapshot.value.sessionId; return id ? sessionService.closeCandidate(id) : Promise.reject(new Error('No active session.')) }),
  }
})
