<script setup lang="ts">
import type { HTMLAttributes } from 'vue';
import { cn } from '@/lib/cn';

const { class: className } = defineProps<{
    class?: HTMLAttributes['class'];
}>();

const classes = 'mt-4 text-sm text-muted-foreground';
</script>

<template>
    <caption data-slot="table-caption" :class="cn(classes, className)">
        <slot />
    </caption>
</template>
