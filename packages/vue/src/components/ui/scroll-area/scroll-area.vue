<script setup lang="ts">
import { ScrollArea as ScrollAreaRoot, ScrollAreaCorner, ScrollAreaViewport } from '@ui-sdk/vue/scroll-area';
import type { HTMLAttributes } from 'vue';
import { cn } from '@/lib/cn';
import ScrollBar from './scroll-bar.vue';

const { class: className } = defineProps<{ class?: HTMLAttributes['class'] }>();
</script>

<template>
    <ScrollAreaRoot :class="cn('relative', className)">
        <ScrollAreaViewport
            class="size-full rounded-[inherit] transition-[color,box-shadow] outline-none focus-visible:ring-[3px] focus-visible:ring-ring/50 focus-visible:outline-1"
        >
            <slot />
        </ScrollAreaViewport>
        <ScrollBar />
        <ScrollAreaCorner />
    </ScrollAreaRoot>
</template>
