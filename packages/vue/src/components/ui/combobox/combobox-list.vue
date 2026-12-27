<script setup lang="ts">
import { ComboboxList as ComboboxListPrimitive } from '@ui-sdk/vue/combobox';
import type { HTMLAttributes } from 'vue';
import { cn } from '@/lib/cn';

const { class: className } = defineProps<{ class?: HTMLAttributes['class'] }>();

const classes =
    'no-scrollbar max-h-[min(15.75rem,max(var(--available-height),12rem)-2.25rem)] scroll-py-1 overflow-y-auto overscroll-contain p-1 [--available-height:inherit] data-empty:p-0';
</script>

<template>
    <ComboboxListPrimitive :class="cn(classes, className)">
        <template v-for="(_, slot) in $slots" #[slot]="scope">
            <slot :name="slot" v-bind="scope ?? {}" />
        </template>
    </ComboboxListPrimitive>
</template>
