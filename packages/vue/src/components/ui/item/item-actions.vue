<script setup lang="ts">
import type { HTMLAttributes } from 'vue';
import { cn } from '@/lib/cn';

const { class: className } = defineProps<{
    class?: HTMLAttributes['class'];
}>();

const classes = 'flex items-center gap-2';
</script>

<template>
    <div data-slot="item-actions" :class="cn(classes, className)"><slot /></div>
</template>
