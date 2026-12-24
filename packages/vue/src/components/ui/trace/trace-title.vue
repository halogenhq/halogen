<script setup lang="ts">
import type { HTMLAttributes } from 'vue';
import { cn } from '@/lib/cn';

const { class: className } = defineProps<{
    class?: HTMLAttributes['class'];
}>();

const classes = 'min-w-0 truncate motion-reduce:shimmer-none';
</script>

<template>
    <span data-slot="trace-title" :class="cn(classes, className)"><slot /></span>
</template>
