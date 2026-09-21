<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import { useRouter } from 'vue-router'
import { useAssessmentStore } from '../../stores/assessment'
import PageHeader from '../../components/layout/PageHeader.vue'
import EmptyState from '../../components/feedback/EmptyState.vue'
import LoadingState from '../../components/feedback/LoadingState.vue'
import StatusBadge from '../../components/layout/StatusBadge.vue'
import ConfirmDialog from '../../components/ConfirmDialog.vue'
import type { Assessment } from '../../types/assessment'
import { displayError } from '../../services/errorMapper'
import { useTransientFeedback } from '../../composables/useTransientFeedback'

const router = useRouter(); const store = useAssessmentStore(); const search = ref(''); const message = useTransientFeedback().message; const success = useTransientFeedback().message; const action = ref<'delete' | 'archive' | null>(null); const target = ref<Assessment | null>(null)
onMounted(() => store.list().catch((error) => { message.value = displayError(error) }))
const filtered = computed(() => { const value = search.value.trim().toLowerCase(); return value ? store.assessments.filter((item) => `${item.title} ${item.description}`.toLowerCase().includes(value)) : store.assessments })
function ask(value: 'delete' | 'archive', assessment: Assessment) { action.value = value; target.value = assessment }
async function confirmAction() { if (!target.value || !action.value) return; message.value = ''; success.value = ''; const selectedAction = action.value; const selectedId = target.value.id; try { if (selectedAction === 'delete') { await store.remove(selectedId); success.value = 'Assessment deleted successfully.' } else { await store.archive(selectedId); success.value = 'Assessment archived successfully.' } } catch (error) { message.value = displayError(error) } finally { target.value = null; action.value = null } }
async function duplicate(assessment: Assessment) { try { await store.duplicate(assessment.id); success.value = 'Assessment duplicated successfully.' } catch (error) { message.value = displayError(error) } }
</script>

<template>
  <PageHeader title="Assessments" description="Create and organize the scenarios used in your SJT sessions."><template #actions><v-btn color="primary" prepend-icon="mdi-plus" @click="router.push('/assessments/new')">Create assessment</v-btn></template></PageHeader>
  <v-alert v-if="message" type="error" variant="tonal" class="mb-4">{{ message }}</v-alert>
  <v-alert v-if="success" type="success" variant="tonal" class="mb-4">{{ success }}</v-alert>
  <LoadingState v-if="store.loading" label="Loading assessments…" />
  <EmptyState v-else-if="!store.assessments.length" title="No assessments yet" description="Create your first assessment to begin building an SJT workflow." icon="mdi-clipboard-text-outline"><v-btn color="primary" @click="router.push('/assessments/new')">Create assessment</v-btn></EmptyState>
  <template v-else><v-text-field v-model="search" class="mb-4" max-width="420" prepend-inner-icon="mdi-magnify" label="Search assessments" clearable hide-details /><v-row><v-col v-for="assessment in filtered" :key="assessment.id" cols="12" md="6" xl="4"><v-card class="assessment-card pa-5 h-100"><div class="d-flex justify-space-between align-start ga-3"><div class="text-h6 text-truncate" :title="assessment.title">{{ assessment.title }}</div><StatusBadge :status="assessment.status" /></div><p class="assessment-card__description text-body-2 text-medium-emphasis mt-3">{{ assessment.description || 'No description added.' }}</p><v-spacer /><v-card-actions class="assessment-card-actions px-0 mt-4"><v-btn color="primary" variant="tonal" prepend-icon="mdi-pencil-outline" @click="router.push(`/assessments/${assessment.id}/edit`)">Edit</v-btn><v-btn color="primary" variant="outlined" prepend-icon="mdi-eye-outline" @click="router.push(`/assessments/${assessment.id}/preview`)">Preview</v-btn><v-btn color="error" variant="text" prepend-icon="mdi-delete-outline" :disabled="store.loading" @click="ask('delete', assessment)">Delete</v-btn><v-menu><template #activator="{ props }"><v-btn v-bind="props" icon="mdi-dots-vertical" variant="text" aria-label="More assessment actions" /></template><v-list><v-list-item prepend-icon="mdi-content-copy" title="Duplicate" @click="duplicate(assessment)" /><v-list-item v-if="assessment.status !== 'ARCHIVED'" prepend-icon="mdi-archive-outline" title="Archive" @click="ask('archive', assessment)" /></v-list></v-menu></v-card-actions></v-card></v-col></v-row><EmptyState v-if="!filtered.length" title="No matching assessments" description="Try a different search term." /></template>
  <ConfirmDialog :model-value="Boolean(target)" :title="action === 'delete' ? 'Delete assessment?' : 'Archive assessment?'" :message="action === 'delete' ? 'This permanently removes the assessment and its unused stages and media. Assessments used by session history cannot be deleted; archive them instead.' : 'Archived assessments remain available for historical records.'" @update:model-value="(value) => { if (!value) { target = null; action = null } }" @confirm="confirmAction" />
</template>
