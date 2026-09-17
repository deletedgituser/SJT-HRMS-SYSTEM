<script setup lang="ts">
const props = defineProps<{ status: string }>()
const color = () => {
  if (props.status === 'COMPLETED' || props.status === 'RUNNING') return 'success'
  if (props.status === 'ARCHIVED' || props.status === 'INTERRUPTED') return 'secondary'
  if (props.status === 'ERROR') return 'error'
  return 'primary'
}
</script>

<template><v-chip size="small" :color="color()" variant="tonal">{{ status }}</v-chip></template>
