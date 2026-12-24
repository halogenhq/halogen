<script lang="ts">
import { cva, type VariantProps } from 'class-variance-authority';

const sidebarMenuButtonVariants = cva(
    'peer/menu-button group/menu-button flex w-full items-center gap-2 overflow-hidden rounded-md p-2 text-start text-sm ring-sidebar-ring outline-hidden transition-[width,height,padding] group-has-data-[sidebar=menu-action]/menu-item:pe-8 group-data-[collapsible=icon]:size-8! group-data-[collapsible=icon]:p-2! hover:bg-sidebar-accent hover:text-sidebar-accent-foreground focus-visible:ring-2 active:bg-sidebar-accent active:text-sidebar-accent-foreground disabled:pointer-events-none disabled:opacity-50 aria-disabled:pointer-events-none aria-disabled:opacity-50 data-open:hover:bg-sidebar-accent data-open:hover:text-sidebar-accent-foreground data-active:bg-sidebar-accent data-active:font-medium data-active:text-sidebar-accent-foreground [&_svg]:size-4 [&_svg]:shrink-0 [&>span:last-child]:truncate',
    {
        variants: {
            variant: {
                default: 'hover:bg-sidebar-accent hover:text-sidebar-accent-foreground',
                outline:
                    'bg-background shadow-[0_0_0_1px_var(--sidebar-border)] hover:bg-sidebar-accent hover:text-sidebar-accent-foreground hover:shadow-[0_0_0_1px_var(--sidebar-accent)]',
            },
            size: {
                default: 'h-8 text-sm',
                sm: 'h-7 text-xs',
                lg: 'h-12 text-sm group-data-[collapsible=icon]:p-0!',
            },
        },
        defaultVariants: {
            variant: 'default',
            size: 'default',
        },
    },
);

type SidebarMenuButtonVariants = VariantProps<typeof sidebarMenuButtonVariants>;
</script>

<script setup lang="ts">
import type { Side } from '@ui-sdk/core';
import { computed, ref, useAttrs, watchEffect, type FunctionalComponent, type HTMLAttributes } from 'vue';
import { Tooltip, TooltipContent, TooltipTrigger } from '@/components/ui/tooltip';
import { cn } from '@/lib/cn';
import { useChildren } from '@/lib/use-children';
import { useSidebar } from './context';

defineOptions({ inheritAttrs: false });

const {
    isActive = false,
    variant = 'default',
    size = 'default',
    tooltip,
    class: className,
} = defineProps<{
    isActive?: boolean;
    variant?: SidebarMenuButtonVariants['variant'];
    size?: SidebarMenuButtonVariants['size'];
    tooltip?: string | { text: string; side?: Side; align?: 'start' | 'center' | 'end' };
    class?: HTMLAttributes['class'];
}>();
const slots = defineSlots<{
    default?: () => unknown;
    render?: (scope: { props: Record<string, unknown>; children: FunctionalComponent }) => unknown;
}>();
const attrs = useAttrs();
const { isMobile, state } = useSidebar();

const tooltipOpen = ref(false);
const tooltipDisabled = computed(() => state.value !== 'collapsed' || isMobile.value);

// A disabled tooltip stays open, so close it when the sidebar expands.
watchEffect(() => {
    if (tooltipDisabled.value && tooltipOpen.value) {
        tooltipOpen.value = false;
    }
});

const hint = computed(() => {
    if (!tooltip) {
        return undefined;
    }
    const { text, ...placement } = typeof tooltip === 'string' ? { text: tooltip } : tooltip;
    return { text, placement };
});

const bound = () => ({
    'data-slot': 'sidebar-menu-button',
    'data-sidebar': 'menu-button',
    'data-size': size,
    'data-active': isActive ? '' : undefined,
    ...attrs,
    class: cn(sidebarMenuButtonVariants({ variant, size }), className),
});
const children = useChildren();
</script>

<template>
    <Tooltip v-if="hint" v-model:open="tooltipOpen" :disabled="tooltipDisabled">
        <TooltipTrigger v-bind="bound()">
            <template v-if="$slots.render" #render="scope">
                <slot name="render" v-bind="scope" />
            </template>
            <template #default>
                <slot />
            </template>
        </TooltipTrigger>
        <TooltipContent side="right" align="center" v-bind="hint.placement">{{ hint.text }}</TooltipContent>
    </Tooltip>
    <slot v-else-if="$slots.render" name="render" :props="bound()" :children="children" />
    <button
        v-else
        data-slot="sidebar-menu-button"
        data-sidebar="menu-button"
        :data-size="size"
        :data-active="isActive ? '' : undefined"
        :class="cn(sidebarMenuButtonVariants({ variant, size }), className)"
        v-bind="$attrs"
    >
        <slot />
    </button>
</template>
