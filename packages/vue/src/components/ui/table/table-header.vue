<script setup lang="ts">
import type { HTMLAttributes } from 'vue';
import { cn } from '@/lib/cn';

const { class: className } = defineProps<{ class?: HTMLAttributes['class'] }>();

const classes = '[&_tr]:border-b';
</script>

<template>
    <thead data-slot="table-header" :class="cn(classes, className)">
        <slot />
    </thead>
</template>
