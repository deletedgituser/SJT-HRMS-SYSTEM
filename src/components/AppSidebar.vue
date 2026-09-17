<script setup lang="ts">
import { onMounted, ref, watch } from 'vue'
import { useRouter } from 'vue-router'
import { useAuthStore } from '../stores/auth'

const router = useRouter(); const auth = useAuthStore()
const collapsed = ref(false)
const sidebarStorageKey = 'sjt.sidebar.collapsed'
const links = [
  { label: 'Dashboard', to: '/dashboard', icon: 'mdi-view-dashboard-outline' },
  { label: 'Assessments', to: '/assessments', icon: 'mdi-clipboard-text-outline' },
  { label: 'Sessions', to: '/sessions', icon: 'mdi-play-box-outline' },
  { label: 'Settings', to: '/settings', icon: 'mdi-cog-outline' },
  { label: 'About', to: '/about', icon: 'mdi-information-outline' },
]
async function signOut() { await auth.logout(); await router.replace('/login') }
function toggleSidebar() { collapsed.value = !collapsed.value }
onMounted(() => { collapsed.value = localStorage.getItem(sidebarStorageKey) === 'true' })
watch(collapsed, (value) => localStorage.setItem(sidebarStorageKey, String(value)))
</script>

<template>
  <v-navigation-drawer permanent :rail="collapsed" width="248" class="border-e" :disabled="!auth.initialized">
    <div class="app-sidebar__brand pa-3">
      <div v-if="!collapsed" class="app-sidebar__brand-copy"><div class="text-overline text-primary">SJT PLATFORM</div><div class="text-h6 font-weight-bold">Control center</div></div>
      <v-btn icon variant="text" :aria-label="collapsed ? 'Expand navigation' : 'Collapse navigation'" :title="collapsed ? 'Expand navigation' : 'Collapse navigation'" @click="toggleSidebar"><v-icon :icon="collapsed ? 'mdi-chevron-right' : 'mdi-chevron-left'" /></v-btn>
    </div>
    <v-divider /><v-list nav class="pa-3"><v-tooltip v-for="link in links" :key="link.to" location="end"><template #activator="{ props }"><v-list-item v-bind="props" :to="link.to" :prepend-icon="link.icon" :title="collapsed ? undefined : link.label" :aria-label="link.label" rounded="lg" /></template><span>{{ link.label }}</span></v-tooltip></v-list>
    <template #append><div class="pa-3"><v-btn v-if="collapsed" icon="mdi-logout" variant="text" color="secondary" aria-label="Sign out" title="Sign out" :disabled="!auth.initialized || auth.loading" @click="signOut" /><v-btn v-else block variant="text" color="secondary" prepend-icon="mdi-logout" :disabled="!auth.initialized || auth.loading" @click="signOut">Sign out</v-btn></div></template>
  </v-navigation-drawer>
</template>
