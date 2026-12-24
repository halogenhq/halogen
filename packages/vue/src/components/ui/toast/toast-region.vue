<script setup lang="ts">
import { ToastRegion as ToastRegionPrimitive } from '@ui-sdk/vue/toast';
import type { HTMLAttributes } from 'vue';
import { cn } from '@/lib/cn';

const { class: className } = defineProps<{ class?: HTMLAttributes['class'] }>();

const classes = [
    'pointer-events-none fixed inset-x-4 top-auto bottom-4 z-50 m-0 mx-auto w-auto max-w-sm overflow-visible border-0 bg-transparent p-0 outline-none sm:end-4 sm:start-auto sm:mx-0 sm:w-full',
];
</script>

<template>
    <ToastRegionPrimitive :class="cn(classes, className)">
        <template v-for="(_, slot) in $slots" #[slot]="scope">
            <slot :name="slot" v-bind="scope ?? {}" />
        </template>
    </ToastRegionPrimitive>
</template>
