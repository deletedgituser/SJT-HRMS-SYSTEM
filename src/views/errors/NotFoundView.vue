<script setup lang="ts">
import { useRouter } from "vue-router";
const router = useRouter();
</script>
<template>
  <v-card class="pa-8 text-center ma-auto" max-width="520"
    ><v-icon icon="mdi-map-marker-question-outline" size="56" color="primary" />
    <div class="text-h5 mt-4">Page not found</div>
    <p class="text-body-2 text-medium-emphasis my-3">
      The requested page does not exist.
    </p>
    <v-btn color="primary" @click="router.replace('/dashboard')"
      >Return to dashboard</v-btn
    ></v-card
  >
</template>
