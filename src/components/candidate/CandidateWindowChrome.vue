<script setup lang="ts">
import { onBeforeUnmount, ref } from 'vue'
import { useRoute } from 'vue-router'
import { getCurrentWindow } from '@tauri-apps/api/window'
import { sessionService } from '../../services/sessionService'

const route = useRoute()
const visible = ref(false)
const error = ref('')
const appWindow = getCurrentWindow()
type ResizeDirection = 'East' | 'North' | 'NorthEast' | 'NorthWest' | 'South' | 'SouthEast' | 'SouthWest' | 'West'
let hideTimer: ReturnType<typeof setTimeout> | undefined

function show() { visible.value = true; if (hideTimer) clearTimeout(hideTimer) }
function scheduleHide() { if (hideTimer) clearTimeout(hideTimer); hideTimer = setTimeout(() => { visible.value = false }, 900) }
function sessionId() { return typeof route.query.sessionId === 'string' ? route.query.sessionId : '' }
async function run(action: () => Promise<void>) { error.value = ''; try { await action() } catch { error.value = 'Candidate window control is unavailable.' } }
async function minimize() { await run(() => sessionService.minimizeCandidate(sessionId())) }
async function toggleMaximize() { await run(() => sessionService.toggleCandidateMaximize(sessionId())) }
async function closeWindow() { await run(() => sessionService.closeCandidate(sessionId())) }
async function drag(event: MouseEvent) { event.preventDefault(); await run(() => appWindow.startDragging()) }
async function resize(direction: ResizeDirection, event: MouseEvent) { event.preventDefault(); await run(() => appWindow.startResizeDragging(direction)) }
onBeforeUnmount(() => { if (hideTimer) clearTimeout(hideTimer) })
</script>

<template>
  <div class="candidate-window-chrome" @mouseenter="show" @mouseleave="scheduleHide" @mousemove="show">
    <div class="candidate-window-chrome__bar" :class="{ 'candidate-window-chrome__bar--visible': visible }">
      <button class="candidate-window-chrome__drag" type="button" aria-label="Move candidate display" @mousedown="drag">CAS Candidate Display</button>
      <div class="candidate-window-chrome__actions">
        <button type="button" aria-label="Minimize candidate display" @click.stop="minimize"><v-icon icon="mdi-minus" /></button>
        <button type="button" aria-label="Maximize candidate display" @click.stop="toggleMaximize"><v-icon icon="mdi-window-maximize" /></button>
        <button type="button" aria-label="Close candidate display" @click.stop="closeWindow"><v-icon icon="mdi-close" /></button>
      </div>
    </div>
    <div v-for="direction in ['North','South','East','West','NorthEast','NorthWest','SouthEast','SouthWest']" :key="direction" class="candidate-window-resize-handle" :class="`candidate-window-resize-handle--${direction.toLowerCase()}`" :aria-hidden="true" @mousedown="resize(direction as ResizeDirection, $event)" />
    <div v-if="error" class="candidate-window-chrome__error" role="status">{{ error }}</div>
  </div>
</template>
