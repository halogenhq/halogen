<script setup lang="ts">
import type { HTMLAttributes } from 'vue';
import { cn } from '@/lib/cn';

const { class: className } = defineProps<{
    class?: HTMLAttributes['class'];
}>();

const classes = [
    'mt-0.5 block min-w-0 truncate text-xs text-muted-foreground group-data-[state=error]/attachment:text-destructive/80',
    'max-w-full',
];
</script>

<template>
    <span data-slot="attachment-description" :class="cn(classes, className)"><slot /></span>
</template>
