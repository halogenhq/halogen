<script setup lang="ts">
import type { HTMLAttributes } from 'vue';
import { cn } from '@/lib/cn';

const { class: className } = defineProps<{
    class?: HTMLAttributes['class'];
}>();

const classes = 'flex items-center rounded-b-xl border-t bg-muted/50 p-(--card-spacing)';
</script>

<template>
    <div data-slot="card-footer" :class="cn(classes, className)"><slot /></div>
</template>
