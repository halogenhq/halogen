<script setup lang="ts">
import type { HTMLAttributes } from 'vue';
import { cn } from '@/lib/cn';

const { class: className } = defineProps<{
    class?: HTMLAttributes['class'];
}>();

const classes = "size-4 shrink-0 [&_svg:not([class*='size-'])]:size-4";
</script>

<template>
    <span data-slot="marker-icon" aria-hidden="true" :class="cn(classes, className)"><slot /></span>
</template>
