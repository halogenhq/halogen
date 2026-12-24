<script setup lang="ts">
import type { HTMLAttributes } from 'vue';
import { cn } from '@/lib/cn';

const { class: className } = defineProps<{
    class?: HTMLAttributes['class'];
}>();

const classes = 'flex w-full max-w-sm min-w-0 flex-col items-center gap-2.5 text-sm text-balance';
</script>

<template>
    <div data-slot="empty-content" :class="cn(classes, className)"><slot /></div>
</template>
