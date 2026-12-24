<script setup lang="ts">
import type { ImageColumn, ResourceRecord } from '@halogenhq/core';
import { imagesOf } from '@halogenhq/core/files';
import { ImageIcon } from '@lucide/vue';
import ImageValue from './image-value.vue';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';

const { column, value } = defineProps<{ column: ImageColumn; value: unknown; record: ResourceRecord }>();

// In pixels.
const SIZE = 40;

const t = useTranslator();
</script>

<template>
    <ImageValue v-if="column.defaultUrl || imagesOf(value).length > 0" :format="column" :value="value" :size="SIZE" />
    <!-- Holds the room of an image, so that the rows and the column keep their size. -->
    <span
        v-else
        :style="{ height: `${column.size ?? SIZE}px`, width: `${column.imageWidth ?? column.size ?? SIZE}px` }"
        :class="
            cn(
                'inline-flex items-center justify-center bg-muted align-middle text-muted-foreground',
                column.circular ? 'rounded-full' : 'rounded-sm',
            )
        "
    >
        <ImageIcon aria-hidden="true" class="size-4" />
        <span class="sr-only">{{ t('values.no_image') }}</span>
    </span>
</template>
