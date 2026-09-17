<script setup lang="ts">
import { useRouter } from 'vue-router'
import { useAuthStore } from '../stores/auth'

const router = useRouter(); const auth = useAuthStore()
const links = [
  { label: 'Dashboard', to: '/dashboard', icon: 'mdi-view-dashboard-outline' },
  { label: 'Assessments', to: '/assessments', icon: 'mdi-clipboard-text-outline' },
  { label: 'Sessions', to: '/sessions', icon: 'mdi-play-box-outline' },
  { label: 'Settings', to: '/settings', icon: 'mdi-cog-outline' },
  { label: 'About', to: '/about', icon: 'mdi-information-outline' },
]
async function signOut() { await auth.logout(); await router.replace('/login') }
</script>

<template>
  <v-navigation-drawer permanent width="248" class="border-e" :disabled="!auth.initialized">
    <div class="pa-5"><div class="text-overline text-primary">SJT PLATFORM</div><div class="text-h6 font-weight-bold">Control center</div></div>
    <v-divider /><v-list nav class="pa-3"><v-list-item v-for="link in links" :key="link.to" :to="link.to" :prepend-icon="link.icon" :title="link.label" :aria-label="link.label" rounded="lg" /></v-list>
    <template #append><div class="pa-3"><v-btn block variant="text" color="secondary" prepend-icon="mdi-logout" :disabled="!auth.initialized || auth.loading" @click="signOut">Sign out</v-btn></div></template>
  </v-navigation-drawer>
</template>
