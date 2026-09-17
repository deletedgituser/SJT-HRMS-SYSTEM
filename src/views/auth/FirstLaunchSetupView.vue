<script setup lang="ts">
import { reactive, ref } from "vue";
import { useRouter } from "vue-router";
import { useAuthStore } from "../../stores/auth";
import {
  validateAccount,
  type FieldErrors,
} from "../../validation/authValidation";
import { displayError } from "../../services/errorMapper";
const auth = useAuthStore();
const router = useRouter();
const form = reactive({
  fullName: "",
  username: "",
  password: "",
  confirmPassword: "",
  position: "",
  organization: "",
});
const errors = ref<FieldErrors>({});
const message = ref("");
async function submit() {
  errors.value = validateAccount(form, auth.passwordMinLength);
  if (Object.keys(errors.value).length) return;
  message.value = "";
  try {
    await auth.createInitialAccount(form);
    await router.replace("/dashboard");
  } catch (error) {
    message.value = displayError(error);
  }
}
</script>
<template>
  <v-card class="pa-8 my-auto"
    ><div class="text-overline text-primary">SJT PLATFORM</div>
    <h1 class="text-h4 mb-2">Create your account</h1>
    <p class="text-body-2 text-medium-emphasis mb-6">
      Set up the first local administrator account to begin.
    </p>
    <v-alert v-if="message" type="error" variant="tonal" class="mb-4">{{
      message
    }}</v-alert
    ><v-form @submit.prevent="submit"
      ><v-text-field
        v-model="form.fullName"
        label="Full name"
        autocomplete="name"
        :error-messages="errors.fullName"
      /><v-text-field
        v-model="form.username"
        label="Username"
        autocomplete="username"
        :error-messages="errors.username"
      /><v-text-field
        v-model="form.password"
        label="Password"
        type="password"
        autocomplete="new-password"
        :error-messages="errors.password"
      /><v-text-field
        v-model="form.confirmPassword"
        label="Confirm password"
        type="password"
        autocomplete="new-password"
        :error-messages="errors.confirmPassword"
      /><v-expansion-panels variant="accordion" class="mb-4"
        ><v-expansion-panel title="Optional profile details"
          ><v-expansion-panel-text
            ><v-text-field
              v-model="form.position"
              label="Position / role" /><v-text-field
              v-model="form.organization"
              label="Organization" /></v-expansion-panel-text></v-expansion-panel></v-expansion-panels
      ><v-btn
        block
        color="primary"
        size="large"
        type="submit"
        :loading="auth.loading"
        >Create account</v-btn
      ></v-form
    ></v-card
  >
</template>
