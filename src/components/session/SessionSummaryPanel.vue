<script setup lang="ts">
defineProps<{ title: string; stageType?: string | null; elapsed?: string; remaining?: string; candidateOpen: boolean; candidateStatus?: string }>()
</script>

<template>
  <v-card class="pa-5 session-summary-panel">
    <div class="text-overline">Current stage</div>
    <div class="text-h6">{{ title }}</div>
    <div class="text-body-2 text-medium-emphasis mt-2">{{ stageType || 'Waiting' }}</div>
    <v-divider class="my-4" />
    <div v-if="elapsed" class="d-flex justify-space-between text-body-2"><span>Elapsed</span><strong>{{ elapsed }}</strong></div>
    <div v-if="remaining" class="d-flex justify-space-between text-body-2 mt-2"><span>Remaining</span><strong>{{ remaining }}</strong></div>
    <div class="d-flex justify-space-between text-body-2 mt-4"><span>Candidate display</span><strong>{{ candidateStatus || (candidateOpen ? 'Open' : 'Closed') }}</strong></div>
  </v-card>
</template>
