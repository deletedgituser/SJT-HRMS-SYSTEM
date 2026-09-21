import { onMounted, onUnmounted, ref, type Ref, watch } from 'vue'
import { mediaDebug } from '../utils/mediaDiagnostics'

type MediaSlot = 'main' | 'next' | 'interval'

export function useMediaPlayback(
  main: Ref<HTMLVideoElement | null>,
  stageId: Ref<string>,
  mainUrl: Ref<string | undefined>,
  command: Ref<string | null | undefined>,
  commandSequence: Ref<number>,
  reportPosition: (stageId: string, position: number, duration: number | null) => void,
  ended: () => void,
  next: Ref<HTMLVideoElement | null>,
  nextUrl: Ref<string | undefined>,
  interval: Ref<HTMLVideoElement | null>,
  intervalUrl: Ref<string | undefined>,
  intervalActive: Ref<boolean>,
  playbackRate: Ref<number>,
  audible: Ref<boolean>,
  canReportEnded: Ref<boolean>,
  loopOnly: Ref<boolean>,
) {
  const activeSlot = ref<MediaSlot>('main')
  let lastCommand: string | null = null
  let lastSequence = -1
  let lastStageId = ''
  let lastEnded = false
  let pendingSlot: MediaSlot | null = null
  let generation = 0
  let stageGeneration = 0
  let activeStageGeneration = 0
  let activeSourceGeneration = 0
  let lastReportedAt = 0
  const loadedSources: Record<MediaSlot, string | undefined> = { main: undefined, next: undefined, interval: undefined }
  const sourceGenerations: Record<MediaSlot, number> = { main: 0, next: 0, interval: 0 }
  const listeners: Array<[HTMLVideoElement, string, EventListener]> = []

  function element(slot: MediaSlot): HTMLVideoElement | null {
    return slot === 'main' ? main.value : slot === 'next' ? next.value : interval.value
  }

  function hasSource(slot: MediaSlot, expected: string | undefined): boolean {
    return Boolean(element(slot) && expected && loadedSources[slot] === expected)
  }

  function ready(value: HTMLVideoElement | null): boolean {
    return Boolean(value && value.readyState >= HTMLMediaElement.HAVE_METADATA)
  }

  function configure(slot: MediaSlot) {
    const value = element(slot)
    if (!value) return
    const waiting = slot === 'interval'
    value.muted = waiting || !audible.value
    value.volume = waiting || !audible.value ? 0 : 1
    value.loop = waiting || (slot === 'main' && loopOnly.value)
    value.playbackRate = waiting ? playbackRate.value : 1
    value.preload = 'auto'
    value.setAttribute('playsinline', '')
  }

  function setSource(slot: MediaSlot, nextSource: string | undefined) {
    const value = element(slot)
    if (!value) return
    if (!nextSource) {
      if (loadedSources[slot]) {
        value.pause()
        value.removeAttribute('src')
        value.load()
      }
      loadedSources[slot] = undefined
      sourceGenerations[slot] += 1
      return
    }
    if (hasSource(slot, nextSource)) return
    value.pause()
    value.currentTime = 0
    sourceGenerations[slot] += 1
    loadedSources[slot] = nextSource
    value.src = nextSource
    value.load()
  }

  function preloadInterval() {
    configure('interval')
    setSource('interval', intervalUrl.value)
  }

  function preloadNext() {
    const slot: MediaSlot = activeSlot.value === 'main' ? 'next' : 'main'
    configure(slot)
    setSource(slot, nextUrl.value)
  }

  function standbyMainSlot(): MediaSlot {
    return activeSlot.value === 'main' || activeSlot.value === 'interval' ? 'next' : 'main'
  }

  function desiredSlot(): MediaSlot | null {
    if (intervalActive.value) return intervalUrl.value ? 'interval' : null
    if (!mainUrl.value) return null
    if (activeSlot.value !== 'interval' && hasSource(activeSlot.value, mainUrl.value)) return activeSlot.value
    return hasSource(standbyMainSlot(), mainUrl.value) ? standbyMainSlot() : standbyMainSlot()
  }

  async function play(slot: MediaSlot, expectedGeneration: number) {
    const value = element(slot)
    if (!value || expectedGeneration !== generation || !ready(value)) return
    try {
      await value.play()
    } catch {
      // Browser autoplay/media failures must not alter Rust state. The next
      // command or readiness event may retry the already selected source.
    }
  }

  async function promote(slot: MediaSlot, target: string, shouldPlay: boolean, resetPosition: boolean): Promise<boolean> {
    const value = element(slot)
    if (!value || loadedSources[slot] !== target || !ready(value)) {
      pendingSlot = slot
      return false
    }

    pendingSlot = null
    generation += 1
    activeSlot.value = slot
    activeSourceGeneration = sourceGenerations[slot]
    activeStageGeneration = stageGeneration
    configure(slot)
    if (resetPosition) {
      value.pause()
      value.currentTime = 0
      lastEnded = false
    }
    if (shouldPlay) await play(slot, generation)
    return true
  }

  function holdCurrentFrame() {
    generation += 1
    element(activeSlot.value)?.pause()
  }

  async function promoteDesired(shouldPlay: boolean, resetPosition: boolean): Promise<boolean> {
    const slot = desiredSlot()
    if (!slot) return false
    const expectedSource = intervalActive.value ? intervalUrl.value : mainUrl.value
    if (!expectedSource) return false
    if (!hasSource(slot, expectedSource)) setSource(slot, expectedSource)
    return promote(slot, expectedSource, shouldPlay, resetPosition)
  }

  function report() {
    if (activeSlot.value === 'interval' || intervalActive.value) return
    const value = element(activeSlot.value)
    const now = performance.now()
    if (!value || now - lastReportedAt < 250) return
    lastReportedAt = now
    reportPosition(stageId.value, value.currentTime, Number.isFinite(value.duration) ? value.duration : null)
  }

  function onEnded(slot: MediaSlot) {
    const reject = (reason: string) => mediaDebug(`video ended rejected: ${reason}`)
    if (slot === 'interval') return reject('INTERVAL_MEDIA')
    if (slot !== activeSlot.value) return reject('INACTIVE_SLOT')
    if (intervalActive.value) return reject('INTERVAL_MEDIA')
    if (loopOnly.value || !canReportEnded.value) return reject('NOT_CANDIDATE_WINDOW')
    const value = element(slot)
    if (!value || !value.ended) return reject('ENDED_FLAG_FALSE')
    if (value.readyState < HTMLMediaElement.HAVE_METADATA) return reject('MEDIA_NOT_READY')
    if (Number.isFinite(value.duration) && value.duration > 0 && value.currentTime < value.duration - 0.25) return reject('NOT_AT_END')
    if (!mainUrl.value || !hasSource(slot, mainUrl.value)) return reject('STALE_SOURCE')
    if (sourceGenerations[slot] !== activeSourceGeneration) return reject('STALE_SOURCE_GENERATION')
    if (activeStageGeneration !== stageGeneration) return reject('STALE_STAGE_GENERATION')
    if (lastEnded) return reject('DUPLICATE_ENDED')
    lastEnded = true
    generation += 1
    mediaDebug('video ended accepted for candidate')
    ended()
  }

  function onReady(slot: MediaSlot) {
    if (pendingSlot !== slot) {
      if (slot === activeSlot.value && command.value === 'PLAY') void play(slot, generation)
      return
    }
    const desired = desiredSlot()
    if (desired !== slot) return
    const target = intervalActive.value ? intervalUrl.value : mainUrl.value
    if (target) void promote(slot, target, command.value === 'PLAY' || command.value === 'REPLAY', false).then(() => { void apply() })
  }

  async function apply() {
    const stageChanged = stageId.value !== lastStageId
    if (stageChanged) {
      lastStageId = stageId.value
      stageGeneration += 1
      lastEnded = false
      pendingSlot = null
    }

    preloadInterval()

    const commandChanged = command.value !== lastCommand
    const sequenceChanged = commandSequence.value !== lastSequence
    const replay = command.value === 'REPLAY'
    const shouldPlay = loopOnly.value || command.value === 'PLAY' || replay
    const promoted = await promoteDesired(shouldPlay, stageChanged || replay)

    if (!promoted && desiredSlot()) {
      // The current video remains painted while a new slot becomes ready, but
      // it must not continue or replay under a new Rust command.
      holdCurrentFrame()
      lastCommand = command.value || null
      if (sequenceChanged) lastSequence = commandSequence.value
      return
    }

    preloadNext()

    const value = element(activeSlot.value)
    configure(activeSlot.value)
    if (!loopOnly.value && (command.value === 'PAUSE' || command.value === 'STOP' || command.value == null)) {
      generation += 1
      value?.pause()
    } else if (shouldPlay && (commandChanged || stageChanged || (replay && sequenceChanged))) {
      await play(activeSlot.value, generation)
    }

    lastCommand = command.value || null
    if (sequenceChanged) lastSequence = commandSequence.value
  }

  const stopWatch = watch(
    [stageId, mainUrl, nextUrl, intervalUrl, command, commandSequence, intervalActive, playbackRate, audible, loopOnly],
    () => { void apply() },
    { immediate: true },
  )

  onMounted(() => {
    for (const slot of ['main', 'next', 'interval'] as MediaSlot[]) {
      const value = element(slot)
      if (!value) continue
      const timeupdate = () => report()
      const readyListener = () => onReady(slot)
      const endedListener = () => onEnded(slot)
      value.addEventListener('timeupdate', timeupdate)
      value.addEventListener('loadedmetadata', readyListener)
      value.addEventListener('canplay', readyListener)
      value.addEventListener('loadeddata', readyListener)
      value.addEventListener('ended', endedListener)
      listeners.push(
        [value, 'timeupdate', timeupdate],
        [value, 'loadedmetadata', readyListener],
        [value, 'canplay', readyListener],
        [value, 'loadeddata', readyListener],
        [value, 'ended', endedListener],
      )
    }
    void apply()
  })

  onUnmounted(() => {
    stopWatch()
    generation += 1
    for (const [value, name, listener] of listeners) value.removeEventListener(name, listener)
    for (const slot of ['main', 'next', 'interval'] as MediaSlot[]) element(slot)?.pause()
  })

  return { activeSlot }
}
