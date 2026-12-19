<script setup lang="ts">
import { MenuItem as DropdownMenuItemPrimitive } from '@ui-sdk/vue/menu';
import type { HTMLAttributes } from 'vue';
import { cn } from '@/lib/cn';

const { class: className, variant = 'default' } = defineProps<{
    class?: HTMLAttributes['class'];
    variant?: 'default' | 'destructive';
}>();

const classes =
    "group/dropdown-menu-item relative flex cursor-default items-center gap-1.5 rounded-md px-1.5 py-1 text-sm outline-hidden select-none focus:bg-accent focus:text-accent-foreground not-data-[variant=destructive]:focus:**:text-accent-foreground data-inset:ps-7 data-[variant=destructive]:text-destructive data-[variant=destructive]:focus:bg-destructive/10 data-[variant=destructive]:focus:text-destructive dark:data-[variant=destructive]:focus:bg-destructive/20 data-disabled:pointer-events-none data-disabled:opacity-50 [&_svg]:pointer-events-none [&_svg]:shrink-0 [&_svg:not([class*='size-'])]:size-4 data-[variant=destructive]:*:[svg]:text-destructive";
</script>

<template>
    <DropdownMenuItemPrimitive :data-variant="variant" :class="cn(classes, className)">
        <template v-for="(_, slot) in $slots" #[slot]="scope">
            <slot :name="slot" v-bind="scope ?? {}" />
        </template>
    </DropdownMenuItemPrimitive>
</template>
