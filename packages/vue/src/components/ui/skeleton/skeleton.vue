<script setup lang="ts">
import type { HTMLAttributes } from 'vue';
import { cn } from '@/lib/cn';

const { class: className } = defineProps<{ class?: HTMLAttributes['class'] }>();

const classes = 'animate-pulse rounded-md bg-muted';
</script>

<template>
    <div data-slot="skeleton" :class="cn(classes, className)">
        <slot />
    </div>
</template>
