<script setup lang="ts">
import { Textarea } from '@/components/ui/textarea';
import type { HTMLAttributes } from 'vue';
import { cn } from '@/lib/cn';

const { class: className } = defineProps<{
    class?: HTMLAttributes['class'];
}>();

const classes =
    'flex-1 resize-none rounded-none border-0 bg-transparent py-2 shadow-none ring-0 focus-visible:ring-0 disabled:bg-transparent disabled:opacity-100 aria-invalid:ring-0 dark:bg-transparent dark:disabled:bg-transparent';
</script>

<template>
    <Textarea data-slot="input-group-control" :class="cn(classes, className)"></Textarea>
</template>
