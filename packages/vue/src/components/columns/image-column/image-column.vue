<script setup lang="ts">
import type { ImageColumn, ResourceRecord } from '@halogenhq/core';
import { imagesOf } from '@halogenhq/core/files';
import { awaitsLazyState } from '@halogenhq/core/table';
import { ImageIcon } from '@lucide/vue';
import { computed } from 'vue';
import IconBox from './icon-box.vue';
import ImageValue from './image-value.vue';
import { LazyPlaceholder } from '@/components/columns/placeholder';
import { useTranslator } from '@/lib/i18n';

const { column, value, record } = defineProps<{ column: ImageColumn; value: unknown; record: ResourceRecord }>();

// In pixels.
const SIZE = 40;

const t = useTranslator();
// The room of an image, so that the rows and the column keep their size without one.
const box = computed(() => {
    const height = column.size ?? SIZE;
    return { height: `${height}px`, width: `${column.imageWidth ?? height}px` };
});
// A list without images is as empty as any other cell. A column of one image keeps its room.
const showsValue = computed(() => column.defaultUrl || Array.isArray(value) || imagesOf(value).length > 0);
</script>

<template>
    <LazyPlaceholder v-if="awaitsLazyState(column, record)" :label="column.label" :box="box" />
    <ImageValue v-else-if="showsValue" :format="column" :value="value" :size="SIZE" />
    <IconBox v-else :icon="ImageIcon" :text="t('values.no_image')" :circular="column.circular" :style="box" />
</template>
