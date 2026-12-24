<script setup lang="ts">
import type { HTMLAttributes } from 'vue';
import { cn } from '@/lib/cn';

const { class: className } = defineProps<{
    class?: HTMLAttributes['class'];
}>();

const classes = 'text-sm font-medium tracking-tight';
</script>

<template>
    <div data-slot="empty-title" :class="cn(classes, className)"><slot /></div>
</template>
