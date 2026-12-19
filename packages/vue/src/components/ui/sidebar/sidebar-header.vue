<script setup lang="ts">
import type { HTMLAttributes } from 'vue';
import { cn } from '@/lib/cn';

const { class: className } = defineProps<{ class?: HTMLAttributes['class'] }>();

const classes = 'flex flex-col gap-2 p-2';
</script>

<template>
    <div data-slot="sidebar-header" data-sidebar="header" :class="cn(classes, className)">
        <slot />
    </div>
</template>
