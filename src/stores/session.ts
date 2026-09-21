import { defineStore } from 'pinia'
import { ref } from 'vue'
import { listen } from '@tauri-apps/api/event'
import { sessionService } from '../services/sessionService'
import type { SessionSnapshot, StartSessionRequest } from '../types/session'

const empty: SessionSnapshot = {
  sessionId: null, assessmentId: null, status: 'IDLE', stateRevision: 0, currentStageIndex: 0,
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
  let subscriptionGeneration = 0

  function applySnapshot(next: SessionSnapshot, options: { allowSessionChange?: boolean; expectedSessionId?: string | null } = {}) {
    if (options.expectedSessionId !== undefined && next.sessionId !== options.expectedSessionId) {
      if (import.meta.env.DEV) console.debug('[sjt-dev] snapshot ignored because session does not match the active request')
      return false
    }
    if (next.sessionId !== snapshot.value.sessionId) {
      if (!options.allowSessionChange) {
        if (import.meta.env.DEV) console.debug('[sjt-dev] snapshot ignored because session boundary change was not expected')
        return false
      }
      snapshot.value = next
      if (import.meta.env.DEV) console.debug('[sjt-dev] snapshot session boundary changed')
      return true
    }
    if (next.stateRevision >= snapshot.value.stateRevision) {
      snapshot.value = next
      return true
    }
    if (import.meta.env.DEV) console.debug('[sjt-dev] snapshot ignored because revision is older')
    return false
  }

  async function refresh(sessionId?: string, generation?: number) {
    const next = await sessionService.snapshot(sessionId)
    if (generation !== undefined && (generation !== subscriptionGeneration || subscribedSessionId !== sessionId)) {
      if (import.meta.env.DEV) console.debug('[sjt-dev] candidate refresh ignored for stale subscription')
      return snapshot.value
    }
    applySnapshot(next, { allowSessionChange: true, expectedSessionId: sessionId ?? undefined })
    return snapshot.value
  }

  async function subscribe(sessionId?: string, refreshSnapshot = true) {
    const generation = ++subscriptionGeneration
    const requestedSessionId = sessionId
    unlisten?.()
    unlisten = null
    subscribedSessionId = sessionId
    if (import.meta.env.DEV) console.debug('[sjt-dev] candidate subscription generation changed')

    try {
      const stop = await listen<SessionSnapshot>('session-state', (event) => {
        if (generation !== subscriptionGeneration) {
          if (import.meta.env.DEV) console.debug('[sjt-dev] candidate event ignored for stale subscription')
          return
        }
        if (requestedSessionId && event.payload.sessionId !== requestedSessionId) {
          if (import.meta.env.DEV) console.debug('[sjt-dev] candidate event ignored for stale session')
          return
        }
        if (import.meta.env.DEV) console.debug('[sjt-dev] candidate event accepted')
        applySnapshot(event.payload, { allowSessionChange: true, expectedSessionId: requestedSessionId })
      })
      if (generation !== subscriptionGeneration || subscribedSessionId !== requestedSessionId) {
        stop()
        if (import.meta.env.DEV) console.debug('[sjt-dev] old candidate listener disposed')
      } else {
        unlisten = stop
        if (import.meta.env.DEV) console.debug('[sjt-dev] new candidate listener attached')
      }
    } catch (cause) {
      if (generation === subscriptionGeneration && subscribedSessionId === requestedSessionId) error.value = cause as Error
      return
    }
    if (generation !== subscriptionGeneration || subscribedSessionId !== requestedSessionId) return
    if (refreshSnapshot) await refresh(sessionId, generation)
  }

  async function start(request: StartSessionRequest) {
    loading.value = true; error.value = null
    try {
      const prepared = await sessionService.start(request)
      applySnapshot(prepared, { allowSessionChange: true, expectedSessionId: prepared.sessionId })
      const sessionId = prepared.sessionId
      if (!sessionId) throw new Error('The prepared session has no identifier.')
      try {
        if (import.meta.env.DEV) console.debug('[sjt-dev] candidate open requested after new session')
        await sessionService.openCandidate(sessionId, request.displayId)
        applySnapshot(await sessionService.snapshot(sessionId), { allowSessionChange: true, expectedSessionId: sessionId })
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
    const expectedSessionId = snapshot.value.sessionId
    try { applySnapshot(await action(), { expectedSessionId }); return snapshot.value }
    catch (cause) { error.value = cause as Error; throw cause }
    finally { loading.value = false }
  }

  async function windowAction(action: () => Promise<void>) {
    loading.value = true; error.value = null
    const expectedSessionId = snapshot.value.sessionId
    try { await action(); await refresh(expectedSessionId || undefined); return snapshot.value }
    catch (cause) { error.value = cause as Error; throw cause }
    finally { loading.value = false }
  }

  async function removeSession(sessionId: string) {
    loading.value = true; error.value = null
    try { await sessionService.delete(sessionId); if (snapshot.value.sessionId === sessionId) { snapshot.value = { ...empty } }; return true }
    catch (cause) { error.value = cause as Error; throw cause }
    finally { loading.value = false }
  }

  async function removeAllHistory() {
    loading.value = true; error.value = null
    try { return await sessionService.deleteAllHistory() }
    catch (cause) { error.value = cause as Error; throw cause }
    finally { loading.value = false }
  }

  function dispose() {
    subscriptionGeneration += 1
    unlisten?.()
    unlisten = null
    subscribedSessionId = undefined
    error.value = null
  }
  return {
    snapshot, loading, error, start, subscribe, refresh, dispose, removeSession, removeAllHistory,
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
    reportPosition: (stageId: string, position: number, duration: number | null) => {
      const expectedSessionId = snapshot.value.sessionId
      void sessionService.reportPosition(stageId, position, duration)
        .then((value) => { applySnapshot(value, { expectedSessionId }) })
        .catch((cause) => { error.value = cause as Error })
    },
    openCandidate: () => windowAction(() => { const id = snapshot.value.sessionId; return id ? sessionService.openCandidate(id) : Promise.reject(new Error('No active session.')) }),
    focusCandidate: () => windowAction(() => { const id = snapshot.value.sessionId; return id ? sessionService.focusCandidate(id) : Promise.reject(new Error('No active session.')) }),
    closeCandidate: () => windowAction(() => { const id = snapshot.value.sessionId; return id ? sessionService.closeCandidate(id) : Promise.reject(new Error('No active session.')) }),
  }
})
