<script setup lang="ts">
import type { HTMLAttributes } from 'vue';
import { cn } from '@/lib/cn';

const { class: className } = defineProps<{
    class?: HTMLAttributes['class'];
}>();

const classes = 'absolute top-2 end-2';
</script>

<template>
    <div data-slot="alert-action" :class="cn(classes, className)"><slot /></div>
</template>
