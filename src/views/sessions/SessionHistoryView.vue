<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { sessionService } from '../../services/sessionService'
import type { SessionEvent, SessionSummary } from '../../types/session'
import PageHeader from '../../components/layout/PageHeader.vue'
import LoadingState from '../../components/feedback/LoadingState.vue'
import StatusBadge from '../../components/layout/StatusBadge.vue'
import ConfirmDialog from '../../components/ConfirmDialog.vue'
import { useSessionStore } from '../../stores/session'
import { displayError } from '../../services/errorMapper'

const route = useRoute(); const router = useRouter(); const sessionStore = useSessionStore(); const session = ref<SessionSummary | null>(null); const events = ref<SessionEvent[]>([]); const loading = ref(true); const error = ref(''); const deleteConfirm = ref(false); const reopening = ref(false)
onMounted(async () => { try { const sessions = await sessionService.list(); session.value = sessions.find((item) => item.id === String(route.params.id)) || null; if (session.value) events.value = await sessionService.events(session.value.id) } catch (cause) { error.value = (cause as Error).message } finally { loading.value = false } })
const duration = computed(() => session.value?.completedAt ? `${Math.floor((Date.parse(session.value.completedAt) - Date.parse(session.value.startedAt)) / 60000)}m` : 'In progress or interrupted')
async function deleteSession() { if (!session.value) return; try { await sessionStore.removeSession(session.value.id); await router.replace('/sessions') } catch (cause) { error.value = displayError(cause) } }
async function reopenCandidate() { if (!session.value || reopening.value) return; reopening.value = true; error.value = ''; try { await sessionService.openCandidate(session.value.id) } catch (cause) { error.value = displayError(cause) } finally { reopening.value = false } }
</script>

<template>
  <PageHeader title="Session history" description="Review the recorded state transitions for this session."><template #actions><v-btn v-if="session && ['PREPARED', 'RUNNING', 'PAUSED'].includes(session.status)" color="primary" @click="router.push(`/session/control?sessionId=${encodeURIComponent(session.id)}`)">Open control</v-btn><v-btn v-if="session?.status === 'COMPLETED'" color="primary" variant="outlined" :loading="reopening" @click="reopenCandidate">Open candidate display</v-btn><v-btn v-if="session" color="error" variant="outlined" @click="deleteConfirm = true">Delete session</v-btn><v-btn variant="text" @click="router.push('/sessions')">Back to sessions</v-btn></template></PageHeader>
  <LoadingState v-if="loading" label="Loading session history…" /><v-alert v-else-if="error" type="error" variant="tonal">{{ error }}</v-alert><v-alert v-else-if="!session" type="warning" variant="tonal">This session record could not be found.</v-alert><template v-else><v-card class="pa-5 mb-6"><div class="d-flex justify-space-between align-start"><div><div class="text-h6">{{ session.assessmentTitle }}</div><div class="text-body-2 text-medium-emphasis mt-2">{{ session.candidateReference || 'No candidate reference' }}</div></div><StatusBadge :status="session.status" /></div><div class="d-flex flex-wrap ga-6 mt-5 text-body-2"><div><span class="text-medium-emphasis">Started</span><br />{{ new Date(session.startedAt).toLocaleString() }}</div><div><span class="text-medium-emphasis">Completed</span><br />{{ session.completedAt ? new Date(session.completedAt).toLocaleString() : '—' }}</div><div><span class="text-medium-emphasis">Duration</span><br />{{ duration }}</div></div></v-card><v-timeline v-if="events.length" density="compact"><v-timeline-item v-for="event in events" :key="event.sequence" dot-color="primary"><div class="text-body-2 font-weight-medium">{{ event.eventType }}</div><div class="text-caption text-medium-emphasis">{{ new Date(event.occurredAt).toLocaleString() }}</div><pre v-if="Object.keys(event.eventData).length" class="event-data mt-2">{{ JSON.stringify(event.eventData, null, 2) }}</pre></v-timeline-item></v-timeline><v-alert v-else type="info" variant="tonal">No events were recorded for this session.</v-alert></template>
  <ConfirmDialog :model-value="deleteConfirm" title="Delete session?" message="This permanently deletes the session history. The assessment and its media will remain." @update:model-value="deleteConfirm = $event" @confirm="deleteSession" />
</template>
