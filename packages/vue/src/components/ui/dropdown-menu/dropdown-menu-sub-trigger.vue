<script setup lang="ts">
import { ChevronRightIcon } from '@lucide/vue';
import { MenuSubTrigger as MenuSubTriggerPrimitive } from '@ui-sdk/vue/menu';
import type { HTMLAttributes } from 'vue';
import { cn } from '@/lib/cn';

const { inset = undefined, class: className } = defineProps<{ inset?: boolean; class?: HTMLAttributes['class'] }>();

const classes =
    "flex cursor-default items-center gap-1.5 rounded-md px-1.5 py-1 text-sm outline-hidden select-none focus:bg-accent focus:text-accent-foreground not-data-[variant=destructive]:focus:**:text-accent-foreground data-inset:ps-7 data-open:bg-accent data-open:text-accent-foreground [&_svg]:pointer-events-none [&_svg]:shrink-0 [&_svg:not([class*='size-'])]:size-4";
</script>

<template>
    <MenuSubTriggerPrimitive :data-inset="inset" :class="cn(classes, className)">
        <template v-if="$slots.render" #render="scope"><slot name="render" v-bind="scope" /></template>
        <template #default="scope">
            <slot v-bind="scope" />
            <ChevronRightIcon class="rtl:rotate-180 ms-auto" />
        </template>
    </MenuSubTriggerPrimitive>
</template>
