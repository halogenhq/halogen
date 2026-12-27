<script setup lang="ts">
import { CELL_DESCRIPTION, CELL_ITEMS } from '@/components/columns/text-column';
import { cn } from '@/lib/cn';

// The value alone, or over the muted line that describes it.
const { text } = defineProps<{ text?: string }>();
</script>

<template>
    <span v-if="text" :class="cn('inline-flex flex-col', CELL_ITEMS)">
        <slot />
        <span data-cell-description="" :class="cn('text-xs text-muted-foreground', CELL_DESCRIPTION)"
            ><bdi>{{ text }}</bdi></span
        >
    </span>
    <slot v-else />
</template>
