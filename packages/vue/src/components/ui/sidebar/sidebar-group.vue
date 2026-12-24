<script setup lang="ts">
import type { HTMLAttributes } from 'vue';
import { cn } from '@/lib/cn';

const { class: className } = defineProps<{ class?: HTMLAttributes['class'] }>();

const classes = 'relative flex w-full min-w-0 flex-col p-2';
</script>

<template>
    <div data-slot="sidebar-group" data-sidebar="group" :class="cn(classes, className)">
        <slot />
    </div>
</template>
