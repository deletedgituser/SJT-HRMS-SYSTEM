<script setup lang="ts">
import { onMounted, ref } from 'vue'
import { useRouter } from 'vue-router'
import { sessionService } from '../../services/sessionService'
import { useSessionStore } from '../../stores/session'
import type { SessionSummary } from '../../types/session'
import PageHeader from '../../components/layout/PageHeader.vue'
import EmptyState from '../../components/feedback/EmptyState.vue'
import LoadingState from '../../components/feedback/LoadingState.vue'
import StatusBadge from '../../components/layout/StatusBadge.vue'
import ConfirmDialog from '../../components/ConfirmDialog.vue'
import { displayError } from '../../services/errorMapper'

const router = useRouter(); const sessionStore = useSessionStore(); const sessions = ref<SessionSummary[]>([]); const loading = ref(true); const error = ref(''); const deleteTarget = ref<SessionSummary | null>(null); const deleteAllConfirm = ref(false); const deletingAll = ref(false)
const activeStatuses = ['PREPARED', 'RUNNING', 'PAUSED']

async function load() { loading.value = true; error.value = ''; try { sessions.value = await sessionService.list() } catch (cause) { error.value = displayError(cause) } finally { loading.value = false } }
onMounted(load)
function duration(session: SessionSummary) { if (!session.completedAt) return '—'; const seconds = Math.max(0, (Date.parse(session.completedAt) - Date.parse(session.startedAt)) / 1000); return `${Math.floor(seconds / 60)}m ${Math.floor(seconds % 60)}s` }
function openSession(session: SessionSummary) { router.push(activeStatuses.includes(session.status) ? `/session/control?sessionId=${encodeURIComponent(session.id)}` : `/sessions/${session.id}`) }
async function deleteSelected() { if (!deleteTarget.value) return; const id = deleteTarget.value.id; try { await sessionStore.removeSession(id); sessions.value = sessions.value.filter((item) => item.id !== id) } catch (cause) { error.value = displayError(cause) } finally { deleteTarget.value = null } }
async function deleteAllHistory() { if (deletingAll.value) return; deletingAll.value = true; try { await sessionStore.removeAllHistory(); sessions.value = sessions.value.filter((item) => !['COMPLETED', 'INTERRUPTED'].includes(item.status)); deleteAllConfirm.value = false } catch (cause) { error.value = displayError(cause) } finally { deletingAll.value = false } }
</script>

<template>
  <PageHeader title="Sessions" description="Run and review assessment sessions."><template #actions><v-btn v-if="sessions.some((item) => ['COMPLETED', 'INTERRUPTED'].includes(item.status))" color="error" variant="outlined" :disabled="deletingAll" @click="deleteAllConfirm = true"><v-icon start icon="mdi-delete-sweep-outline" />Delete all history</v-btn><v-btn color="primary" @click="router.push('/sessions/setup')">Start session</v-btn></template></PageHeader>
  <v-alert v-if="error" type="error" variant="tonal" class="mb-4">{{ error }}</v-alert>
  <LoadingState v-if="loading" label="Loading session history…" />
  <EmptyState v-else-if="!sessions.length" title="No sessions yet" description="Completed and interrupted sessions will appear here." icon="mdi-play-box-outline"><v-btn color="primary" @click="router.push('/sessions/setup')">Start session</v-btn></EmptyState>
  <v-table v-else><thead><tr><th>Date</th><th>Assessment</th><th>Reference</th><th>Duration</th><th>Status</th><th>Actions</th></tr></thead><tbody><tr v-for="item in sessions" :key="item.id" class="clickable-row" tabindex="0" @click="openSession(item)" @keydown.enter="openSession(item)"><td>{{ new Date(item.startedAt).toLocaleString() }}</td><td>{{ item.assessmentTitle }}</td><td>{{ item.candidateReference || '—' }}</td><td>{{ duration(item) }}</td><td><StatusBadge :status="item.status" /></td><td><div class="d-flex ga-2" @click.stop><v-btn v-if="activeStatuses.includes(item.status)" size="small" color="primary" variant="tonal" @click="router.push(`/session/control?sessionId=${encodeURIComponent(item.id)}`)">Open control</v-btn><v-btn size="small" color="error" variant="text" @click="deleteTarget = item">Delete</v-btn></div></td></tr></tbody></v-table>
  <ConfirmDialog :model-value="Boolean(deleteTarget)" title="Delete session?" :message="deleteTarget && activeStatuses.includes(deleteTarget.status) ? 'This active presentation will stop and its session history will be permanently deleted.' : 'This permanently deletes the session history. The assessment and its media will remain.'" @update:model-value="(value) => { if (!value) deleteTarget = null }" @confirm="deleteSelected" />
  <ConfirmDialog :model-value="deleteAllConfirm" title="Delete all session history?" message="This permanently deletes all completed and interrupted session history. Active or prepared sessions will be preserved. Assessments and media will remain." @update:model-value="deleteAllConfirm = $event" @confirm="deleteAllHistory" />
</template>
