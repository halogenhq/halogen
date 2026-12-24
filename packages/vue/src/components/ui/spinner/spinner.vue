<script setup lang="ts">
import { Loader2Icon } from '@lucide/vue';
import type { HTMLAttributes } from 'vue';
import { cn } from '@/lib/cn';

const { class: className } = defineProps<{
    class?: HTMLAttributes['class'];
}>();

const classes = 'size-4 animate-spin';
</script>

<template>
    <Loader2Icon data-slot="spinner" role="status" aria-label="Loading" :class="cn(classes, className)"></Loader2Icon>
</template>
