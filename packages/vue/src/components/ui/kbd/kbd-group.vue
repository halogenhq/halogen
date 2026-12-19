<script setup lang="ts">
import type { HTMLAttributes } from 'vue';
import { cn } from '@/lib/cn';

const { class: className } = defineProps<{ class?: HTMLAttributes['class'] }>();

const classes = 'inline-flex items-center gap-1';
</script>

<template>
    <kbd data-slot="kbd-group" :class="cn(classes, className)">
        <slot />
    </kbd>
</template>
