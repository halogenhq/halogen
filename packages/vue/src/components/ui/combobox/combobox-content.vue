<script setup lang="ts">
import type { Anchor, Side } from '@ui-sdk/core';
import { ComboboxContent as ComboboxContentPrimitive } from '@ui-sdk/vue/combobox';
import { computed, type ComponentPublicInstance, type HTMLAttributes } from 'vue';
import { cn } from '@/lib/cn';

const {
    side = 'bottom',
    sideOffset = 6,
    align = 'start',
    alignOffset = 0,
    anchor,
    class: className,
} = defineProps<{
    side?: Side;
    sideOffset?: number;
    align?: 'start' | 'center' | 'end';
    alignOffset?: number;
    anchor?: Anchor | ComponentPublicInstance | string | null;
    class?: HTMLAttributes['class'];
}>();

// A template ref on a component, such as the chips, holds the component instead of its element.
const anchorElement = computed(() =>
    anchor && typeof anchor === 'object' && '$el' in anchor ? (anchor.$el as HTMLElement) : anchor,
);

const classes =
    'group/combobox-content relative max-h-[max(var(--available-height),12rem)] w-(--anchor-width) max-w-(--available-width) min-w-[calc(var(--anchor-width)+--spacing(7))] origin-(--transform-origin) overflow-hidden rounded-lg bg-popover text-popover-foreground shadow-md ring-1 ring-foreground/10 duration-100 data-[chips=true]:min-w-(--anchor-width) data-[side=bottom]:slide-in-from-top-2 data-[side=left]:slide-in-from-right-2 data-[side=right]:slide-in-from-left-2 data-[side=top]:slide-in-from-bottom-2 *:data-[slot=input-group]:m-1 *:data-[slot=input-group]:mb-0 *:data-[slot=input-group]:h-8 *:data-[slot=input-group]:border-input/30 *:data-[slot=input-group]:bg-input/30 *:data-[slot=input-group]:shadow-none data-open:animate-in data-open:fade-in-0 data-open:zoom-in-95 data-closed:animate-out data-closed:fade-out-0 data-closed:zoom-out-95';
</script>

<template>
    <ComboboxContentPrimitive
        :side="side"
        :side-offset="sideOffset"
        :align="align"
        :align-offset="alignOffset"
        :anchor="anchorElement"
        :data-chips="!!anchor"
        :class="cn(classes, className)"
    >
        <template v-for="(_, slot) in $slots" #[slot]="scope">
            <slot :name="slot" v-bind="scope ?? {}" />
        </template>
    </ComboboxContentPrimitive>
</template>
