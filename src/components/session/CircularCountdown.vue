<script setup lang="ts">
import { computed } from 'vue'

const props = withDefaults(defineProps<{ remaining?: number | null; duration?: number | null; waiting?: boolean; size?: number }>(), { size: 280 })
const fraction = computed(() => props.waiting ? 1 : Math.max(0, Math.min(1, (props.remaining ?? 0) / Math.max(props.duration ?? 1, 1))))
const percent = computed(() => fraction.value * 100)
const color = computed(() => props.waiting || percent.value > 75 ? 'var(--countdown-green)' : percent.value >= 50 ? 'var(--countdown-yellow)' : percent.value >= 25 ? 'var(--countdown-orange)' : 'var(--countdown-red)')
const style = computed(() => ({ '--countdown-progress': `${percent.value}%`, '--countdown-color': color.value, '--countdown-size': `${props.size}px` }))
</script>

<template>
  <div class="circular-countdown" :style="style" role="progressbar" :aria-valuemin="0" :aria-valuemax="duration || 0" :aria-valuenow="waiting ? 0 : (remaining || 0)" aria-label="Time remaining">
    <div class="circular-countdown__track" />
    <div v-if="waiting" class="circular-countdown__label">Ready</div>
  </div>
</template>
