<script setup lang="ts">
import type { HTMLAttributes } from 'vue';
import { cn } from '@/lib/cn';

const { class: className } = defineProps<{
    class?: HTMLAttributes['class'];
}>();

const classes = 'mx-auto flex w-full justify-center';
</script>

<template>
    <nav data-slot="pagination" role="navigation" aria-label="pagination" :class="cn(classes, className)"><slot /></nav>
</template>
