<script setup lang="ts">
import type { HTMLAttributes } from 'vue';
import { cn } from '@/lib/cn';

const { class: className } = defineProps<{ class?: HTMLAttributes['class'] }>();

const classes = 'text-sm text-muted-foreground';
</script>

<template>
    <div data-slot="card-description" :class="cn(classes, className)">
        <slot />
    </div>
</template>
