<script setup lang="ts">
import type { HTMLAttributes } from 'vue';
import { cn } from '@/lib/cn';

const { class: className } = defineProps<{
    class?: HTMLAttributes['class'];
}>();

const classes = 'line-clamp-1 flex w-fit items-center gap-2 text-sm leading-snug font-medium underline-offset-4';
</script>

<template>
    <div data-slot="item-title" :class="cn(classes, className)"><slot /></div>
</template>
