<script setup lang="ts">
import { useAttrs, type FunctionalComponent, type HTMLAttributes } from 'vue';
import { cn } from '@/lib/cn';
import { useChildren } from '@/lib/use-children';

defineOptions({ inheritAttrs: false });

const { class: className } = defineProps<{ class?: HTMLAttributes['class'] }>();
const slots = defineSlots<{
    default?: () => unknown;
    render?: (scope: { props: Record<string, unknown>; children: FunctionalComponent }) => unknown;
}>();
const attrs = useAttrs();

const classes =
    'flex h-8 shrink-0 items-center rounded-md px-2 text-xs font-medium text-sidebar-foreground/70 ring-sidebar-ring outline-hidden transition-[margin,opacity] duration-200 ease-linear group-data-[collapsible=icon]:-mt-8 group-data-[collapsible=icon]:opacity-0 focus-visible:ring-2 [&>svg]:size-4 [&>svg]:shrink-0';

const bound = () => ({
    'data-slot': 'sidebar-group-label',
    'data-sidebar': 'group-label',
    ...attrs,
    class: cn(classes, className),
});
const children = useChildren();
</script>

<template>
    <slot v-if="$slots.render" name="render" :props="bound()" :children="children" />
    <div
        v-else
        data-slot="sidebar-group-label"
        data-sidebar="group-label"
        :class="cn(classes, className)"
        v-bind="$attrs"
    >
        <slot />
    </div>
</template>
