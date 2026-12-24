<script setup lang="ts">
import { ProgressTrack as ProgressTrackPrimitive } from '@ui-sdk/vue/progress';
import type { HTMLAttributes } from 'vue';
import { cn } from '@/lib/cn';

const { class: className } = defineProps<{
    class?: HTMLAttributes['class'];
}>();

const classes = 'relative flex h-1 w-full items-center overflow-x-hidden rounded-full bg-muted';
</script>

<template>
    <ProgressTrackPrimitive :class="cn(classes, className)">
        <template v-for="(_, slot) in $slots" #[slot]="scope"><slot :name="slot" v-bind="scope ?? {}" /></template>
    </ProgressTrackPrimitive>
</template>
