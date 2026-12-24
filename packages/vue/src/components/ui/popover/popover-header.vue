<script setup lang="ts">
import type { HTMLAttributes } from 'vue';
import { cn } from '@/lib/cn';

const { class: className } = defineProps<{
    class?: HTMLAttributes['class'];
}>();

const classes = 'flex flex-col gap-0.5 text-sm';
</script>

<template>
    <div data-slot="popover-header" :class="cn(classes, className)"><slot /></div>
</template>
