<script setup lang="ts">
defineProps<{ message?: string }>();
</script>
<template>
  <div v-if="message" class="text-error text-caption mt-1">{{ message }}</div>
</template>
