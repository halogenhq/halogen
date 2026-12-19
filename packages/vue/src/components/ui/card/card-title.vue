<script setup lang="ts">
import type { HTMLAttributes } from 'vue';
import { cn } from '@/lib/cn';

const { class: className } = defineProps<{ class?: HTMLAttributes['class'] }>();

const classes = 'text-base leading-snug font-medium group-data-[size=sm]/card:text-sm';
</script>

<template>
    <div data-slot="card-title" :class="cn(classes, className)">
        <slot />
    </div>
</template>
