<script setup lang="ts">
import { onMounted, ref } from 'vue'
import { useRouter } from 'vue-router'
import { useAssessmentStore } from '../../stores/assessment'
import { useSessionStore } from '../../stores/session'
import { useSettingsStore } from '../../stores/settings'
import { sessionService } from '../../services/sessionService'
import type { DisplayInfo } from '../../types/session'
import PageHeader from '../../components/layout/PageHeader.vue'
import { displayError } from '../../services/errorMapper'

const router = useRouter(); const assessments = useAssessmentStore(); const session = useSessionStore(); const settings = useSettingsStore(); const displays = ref<DisplayInfo[]>([]); const assessmentId = ref(''); const reference = ref(''); const displayId = ref<string | undefined>(); const message = ref(''); const submitting = ref(false)
onMounted(async () => { try { await Promise.all([assessments.list(), settings.load()]); displays.value = await sessionService.displays(); displayId.value = settings.settings?.preferredDisplayId || displays.value[0]?.id } catch (cause) { message.value = (cause as Error).message } })
async function start() { if (submitting.value) return; message.value = ''; if (!assessmentId.value) { message.value = 'Select an assessment.'; return } const selected = assessments.assessments.find((item) => item.id === assessmentId.value); if (!selected) { message.value = 'The selected assessment is unavailable.'; return } submitting.value = true; try { await assessments.open(selected.id); if (!assessments.stages.length) { message.value = 'Add at least one valid stage before starting a session.'; return } await session.start({ assessmentId: selected.id, candidateReference: reference.value.trim() || undefined, displayId: displayId.value }); await router.replace('/session/control') } catch (cause) { message.value = displayError(cause) } finally { submitting.value = false } }
</script>

<template>
  <PageHeader title="Start SJT session" description="Prepare the assessment and candidate display before beginning."><template #actions><v-btn variant="text" @click="router.push('/sessions')">Back to sessions</v-btn></template></PageHeader>
  <v-card class="pa-6" max-width="720"><v-alert v-if="message" type="error" variant="tonal" class="mb-4">{{ message }}</v-alert><v-select v-model="assessmentId" label="Assessment" :items="assessments.assessments.filter((item) => item.status !== 'ARCHIVED')" item-title="title" item-value="id" /><v-text-field v-model="reference" label="Candidate / reference" hint="Optional" persistent-hint /><v-select v-model="displayId" label="Candidate display" :items="displays" item-title="label" item-value="id" /><v-alert type="info" variant="tonal" class="mb-4">A separate resizable candidate display window will open. You can move or resize it onto the extended monitor.</v-alert><v-btn color="primary" :loading="submitting || session.loading" :disabled="submitting" @click="start">Prepare session</v-btn></v-card>
</template>
