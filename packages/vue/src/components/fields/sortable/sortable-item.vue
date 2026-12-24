<script setup lang="ts">
import type { HTMLAttributes } from 'vue';
import { cn } from '@/lib/cn';
import { parts } from './parts';

// The `render` slot draws the item as another element, such as a table's row.
const { value, class: className } = defineProps<{ value: string; class?: HTMLAttributes['class'] }>();

const classes =
    'data-dragging:relative data-dragging:z-10 data-dragging:translate-x-(--drag-x) data-dragging:translate-y-(--drag-y) data-dragging:shadow-lg data-moving:outline-2 data-moving:outline-offset-2 data-moving:outline-ring';
</script>

<template>
    <parts.Item :value="value" :class="cn(classes, className)">
        <template v-if="$slots.render" #render="scope">
            <slot name="render" v-bind="scope" />
        </template>
        <slot />
    </parts.Item>
</template>
