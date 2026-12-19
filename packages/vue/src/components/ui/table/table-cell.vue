<script setup lang="ts">
import type { HTMLAttributes } from 'vue';
import { cn } from '@/lib/cn';

const { class: className } = defineProps<{ class?: HTMLAttributes['class'] }>();

const classes = 'p-2 align-middle whitespace-nowrap [&:has([role=checkbox])]:pe-0';
</script>

<template>
    <td data-slot="table-cell" :class="cn(classes, className)">
        <slot />
    </td>
</template>
