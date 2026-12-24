<script setup lang="ts">
import type { Align, Side } from '@ui-sdk/core';
import { MenuSubContent as MenuSubContentPrimitive } from '@ui-sdk/vue/menu';
import type { HTMLAttributes } from 'vue';
import { cn } from '@/lib/cn';

const {
    align = 'start',
    alignOffset = -3,
    side = 'end',
    sideOffset = 0,
    class: className,
} = defineProps<{
    align?: Align;
    alignOffset?: number;
    side?: Side;
    sideOffset?: number;
    class?: HTMLAttributes['class'];
}>();

const classes =
    'max-h-(--available-height) w-auto min-w-[96px] origin-(--transform-origin) overflow-x-hidden overflow-y-auto rounded-lg bg-popover p-1 text-popover-foreground shadow-lg ring-1 ring-foreground/10 duration-100 outline-none data-[side=bottom]:slide-in-from-top-2 data-[side=left]:slide-in-from-right-2 data-[side=right]:slide-in-from-left-2 data-[side=top]:slide-in-from-bottom-2 data-open:animate-in data-open:fade-in-0 data-open:zoom-in-95 data-closed:animate-out data-closed:overflow-hidden data-closed:fade-out-0 data-closed:zoom-out-95';
</script>

<template>
    <MenuSubContentPrimitive
        :align="align"
        :align-offset="alignOffset"
        :side="side"
        :side-offset="sideOffset"
        :class="cn(classes, className)"
    >
        <template v-for="(_, slot) in $slots" #[slot]="scope"><slot :name="slot" v-bind="scope ?? {}" /></template>
    </MenuSubContentPrimitive>
</template>
