<script setup lang="ts">
import type { Align, Side } from '@ui-sdk/core';
import { TooltipArrow, TooltipContent as TooltipContentPrimitive } from '@ui-sdk/vue/tooltip';
import type { HTMLAttributes } from 'vue';
import { cn } from '@/lib/cn';

const {
    side = 'top',
    sideOffset = 4,
    align = 'center',
    alignOffset = 0,
    class: className,
} = defineProps<{
    side?: Side;
    sideOffset?: number;
    align?: Align;
    alignOffset?: number;
    class?: HTMLAttributes['class'];
}>();

const classes =
    'inline-flex w-fit max-w-xs origin-(--transform-origin) items-center gap-1.5 rounded-md bg-foreground px-3 py-1.5 text-xs text-background has-data-[slot=kbd]:pe-1.5 data-starting-style:opacity-0 data-[side=bottom]:slide-in-from-top-2 data-[side=left]:slide-in-from-right-2 data-[side=right]:slide-in-from-left-2 data-[side=top]:slide-in-from-bottom-2 **:data-[slot=kbd]:relative **:data-[slot=kbd]:isolate **:data-[slot=kbd]:z-50 **:data-[slot=kbd]:rounded-sm data-[state=delayed-open]:animate-in data-[state=delayed-open]:fade-in-0 data-[state=delayed-open]:zoom-in-95 data-open:animate-in data-open:fade-in-0 data-open:zoom-in-95 data-closed:animate-out data-closed:fade-out-0 data-closed:fill-mode-forwards data-closed:zoom-out-95';
const arrow =
    'size-2.5 translate-y-[calc(-50%-2px)] rotate-45 rounded-[2px] bg-foreground fill-foreground data-[side=bottom]:top-1 data-[side=left]:top-1/2! data-[side=left]:-right-1 data-[side=left]:-translate-y-1/2 data-[side=right]:top-1/2! data-[side=right]:-left-1 data-[side=right]:-translate-y-1/2 data-[side=top]:-bottom-2.5';
</script>

<template>
    <TooltipContentPrimitive
        :side="side"
        :side-offset="sideOffset"
        :align="align"
        :align-offset="alignOffset"
        :class="cn(classes, className)"
    >
        <template v-if="$slots.render" #render="scope">
            <slot name="render" v-bind="scope" />
        </template>
        <template #default="scope">
            <slot v-bind="scope" />
            <TooltipArrow :class="arrow" />
        </template>
    </TooltipContentPrimitive>
</template>
