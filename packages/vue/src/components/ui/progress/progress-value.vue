<script setup lang="ts">
import { ProgressValue as ProgressValuePrimitive } from '@ui-sdk/vue/progress';
import type { HTMLAttributes } from 'vue';
import { cn } from '@/lib/cn';

const { class: className } = defineProps<{
    class?: HTMLAttributes['class'];
}>();

const classes = 'ms-auto text-sm text-muted-foreground tabular-nums';
</script>

<template>
    <ProgressValuePrimitive :class="cn(classes, className)">
        <template v-for="(_, slot) in $slots" #[slot]="scope"><slot :name="slot" v-bind="scope ?? {}" /></template>
    </ProgressValuePrimitive>
</template>
