<script setup lang="ts">
import type { HTMLAttributes } from 'vue';
import { cn } from '@/lib/cn';

const { class: className } = defineProps<{ class?: HTMLAttributes['class'] }>();

const classes = 'px-(--card-spacing)';
</script>

<template>
    <div data-slot="card-content" :class="cn(classes, className)">
        <slot />
    </div>
</template>
