<script setup lang="ts">
import type { HTMLAttributes } from 'vue';
import { cn } from '@/lib/cn';

const { class: className } = defineProps<{
    class?: HTMLAttributes['class'];
}>();

const classes =
    'ms-auto text-xs tracking-widest text-muted-foreground group-focus/dropdown-menu-item:text-accent-foreground';
</script>

<template>
    <span data-slot="dropdown-menu-shortcut" :class="cn(classes, className)"><slot /></span>
</template>
