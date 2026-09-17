<script setup lang="ts">
defineProps<{ message: string }>()
</script>

<template><v-alert type="success" variant="tonal" role="status">{{ message }}</v-alert></template>
