<script setup lang="ts">
import type { HTMLAttributes } from 'vue';
import { cn } from '@/lib/cn';

// The input that a part of UI SDK, such as a combobox's, draws in an input group. The group's own input is a control of
// UI SDK too: it hears a key first, and puts the value that the part holds back before the part reads what was typed.
defineOptions({ inheritAttrs: false });
const { class: className } = defineProps<{ class?: HTMLAttributes['class'] }>();

const classes =
    'h-8 w-full min-w-0 flex-1 rounded-none border-0 border-input bg-transparent px-2.5 py-1 text-base shadow-none ring-0 transition-colors outline-none file:h-6 file:text-sm file:font-medium placeholder:text-muted-foreground focus-visible:border-ring focus-visible:ring-0 focus-visible:ring-ring/50 disabled:pointer-events-none disabled:cursor-not-allowed disabled:bg-transparent disabled:opacity-50 aria-invalid:border-destructive aria-invalid:ring-0 aria-invalid:ring-destructive/20 md:text-sm dark:bg-transparent dark:disabled:bg-transparent dark:aria-invalid:border-destructive/50 dark:aria-invalid:ring-destructive/40';
</script>

<template>
    <input v-bind="$attrs" data-slot="input-group-control" :class="cn(classes, className)" />
</template>
