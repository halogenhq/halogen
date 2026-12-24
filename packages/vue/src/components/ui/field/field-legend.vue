<script setup lang="ts">
import type { HTMLAttributes } from 'vue';
import { cn } from '@/lib/cn';

const { variant = 'legend', class: className } = defineProps<{
    variant?: 'legend' | 'label';
    class?: HTMLAttributes['class'];
}>();

const classes = 'mb-1.5 font-medium data-[variant=label]:text-sm data-[variant=legend]:text-base';
</script>

<template>
    <legend data-slot="field-legend" :data-variant="variant" :class="cn(classes, className)">
        <slot />
    </legend>
</template>
