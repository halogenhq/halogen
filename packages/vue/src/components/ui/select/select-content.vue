<script setup lang="ts">
import type { Side } from '@ui-sdk/core';
import { SelectContent as SelectContentPrimitive } from '@ui-sdk/vue/select';
import type { HTMLAttributes } from 'vue';
import { cn } from '@/lib/cn';

const {
    side = 'bottom',
    sideOffset = 4,
    align = 'center',
    alignOffset = 0,
    alignItemWithTrigger = true,
    class: className,
} = defineProps<{
    side?: Side;
    sideOffset?: number;
    align?: 'start' | 'center' | 'end';
    alignOffset?: number;
    alignItemWithTrigger?: boolean;
    class?: HTMLAttributes['class'];
}>();

const classes =
    'relative max-h-[max(var(--available-height),12rem)] w-(--anchor-width) min-w-36 origin-(--transform-origin) overflow-x-hidden overflow-y-auto rounded-lg bg-popover text-popover-foreground shadow-md ring-1 ring-foreground/10 transition-none duration-100 data-[align-trigger=true]:animate-none data-[side=bottom]:slide-in-from-top-2 data-[side=left]:slide-in-from-right-2 data-[side=right]:slide-in-from-left-2 data-[side=top]:slide-in-from-bottom-2 data-open:animate-in data-open:fade-in-0 data-open:zoom-in-95 data-closed:animate-out data-closed:fade-out-0 data-closed:zoom-out-95';
</script>

<template>
    <SelectContentPrimitive
        :side="side"
        :side-offset="sideOffset"
        :align="align"
        :align-offset="alignOffset"
        :align-item-with-trigger="alignItemWithTrigger"
        :data-align-trigger="alignItemWithTrigger"
        :class="cn(classes, className)"
    >
        <template v-for="(_, slot) in $slots" #[slot]="scope">
            <slot :name="slot" v-bind="scope ?? {}" />
        </template>
    </SelectContentPrimitive>
</template>
