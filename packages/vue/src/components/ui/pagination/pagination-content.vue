<script setup lang="ts">
import type { HTMLAttributes } from 'vue';
import { cn } from '@/lib/cn';

const { class: className } = defineProps<{
    class?: HTMLAttributes['class'];
}>();

const classes = 'flex items-center gap-0.5';
</script>

<template>
    <ul data-slot="pagination-content" :class="cn(classes, className)">
        <slot />
    </ul>
</template>
