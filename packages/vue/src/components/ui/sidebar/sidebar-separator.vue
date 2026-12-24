<script setup lang="ts">
import { Separator } from '@/components/ui/separator';
import type { HTMLAttributes } from 'vue';
import { cn } from '@/lib/cn';

const { class: className } = defineProps<{
    class?: HTMLAttributes['class'];
}>();

const classes = 'mx-2 w-auto bg-sidebar-border';
</script>

<template>
    <Separator data-slot="sidebar-separator" data-sidebar="separator" :class="cn(classes, className)"></Separator>
</template>
