<script setup lang="ts">
import type { Align, Side } from '@ui-sdk/core';
import { PopoverContent as PopoverContentPrimitive } from '@ui-sdk/vue/popover';
import type { HTMLAttributes } from 'vue';
import { cn } from '@/lib/cn';

const {
    class: className,
    align = 'center',
    alignOffset = 0,
    side = 'bottom',
    sideOffset = 4,
} = defineProps<{
    class?: HTMLAttributes['class'];
    align?: Align;
    alignOffset?: number;
    side?: Side;
    sideOffset?: number;
}>();

const classes =
    'flex w-72 origin-(--transform-origin) flex-col gap-2.5 rounded-lg bg-popover p-2.5 text-sm text-popover-foreground shadow-md ring-1 ring-foreground/10 outline-hidden duration-100 data-starting-style:opacity-0 data-[side=bottom]:slide-in-from-top-2 data-[side=left]:slide-in-from-right-2 data-[side=right]:slide-in-from-left-2 data-[side=top]:slide-in-from-bottom-2 data-open:animate-in data-open:fade-in-0 data-open:zoom-in-95 data-closed:animate-out data-closed:fade-out-0 data-closed:fill-mode-forwards data-closed:zoom-out-95';
</script>

<template>
    <PopoverContentPrimitive
        :align="align"
        :align-offset="alignOffset"
        :side="side"
        :side-offset="sideOffset"
        :class="cn(classes, className)"
    >
        <template v-for="(_, slot) in $slots" #[slot]="scope">
            <slot :name="slot" v-bind="scope ?? {}" />
        </template>
    </PopoverContentPrimitive>
</template>
