<script setup lang="ts">
import type { HTMLAttributes } from 'vue';
import { cn } from '@/lib/cn';

const { class: className } = defineProps<{ class?: HTMLAttributes['class'] }>();

const classes = 'flex w-fit items-center gap-2 text-sm font-medium group-data-[disabled=true]/field:opacity-50';
</script>

<template>
    <div data-slot="field-label" :class="cn(classes, className)">
        <slot />
    </div>
</template>
