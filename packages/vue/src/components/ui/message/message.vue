<script setup lang="ts">
import type { HTMLAttributes } from 'vue';
import { cn } from '@/lib/cn';

const { align = 'start', class: className } = defineProps<{
    align?: 'start' | 'end';
    class?: HTMLAttributes['class'];
}>();

const classes = 'group/message relative flex w-full min-w-0 gap-2 text-sm data-[align=end]:flex-row-reverse';
</script>

<template>
    <div data-slot="message" :data-align="align" :class="cn(classes, className)"><slot /></div>
</template>
