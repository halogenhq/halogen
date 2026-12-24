<script setup lang="ts">
import type { HTMLAttributes } from 'vue';
import { cn } from '@/lib/cn';

const { class: className } = defineProps<{
    class?: HTMLAttributes['class'];
}>();

const classes = 'shrink-0 text-muted-foreground/70 tabular-nums';
</script>

<template>
    <span data-slot="trace-description" :class="cn(classes, className)"><slot /></span>
</template>
