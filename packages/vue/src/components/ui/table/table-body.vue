<script setup lang="ts">
import type { HTMLAttributes } from 'vue';
import { cn } from '@/lib/cn';

const { class: className } = defineProps<{ class?: HTMLAttributes['class'] }>();

const classes = '[&_tr:last-child]:border-0';
</script>

<template>
    <tbody data-slot="table-body" :class="cn(classes, className)">
        <slot />
    </tbody>
</template>
