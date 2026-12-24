<script setup lang="ts">
import type { HTMLAttributes } from 'vue';
import { cn } from '@/lib/cn';

const { class: className } = defineProps<{ class?: HTMLAttributes['class'] }>();

const classes = 'flex w-full min-w-0 flex-col gap-0';
</script>

<template>
    <ul data-slot="sidebar-menu" data-sidebar="menu" :class="cn(classes, className)">
        <slot />
    </ul>
</template>
