<script setup lang="ts">
import { MoreHorizontalIcon } from '@lucide/vue';
import type { HTMLAttributes } from 'vue';
import { cn } from '@/lib/cn';

const { class: className } = defineProps<{
    class?: HTMLAttributes['class'];
}>();

const classes = "flex size-8 items-center justify-center [&_svg:not([class*='size-'])]:size-4";
</script>

<template>
    <span data-slot="pagination-ellipsis" aria-hidden="true" :class="cn(classes, className)"
        ><slot><MoreHorizontalIcon /><span class="sr-only">More pages</span></slot></span
    >
</template>
