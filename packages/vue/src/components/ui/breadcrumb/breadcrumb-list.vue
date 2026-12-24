<script setup lang="ts">
import type { HTMLAttributes } from 'vue';
import { cn } from '@/lib/cn';

const { class: className } = defineProps<{ class?: HTMLAttributes['class'] }>();

const classes = 'flex flex-wrap items-center gap-1.5 text-sm wrap-break-word text-muted-foreground';
</script>

<template>
    <ol data-slot="breadcrumb-list" :class="cn(classes, className)">
        <slot />
    </ol>
</template>
