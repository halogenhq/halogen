<script setup lang="ts">
import { Separator } from '@/components/ui/separator';
import type { HTMLAttributes } from 'vue';
import { cn } from '@/lib/cn';

const { class: className } = defineProps<{
    class?: HTMLAttributes['class'];
}>();

const classes = 'my-2';
</script>

<template>
    <Separator data-slot="item-separator" orientation="horizontal" :class="cn(classes, className)"></Separator>
</template>
