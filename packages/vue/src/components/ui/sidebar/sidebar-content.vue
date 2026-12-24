<script setup lang="ts">
import type { HTMLAttributes } from 'vue';
import { cn } from '@/lib/cn';

const { class: className } = defineProps<{ class?: HTMLAttributes['class'] }>();

const classes =
    'no-scrollbar flex min-h-0 flex-1 flex-col gap-0 overflow-auto group-data-[collapsible=icon]:overflow-hidden';
</script>

<template>
    <div data-slot="sidebar-content" data-sidebar="content" :class="cn(classes, className)">
        <slot />
    </div>
</template>
