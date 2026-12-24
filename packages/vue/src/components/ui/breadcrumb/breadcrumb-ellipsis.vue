<script setup lang="ts">
import { MoreHorizontalIcon } from '@lucide/vue';
import type { HTMLAttributes } from 'vue';
import { cn } from '@/lib/cn';

const { class: className } = defineProps<{
    class?: HTMLAttributes['class'];
}>();

const classes = 'flex size-5 items-center justify-center [&>svg]:size-4';
</script>

<template>
    <span data-slot="breadcrumb-ellipsis" role="presentation" aria-hidden="true" :class="cn(classes, className)"
        ><slot><MoreHorizontalIcon /><span class="sr-only">More</span></slot></span
    >
</template>
