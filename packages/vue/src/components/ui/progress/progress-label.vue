<script setup lang="ts">
import { ProgressLabel as ProgressLabelPrimitive } from '@ui-sdk/vue/progress';
import type { HTMLAttributes } from 'vue';
import { cn } from '@/lib/cn';

const { class: className } = defineProps<{
    class?: HTMLAttributes['class'];
}>();

const classes = 'text-sm font-medium';
</script>

<template>
    <ProgressLabelPrimitive :class="cn(classes, className)">
        <template v-for="(_, slot) in $slots" #[slot]="scope"><slot :name="slot" v-bind="scope ?? {}" /></template>
    </ProgressLabelPrimitive>
</template>
