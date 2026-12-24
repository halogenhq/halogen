<script setup lang="ts">
import type { HTMLAttributes } from 'vue';
import { cn } from '@/lib/cn';

const { class: className } = defineProps<{
    class?: HTMLAttributes['class'];
}>();

const classes = 'max-w-full min-w-0 flex-1 leading-tight group-data-[orientation=vertical]/attachment:px-1';
</script>

<template>
    <div data-slot="attachment-content" :class="cn(classes, className)"><slot /></div>
</template>
