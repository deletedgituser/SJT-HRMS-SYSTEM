<script setup lang="ts">
import StatusBadge from '../layout/StatusBadge.vue'
defineProps<{ status: string }>()
</script>

<template><StatusBadge :status="status" /></template>
