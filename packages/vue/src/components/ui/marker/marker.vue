<script lang="ts">
import { cva, type VariantProps } from 'class-variance-authority';

export const markerVariants = cva(
    "group/marker relative flex min-h-4 w-full items-center gap-2 text-start text-sm text-muted-foreground [&_svg:not([class*='size-'])]:size-4 [a]:underline [a]:underline-offset-3 [a]:hover:text-foreground",
    {
        variants: {
            variant: {
                default: '',
                separator:
                    'before:me-1 before:h-px before:min-w-0 before:flex-1 before:bg-border after:ms-1 after:h-px after:min-w-0 after:flex-1 after:bg-border',
                border: 'border-b border-border pb-2',
            },
        },
    },
);

type MarkerVariants = VariantProps<typeof markerVariants>;
</script>

<script setup lang="ts">
import { useAttrs, type FunctionalComponent, type HTMLAttributes } from 'vue';
import { cn } from '@/lib/cn';
import { useChildren } from '@/lib/use-children';

defineOptions({ inheritAttrs: false });

const { variant = 'default', class: className } = defineProps<{
    variant?: MarkerVariants['variant'];
    class?: HTMLAttributes['class'];
}>();
const slots = defineSlots<{
    default?: () => unknown;
    render?: (scope: { props: Record<string, unknown>; children: FunctionalComponent }) => unknown;
}>();
const attrs = useAttrs();

const bound = () => ({
    'data-slot': 'marker',
    'data-variant': variant,
    ...attrs,
    class: cn(markerVariants({ variant }), className),
});
const children = useChildren();
</script>

<template>
    <slot v-if="$slots.render" name="render" :props="bound()" :children="children" />
    <div v-else v-bind="bound()"><slot /></div>
</template>
