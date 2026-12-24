<script setup lang="ts">
import type { HTMLAttributes } from 'vue';
import { cn } from '@/lib/cn';

const { class: className } = defineProps<{ class?: HTMLAttributes['class'] }>();

const classes = 'group/menu-item relative';
</script>

<template>
    <li data-slot="sidebar-menu-item" data-sidebar="menu-item" :class="cn(classes, className)">
        <slot />
    </li>
</template>
