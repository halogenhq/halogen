<script setup lang="ts">
import type { HTMLAttributes } from 'vue';
import { cn } from '@/lib/cn';

const { class: className } = defineProps<{ class?: HTMLAttributes['class'] }>();

const classes = 'mt-auto flex flex-col gap-2 p-4';
</script>

<template>
    <div data-slot="sheet-footer" :class="cn(classes, className)">
        <slot />
    </div>
</template>
