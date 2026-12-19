<script setup lang="ts" generic="T">
import { CheckIcon } from '@lucide/vue';
import {
    ComboboxItem as ComboboxItemPrimitive,
    ComboboxItemIndicator as ComboboxItemIndicatorPrimitive,
} from '@ui-sdk/vue/combobox';
import type { HTMLAttributes } from 'vue';
import { cn } from '@/lib/cn';

const { value, class: className } = defineProps<{ value: T; class?: HTMLAttributes['class'] }>();

const classes =
    "relative flex w-full cursor-default items-center gap-2 rounded-md py-1 pe-8 ps-1.5 text-sm outline-hidden select-none data-highlighted:bg-accent data-highlighted:text-accent-foreground not-data-[variant=destructive]:data-highlighted:**:text-accent-foreground data-disabled:pointer-events-none data-disabled:opacity-50 [&_svg]:pointer-events-none [&_svg]:shrink-0 [&_svg:not([class*='size-'])]:size-4";
const indicatorClasses = 'pointer-events-none absolute end-2 flex size-4 items-center justify-center';
const iconClasses = 'pointer-events-none';
</script>

<template>
    <ComboboxItemPrimitive :value="value" :class="cn(classes, className)">
        <template v-if="$slots.render" #render="scope">
            <slot name="render" v-bind="scope" />
        </template>
        <slot />
        <ComboboxItemIndicatorPrimitive :class="indicatorClasses">
            <CheckIcon :class="iconClasses" aria-hidden="true" />
        </ComboboxItemIndicatorPrimitive>
    </ComboboxItemPrimitive>
</template>
