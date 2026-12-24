<script setup lang="ts">
import { Input } from '@/components/ui/input';
import type { HTMLAttributes } from 'vue';
import { cn } from '@/lib/cn';

const { class: className } = defineProps<{
    class?: HTMLAttributes['class'];
}>();

const classes = 'h-8 w-full bg-background shadow-none';
</script>

<template>
    <Input data-slot="sidebar-input" data-sidebar="input" :class="cn(classes, className)"></Input>
</template>
