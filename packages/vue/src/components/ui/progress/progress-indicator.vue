<script setup lang="ts">
import { ProgressIndicator as ProgressIndicatorPrimitive } from '@ui-sdk/vue/progress';
import type { HTMLAttributes } from 'vue';
import { cn } from '@/lib/cn';

const { class: className } = defineProps<{
    class?: HTMLAttributes['class'];
}>();

const classes = 'h-full bg-primary transition-all';
</script>

<template>
    <ProgressIndicatorPrimitive :class="cn(classes, className)">
        <template v-for="(_, slot) in $slots" #[slot]="scope"><slot :name="slot" v-bind="scope ?? {}" /></template>
    </ProgressIndicatorPrimitive>
</template>
