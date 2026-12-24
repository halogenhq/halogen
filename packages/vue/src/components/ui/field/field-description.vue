<script setup lang="ts">
import type { HTMLAttributes } from 'vue';
import { cn } from '@/lib/cn';

const { class: className } = defineProps<{ class?: HTMLAttributes['class'] }>();

const classes = [
    'text-start text-sm leading-normal font-normal text-muted-foreground group-has-data-horizontal/field:text-balance [[data-variant=legend]+&]:-mt-1.5',
    'last:mt-0 nth-last-2:-mt-1',
    '[&>a]:underline [&>a]:underline-offset-4 [&>a:hover]:text-primary',
];
</script>

<template>
    <p data-slot="field-description" :class="cn(classes, className)">
        <slot />
    </p>
</template>
