<script setup lang="ts">
import type { Align, Side } from '@ui-sdk/core';
import { HoverCardContent as HoverCardContentPrimitive } from '@ui-sdk/vue/hover-card';
import type { HTMLAttributes } from 'vue';
import { cn } from '@/lib/cn';

const {
    align = 'center',
    alignOffset = 4,
    side = 'bottom',
    sideOffset = 4,
    class: className,
} = defineProps<{
    align?: Align;
    alignOffset?: number;
    side?: Side;
    sideOffset?: number;
    class?: HTMLAttributes['class'];
}>();

const classes =
    'w-64 origin-(--transform-origin) rounded-lg bg-popover p-2.5 text-sm text-popover-foreground shadow-md ring-1 ring-foreground/10 outline-hidden duration-100 data-[side=bottom]:slide-in-from-top-2 data-[side=left]:slide-in-from-right-2 data-[side=right]:slide-in-from-left-2 data-[side=top]:slide-in-from-bottom-2 data-open:animate-in data-open:fade-in-0 data-open:zoom-in-95 data-closed:animate-out data-closed:fade-out-0 data-closed:zoom-out-95';
</script>

<template>
    <HoverCardContentPrimitive
        :align="align"
        :align-offset="alignOffset"
        :side="side"
        :side-offset="sideOffset"
        :class="cn(classes, className)"
    >
        <template v-for="(_, slot) in $slots" #[slot]="scope"><slot :name="slot" v-bind="scope ?? {}" /></template>
    </HoverCardContentPrimitive>
</template>
