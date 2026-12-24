<script setup lang="ts">
import type { HTMLAttributes } from 'vue';
import { cn } from '@/lib/cn';

const { class: className } = defineProps<{ class?: HTMLAttributes['class'] }>();

const classes =
    'mx-3.5 flex min-w-0 translate-x-px rtl:-translate-x-px flex-col gap-1 border-s border-sidebar-border px-2.5 py-0.5 group-data-[collapsible=icon]:hidden';
</script>

<template>
    <ul data-slot="sidebar-menu-sub" data-sidebar="menu-sub" :class="cn(classes, className)">
        <slot />
    </ul>
</template>
