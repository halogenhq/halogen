<script setup lang="ts">
import { CheckIcon } from '@lucide/vue';
import { MenuCheckboxItem as DropdownMenuCheckboxItemPrimitive, MenuItemIndicator } from '@ui-sdk/vue/menu';
import { useId, type HTMLAttributes } from 'vue';
import { cn } from '@/lib/cn';

const { class: className, value } = defineProps<{ class?: HTMLAttributes['class']; value?: string }>();
const id = useId();

const classes =
    "relative flex cursor-default items-center gap-1.5 rounded-md py-1 pe-8 ps-1.5 text-sm outline-hidden select-none focus:bg-accent focus:text-accent-foreground focus:**:text-accent-foreground data-inset:ps-7 data-disabled:pointer-events-none data-disabled:opacity-50 [&_svg]:pointer-events-none [&_svg]:shrink-0 [&_svg:not([class*='size-'])]:size-4";
</script>

<template>
    <DropdownMenuCheckboxItemPrimitive :value="value ?? id" :class="cn(classes, className)">
        <template v-if="$slots.render" #render="scope">
            <slot name="render" v-bind="scope" />
        </template>
        <template #default="scope">
            <span class="pointer-events-none absolute end-2 flex items-center justify-center">
                <MenuItemIndicator>
                    <CheckIcon aria-hidden="true" />
                </MenuItemIndicator>
            </span>
            <slot v-bind="scope" />
        </template>
    </DropdownMenuCheckboxItemPrimitive>
</template>
