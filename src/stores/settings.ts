import { defineStore } from 'pinia'
import { ref } from 'vue'
import { settingsService } from '../services/settingsService'
import type { AppSettings, CueAudio } from '../types/settings'

export const useSettingsStore = defineStore('settings', () => {
  const settings = ref<AppSettings | null>(null)
  const loading = ref(false)
  const cues = ref<CueAudio[]>([])
  async function load() { loading.value = true; try { settings.value = await settingsService.get(); cues.value = await settingsService.cues() } finally { loading.value = false } }
  async function save(value: AppSettings) { loading.value = true; try { await settingsService.update(value); settings.value = value } finally { loading.value = false } }
  async function addCue(sourcePath: string, displayName: string) { const cue = await settingsService.importCue(sourcePath, displayName); cues.value = [...cues.value, cue].sort((a, b) => a.displayName.localeCompare(b.displayName)); return cue }
  async function removeCue(id: string) { await settingsService.removeCue(id); cues.value = cues.value.filter((cue) => cue.id !== id) }
  return { settings, cues, loading, load, save, addCue, removeCue }
})
