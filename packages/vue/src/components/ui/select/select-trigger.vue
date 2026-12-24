<script setup lang="ts">
import { ChevronDownIcon } from '@lucide/vue';
import { SelectTrigger as SelectTriggerPrimitive } from '@ui-sdk/vue/select';
import type { HTMLAttributes } from 'vue';
import { cn } from '@/lib/cn';

const { size = 'default', class: className } = defineProps<{
    size?: 'sm' | 'default';
    class?: HTMLAttributes['class'];
}>();

const classes =
    "flex w-fit items-center justify-between gap-1.5 rounded-lg border border-input bg-transparent py-2 pe-2 ps-2.5 text-sm whitespace-nowrap transition-colors outline-none select-none focus-visible:border-ring focus-visible:ring-3 focus-visible:ring-ring/50 disabled:cursor-not-allowed disabled:opacity-50 aria-invalid:border-destructive aria-invalid:ring-3 aria-invalid:ring-destructive/20 data-placeholder:text-muted-foreground data-[size=default]:h-8 data-[size=sm]:h-7 data-[size=sm]:rounded-[min(var(--radius-md),10px)] *:data-[slot=select-value]:line-clamp-1 *:data-[slot=select-value]:flex *:data-[slot=select-value]:items-center *:data-[slot=select-value]:gap-1.5 dark:bg-input/30 dark:hover:bg-input/50 dark:aria-invalid:border-destructive/50 dark:aria-invalid:ring-destructive/40 [&_svg]:pointer-events-none [&_svg]:shrink-0 [&_svg:not([class*='size-'])]:size-4";
const iconClasses = 'pointer-events-none size-4 text-muted-foreground';
</script>

<template>
    <SelectTriggerPrimitive :data-size="size" :class="cn(classes, className)">
        <template v-if="$slots.render" #render="scope">
            <slot name="render" v-bind="scope" />
        </template>
        <slot />
        <ChevronDownIcon :class="iconClasses" aria-hidden="true" />
    </SelectTriggerPrimitive>
</template>
