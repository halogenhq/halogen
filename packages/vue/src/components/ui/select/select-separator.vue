<script setup lang="ts">
import { SelectSeparator as SelectSeparatorPrimitive } from '@ui-sdk/vue/select';
import type { HTMLAttributes } from 'vue';
import { cn } from '@/lib/cn';

const { class: className } = defineProps<{
    class?: HTMLAttributes['class'];
}>();

const classes = 'pointer-events-none -mx-1 my-1 h-px bg-border';
</script>

<template>
    <SelectSeparatorPrimitive :class="cn(classes, className)">
        <template v-for="(_, slot) in $slots" #[slot]="scope"><slot :name="slot" v-bind="scope ?? {}" /></template>
    </SelectSeparatorPrimitive>
</template>
