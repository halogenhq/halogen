<script setup lang="ts">
import { isBuiltin, type Component } from '@halogenhq/core';
import { computed } from 'vue';
import { Skeleton } from '@/components/ui/skeleton';

const { component } = defineProps<{ component: Component }>();
const rows = computed(() =>
    isBuiltin(component) && component.component === 'Textarea' ? (component.rows ?? 4) : undefined,
);
const height = computed(() => {
    if (!isBuiltin(component)) return 'h-8';
    switch (component.component) {
        case 'RichEditor':
        case 'MarkdownEditor':
        case 'CodeEditor':
            return 'h-50';
        case 'FileUpload':
        case 'Repeater':
        case 'Builder':
        case 'KeyValue':
            return 'h-24';
        default:
            return 'h-8';
    }
});
</script>

<template>
    <Skeleton v-if="rows" class="text-base md:text-sm" :style="{ height: `calc(${rows}lh + 1rem + 2px)` }" />
    <Skeleton v-else :class="height" />
</template>
