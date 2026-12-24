<script setup lang="ts" generic="T">
import { CheckIcon } from '@lucide/vue';
import {
    SelectItem as SelectItemPrimitive,
    SelectItemIndicator as SelectItemIndicatorPrimitive,
    SelectItemText as SelectItemTextPrimitive,
} from '@ui-sdk/vue/select';
import type { HTMLAttributes } from 'vue';
import { cn } from '@/lib/cn';

const { value, class: className } = defineProps<{ value: T; class?: HTMLAttributes['class'] }>();

const classes =
    "relative flex w-full cursor-default items-center gap-1.5 rounded-md py-1 pe-8 ps-1.5 text-sm outline-hidden select-none focus:bg-accent focus:text-accent-foreground not-data-[variant=destructive]:focus:**:text-accent-foreground data-disabled:pointer-events-none data-disabled:opacity-50 [&_svg]:pointer-events-none [&_svg]:shrink-0 [&_svg:not([class*='size-'])]:size-4 *:[span]:last:flex *:[span]:last:items-center *:[span]:last:gap-2";
const textClasses = 'flex flex-1 shrink-0 gap-2 whitespace-nowrap';
const indicatorClasses = 'pointer-events-none absolute end-2 flex size-4 items-center justify-center';
const iconClasses = 'pointer-events-none';
</script>

<template>
    <SelectItemPrimitive :value="value" :class="cn(classes, className)">
        <template v-if="$slots.render" #render="scope">
            <slot name="render" v-bind="scope" />
        </template>
        <SelectItemTextPrimitive :class="textClasses">
            <slot />
        </SelectItemTextPrimitive>
        <SelectItemIndicatorPrimitive :class="indicatorClasses">
            <CheckIcon :class="iconClasses" aria-hidden="true" />
        </SelectItemIndicatorPrimitive>
    </SelectItemPrimitive>
</template>
