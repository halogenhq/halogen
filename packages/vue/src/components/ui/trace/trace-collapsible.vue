<script setup lang="ts">
import { Collapsible } from '@/components/ui/collapsible';
import type { HTMLAttributes } from 'vue';
import { cn } from '@/lib/cn';

const { class: className } = defineProps<{
    class?: HTMLAttributes['class'];
}>();

const classes = 'flex w-full min-w-0 flex-col';
</script>

<template>
    <Collapsible data-slot="trace-collapsible" :class="cn(classes, className)"><slot /></Collapsible>
</template>
