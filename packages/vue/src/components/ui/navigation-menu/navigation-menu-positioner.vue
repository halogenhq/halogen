<script setup lang="ts">
import type { Align, Side } from '@ui-sdk/core';
import { NavigationMenuViewport as NavigationMenuViewportPrimitive } from '@ui-sdk/vue/navigation-menu';
import type { HTMLAttributes } from 'vue';
import { cn } from '@/lib/cn';

// UI SDK renders every content into one viewport, which moves to the open trigger and takes the content's size.
const {
    class: className,
    side = 'bottom',
    sideOffset = 8,
    align = 'start',
    alignOffset = 0,
} = defineProps<{
    class?: HTMLAttributes['class'];
    side?: Side;
    sideOffset?: number;
    align?: Align;
    alignOffset?: number;
}>();

const classes =
    'relative h-(--viewport-height) w-(--viewport-width) max-w-(--available-width) origin-(--transform-origin) overflow-hidden rounded-lg bg-popover text-popover-foreground shadow ring-1 ring-foreground/10 transition-[opacity,transform,width,height,scale,translate] duration-[0.35s] ease-[cubic-bezier(0.22,1,0.36,1)] outline-none data-ending-style:scale-90 data-ending-style:opacity-0 data-ending-style:duration-150 data-starting-style:scale-90 data-starting-style:opacity-0';
</script>

<template>
    <NavigationMenuViewportPrimitive
        :side="side"
        :side-offset="sideOffset"
        :align="align"
        :align-offset="alignOffset"
        :class="cn(classes, className)"
    >
        <template v-for="(_, slot) in $slots" #[slot]="scope">
            <slot :name="slot" v-bind="scope ?? {}" />
        </template>
    </NavigationMenuViewportPrimitive>
</template>
