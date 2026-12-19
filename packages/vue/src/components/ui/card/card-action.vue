<script setup lang="ts">
import type { HTMLAttributes } from 'vue';
import { cn } from '@/lib/cn';

const { class: className } = defineProps<{ class?: HTMLAttributes['class'] }>();

const classes = 'col-start-2 row-span-2 row-start-1 self-start justify-self-end';
</script>

<template>
    <div data-slot="card-action" :class="cn(classes, className)">
        <slot />
    </div>
</template>
