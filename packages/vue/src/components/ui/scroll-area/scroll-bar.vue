<script setup lang="ts">
import { ScrollAreaScrollbar, ScrollAreaThumb } from '@ui-sdk/vue/scroll-area';
import type { HTMLAttributes } from 'vue';
import { cn } from '@/lib/cn';

const { orientation = 'vertical', class: className } = defineProps<{
    orientation?: 'vertical' | 'horizontal';
    class?: HTMLAttributes['class'];
}>();

const classes =
    'flex touch-none p-px transition-colors select-none data-horizontal:h-2.5 data-horizontal:flex-col data-horizontal:border-t data-horizontal:border-t-transparent data-vertical:h-full data-vertical:w-2.5 data-vertical:border-s data-vertical:border-s-transparent';
</script>

<template>
    <ScrollAreaScrollbar :orientation="orientation" :class="cn(classes, className)">
        <ScrollAreaThumb class="relative flex-1 rounded-full bg-border" />
    </ScrollAreaScrollbar>
</template>
