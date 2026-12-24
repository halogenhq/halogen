<script setup lang="ts">
import { ComboboxSeparator as ComboboxSeparatorPrimitive } from '@ui-sdk/vue/combobox';
import type { HTMLAttributes } from 'vue';
import { cn } from '@/lib/cn';

const { class: className } = defineProps<{
    class?: HTMLAttributes['class'];
}>();

const classes = '-mx-1 my-1 h-px bg-border';
</script>

<template>
    <ComboboxSeparatorPrimitive :class="cn(classes, className)">
        <template v-for="(_, slot) in $slots" #[slot]="scope"><slot :name="slot" v-bind="scope ?? {}" /></template>
    </ComboboxSeparatorPrimitive>
</template>
