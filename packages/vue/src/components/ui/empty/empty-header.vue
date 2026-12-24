<script setup lang="ts">
import type { HTMLAttributes } from 'vue';
import { cn } from '@/lib/cn';

const { class: className } = defineProps<{
    class?: HTMLAttributes['class'];
}>();

const classes = 'flex max-w-sm flex-col items-center gap-2';
</script>

<template>
    <div data-slot="empty-header" :class="cn(classes, className)"><slot /></div>
</template>
