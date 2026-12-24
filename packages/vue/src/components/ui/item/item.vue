<script lang="ts">
import { cva, type VariantProps } from 'class-variance-authority';

export const itemVariants = cva(
    'group/item flex w-full flex-wrap items-center rounded-lg border text-sm transition-colors duration-100 outline-none focus-visible:border-ring focus-visible:ring-[3px] focus-visible:ring-ring/50 [a]:transition-colors [a]:hover:bg-muted',
    {
        variants: {
            variant: {
                default: 'border-transparent',
                outline: 'border-border',
                muted: 'border-transparent bg-muted/50',
            },
            size: {
                default: 'gap-2.5 px-3 py-2.5',
                sm: 'gap-2.5 px-3 py-2.5',
                xs: 'gap-2 px-2.5 py-2 in-data-[slot=dropdown-menu-content]:p-0 in-data-[slot=menu-content]:p-0',
            },
        },
        defaultVariants: {
            variant: 'default',
            size: 'default',
        },
    },
);

type ItemVariants = VariantProps<typeof itemVariants>;
</script>

<script setup lang="ts">
import { useAttrs, type FunctionalComponent, type HTMLAttributes } from 'vue';
import { cn } from '@/lib/cn';
import { useChildren } from '@/lib/use-children';

defineOptions({ inheritAttrs: false });

const {
    variant = 'default',
    size = 'default',
    class: className,
} = defineProps<{
    variant?: ItemVariants['variant'];
    size?: ItemVariants['size'];
    class?: HTMLAttributes['class'];
}>();
const slots = defineSlots<{
    default?: () => unknown;
    render?: (scope: { props: Record<string, unknown>; children: FunctionalComponent }) => unknown;
}>();
const attrs = useAttrs();

const bound = () => ({
    'data-slot': 'item',
    'data-variant': variant,
    'data-size': size,
    ...attrs,
    class: cn(itemVariants({ variant, size }), className),
});
const children = useChildren();
</script>

<template>
    <slot v-if="$slots.render" name="render" :props="bound()" :children="children" />
    <div v-else v-bind="bound()"><slot /></div>
</template>
