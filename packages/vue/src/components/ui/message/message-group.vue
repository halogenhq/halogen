<script setup lang="ts">
import type { HTMLAttributes } from 'vue';
import { cn } from '@/lib/cn';

const { class: className } = defineProps<{
    class?: HTMLAttributes['class'];
}>();

const classes = 'flex min-w-0 flex-col gap-2';
</script>

<template>
    <div data-slot="message-group" :class="cn(classes, className)"><slot /></div>
</template>
