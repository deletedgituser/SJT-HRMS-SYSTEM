<script setup lang="ts">
import { computed } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { useAuthStore } from '../stores/auth'

const route = useRoute(); const router = useRouter(); const auth = useAuthStore()
const title = computed(() => String(route.meta.title || 'Competency Assessment Simulator'))
async function signOut() { await auth.logout(); await router.replace('/login') }
</script>

<template>
  <v-app-bar flat border="b" color="surface">
    <v-app-bar-title><span class="text-subtitle-1 font-weight-bold">CAS</span><span class="text-body-2 text-medium-emphasis ml-4">{{ title }}</span></v-app-bar-title>
    <div class="text-body-2 text-medium-emphasis mr-3">{{ auth.user?.fullName || auth.user?.username }}</div>
    <v-btn icon="mdi-logout" variant="text" aria-label="Sign out" @click="signOut" />
  </v-app-bar>
</template>
