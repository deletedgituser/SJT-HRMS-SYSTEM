<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import { useRouter } from 'vue-router'
import { useAuthStore } from '../../stores/auth'
import { useAssessmentStore } from '../../stores/assessment'
import { sessionService } from '../../services/sessionService'
import { displayError } from '../../services/errorMapper'
import type { SessionSummary } from '../../types/session'
import LoadingState from '../../components/feedback/LoadingState.vue'
import ErrorState from '../../components/feedback/ErrorState.vue'
import EmptyState from '../../components/feedback/EmptyState.vue'

const router = useRouter()
const auth = useAuthStore()
const assessments = useAssessmentStore()
const sessions = ref<SessionSummary[]>([])
const loading = ref(true)
const error = ref('')
const recentSessions = computed(() => sessions.value.slice(0, 5))

async function load() {
  loading.value = true
  error.value = ''
  try {
    const [, sessionRecords] = await Promise.all([assessments.list(), sessionService.list()])
    sessions.value = sessionRecords
  } catch (cause) {
    error.value = displayError(cause)
  } finally {
    loading.value = false
  }
}

onMounted(load)
</script>

<template>
  <div class="d-flex justify-space-between align-center mb-6">
    <div>
      <h1 class="text-h4">Dashboard</h1>
      <p class="text-body-1 text-medium-emphasis">Welcome back, {{ auth.user?.fullName }}.</p>
    </div>
    <v-btn color="primary" prepend-icon="mdi-plus" @click="router.push('/assessments/new')">Create Assessment</v-btn>
  </div>

  <LoadingState v-if="loading" label="Loading dashboard data…" />
  <ErrorState v-else-if="error" :message="error" retry-label="Retry" @retry="load" />
  <template v-else>
    <v-row>
      <v-col cols="12" md="4"><v-card class="pa-5"><div class="text-body-2 text-medium-emphasis">Assessments</div><div class="text-h3 mt-2">{{ assessments.assessments.length }}</div><div class="text-caption">{{ assessments.assessments.length ? 'Available assessments' : 'No assessments created yet' }}</div></v-card></v-col>
      <v-col cols="12" md="4"><v-card class="pa-5"><div class="text-body-2 text-medium-emphasis">Recent sessions</div><div class="text-h3 mt-2">{{ sessions.length }}</div><div class="text-caption">{{ sessions.length ? 'Session records available' : 'Session history will appear here' }}</div></v-card></v-col>
      <v-col cols="12" md="4"><v-card class="pa-5"><div class="text-body-2 text-medium-emphasis">Application status</div><div class="text-h6 mt-3" :class="auth.startupError ? 'text-error' : 'text-success'"><v-icon :icon="auth.startupError ? 'mdi-alert-circle' : 'mdi-check-circle'" size="small" /> {{ auth.startupError ? 'Needs attention' : 'Local and ready' }}</div><div class="text-caption">{{ auth.startupError ? 'Local runtime initialization needs attention' : 'Offline foundation active' }}</div></v-card></v-col>
    </v-row>

    <v-card v-if="recentSessions.length" class="pa-5 mt-6"><div class="d-flex justify-space-between align-center mb-3"><div class="text-h6">Recent sessions</div><v-btn variant="text" @click="router.push('/sessions')">View all</v-btn></div><v-list lines="two"><v-list-item v-for="session in recentSessions" :key="session.id" :title="session.assessmentTitle" :subtitle="`${session.candidateReference || 'No candidate reference'} · ${new Date(session.startedAt).toLocaleString()}`" @click="router.push(`/sessions/${session.id}`)"><template #append><v-chip size="small" variant="tonal">{{ session.status }}</v-chip></template></v-list-item></v-list></v-card>
    <EmptyState v-else class="mt-6" title="No sessions yet" description="Completed and interrupted sessions will appear here." icon="mdi-play-box-outline"><v-btn color="primary" @click="router.push('/sessions/setup')">Start session</v-btn></EmptyState>
  </template>
</template>
