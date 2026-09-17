<script setup lang="ts">
import { reactive, ref } from "vue";
import { useRoute, useRouter } from "vue-router";
import { useAuthStore } from "../../stores/auth";
const auth = useAuthStore();
const router = useRouter();
const route = useRoute();
const form = reactive({ username: "", password: "" });
const message = ref("");
async function submit() {
  message.value = "";
  try {
    await auth.login(form);
    const redirect =
      typeof route.query.redirect === "string" &&
      route.query.redirect.startsWith("/")
        ? route.query.redirect
        : "/dashboard";
    await router.replace(redirect);
  } catch (error) {
    form.password = "";
    message.value = (error as Error).message;
  }
}
</script>
<template>
  <v-card class="pa-8 my-auto">
    <div class="text-overline text-primary">SJT PLATFORM</div>
    <h1 class="text-h4 mb-2">Welcome back</h1>
    <p class="text-body-2 text-medium-emphasis mb-6">
      Sign in to manage your assessment sessions.
    </p>
    <v-alert v-if="auth.startupError" type="error" variant="tonal" class="mb-4">
      The desktop runtime is unavailable. Start the application with
      <code>npm run tauri dev</code>.
    </v-alert>
    <v-alert v-else-if="message" type="error" variant="tonal" class="mb-4">{{ message }}</v-alert>
    <v-form v-if="!auth.startupError" @submit.prevent="submit">
      <v-text-field v-model="form.username" label="Username" autocomplete="username" />
      <v-text-field v-model="form.password" label="Password" type="password" autocomplete="current-password" />
      <v-btn block color="primary" size="large" type="submit" :loading="auth.loading">Sign in</v-btn>
      <div v-if="auth.setupRequired" class="text-center text-body-2 mt-5">
        First launch?
        <v-btn variant="text" color="primary" size="small" class="px-1" @click="router.push('/setup')">
          Create the first account
        </v-btn>
      </div>
    </v-form>
  </v-card>
</template>
