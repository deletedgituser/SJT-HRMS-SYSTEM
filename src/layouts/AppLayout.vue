<script setup lang="ts">
import AppSidebar from '../components/AppSidebar.vue'
import AppHeader from '../components/AppHeader.vue'
import LoadingState from '../components/feedback/LoadingState.vue'
import { useAuthStore } from '../stores/auth'

const auth = useAuthStore()
</script>

<template>
  <v-app>
    <AppSidebar /><AppHeader />
    <v-main class="app-main"><v-container fluid class="pa-6"><LoadingState v-if="!auth.initialized" label="Preparing the desktop application…" /><slot v-else /></v-container></v-main>
  </v-app>
</template>
