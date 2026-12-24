<script setup lang="ts">
import type { HTMLAttributes } from 'vue';
import { cn } from '@/lib/cn';

const { class: className } = defineProps<{
    class?: HTMLAttributes['class'];
}>();

const classes = 'w-full text-sm';
</script>

<template>
    <div data-slot="sidebar-group-content" data-sidebar="group-content" :class="cn(classes, className)"><slot /></div>
</template>
