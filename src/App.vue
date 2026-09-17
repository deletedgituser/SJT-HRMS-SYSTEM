<script setup lang="ts">
import { computed } from "vue";
import { useAuthStore } from "./stores/auth";
import AppLayout from "./layouts/AppLayout.vue";
import AuthLayout from "./layouts/AuthLayout.vue";
import CandidateLayout from "./layouts/CandidateLayout.vue";
import ToastHost from "./components/feedback/ToastHost.vue";
import { useRoute } from "vue-router";
const auth = useAuthStore();
const route = useRoute();
const layout = computed(() =>
  route.path === "/candidate-display"
    ? CandidateLayout
    : auth.authenticated
      ? AppLayout
      : AuthLayout,
);
</script>
<template>
  <component :is="layout"><router-view /></component>
  <ToastHost />
</template>
