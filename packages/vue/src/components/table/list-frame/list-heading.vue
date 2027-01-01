<script setup lang="ts">
import type { HeadingLevel } from '@halogenhq/core/table';
import { cn } from '@/lib/cn';

const { level = 'h2' } = defineProps<{
    heading?: string | null;
    description?: string | null;
    level?: HeadingLevel;
    // In its card, of a widget's size.
    inCard?: boolean;
}>();
</script>

<template>
    <component :is="level" v-if="heading" :class="cn('font-medium', inCard ? 'text-sm' : 'text-base')">{{
        heading
    }}</component>
    <p v-if="description" class="text-sm text-muted-foreground">{{ description }}</p>
</template>
