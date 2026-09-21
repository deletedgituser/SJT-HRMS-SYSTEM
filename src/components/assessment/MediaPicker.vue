<script setup lang="ts">
import { computed } from 'vue'
import type { MediaRecord } from '../../types/media'
import MediaThumbnail from './MediaThumbnail.vue'
import { mediaDebug } from '../../utils/mediaDiagnostics'

const props = withDefaults(defineProps<{
  modelValue?: string
  media: MediaRecord[]
  mediaUrls?: Record<string, string>
  label?: string
  videoOnly?: boolean
}>(), { label: 'Video or audio media', videoOnly: false })
defineEmits<{ 'update:modelValue': [value: string | undefined] }>()
const items = computed(() => props.videoOnly ? props.media.filter((item) => item.mediaType === 'VIDEO') : props.media)
</script>

<template>
  <v-select
    :model-value="modelValue"
    :label="label"
    :items="items"
    item-title="originalFilename"
    item-value="id"
    clearable
    @update:menu="(open) => mediaDebug(open ? 'select menu opened' : 'select menu closed')"
    @update:model-value="$emit('update:modelValue', $event || undefined)"
  >
    <template #selection="{ item }">
      <div class="media-option media-option--selection">
        <MediaThumbnail :media="item.raw" :media-url="mediaUrls?.[item.raw.id]" size="small" />
        <span class="media-option__name">{{ item.raw.originalFilename }}</span>
      </div>
    </template>
    <template #item="{ props: itemProps, item }">
      <v-list-item v-bind="itemProps" title="">
        <template #prepend>
          <MediaThumbnail :media="item.raw" :media-url="mediaUrls?.[item.raw.id]" size="small" />
        </template>
        <v-list-item-title :title="item.raw.originalFilename">{{ item.raw.originalFilename }}</v-list-item-title>
        <v-list-item-subtitle>{{ item.raw.mediaType }} · {{ Math.round(item.raw.fileSizeBytes / 1024) }} KB</v-list-item-subtitle>
      </v-list-item>
    </template>
  </v-select>
</template>
