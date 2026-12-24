<script setup lang="ts">
import type { HTMLAttributes } from 'vue';
import { cn } from '@/lib/cn';

const { class: className } = defineProps<{ class?: HTMLAttributes['class'] }>();

const classes = 'group/field-content flex flex-1 flex-col gap-0.5 leading-snug';
</script>

<template>
    <div data-slot="field-content" :class="cn(classes, className)">
        <slot />
    </div>
</template>
