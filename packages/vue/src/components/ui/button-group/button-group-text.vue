<script setup lang="ts">
import { useAttrs, type FunctionalComponent, type HTMLAttributes } from 'vue';
import { cn } from '@/lib/cn';
import { useChildren } from '@/lib/use-children';

defineOptions({ inheritAttrs: false });

const { class: className } = defineProps<{
    class?: HTMLAttributes['class'];
}>();
const slots = defineSlots<{
    default?: () => unknown;
    render?: (scope: { props: Record<string, unknown>; children: FunctionalComponent }) => unknown;
}>();
const attrs = useAttrs();

const classes =
    "flex items-center gap-2 rounded-lg border bg-muted px-2.5 text-sm font-medium [&_svg]:pointer-events-none [&_svg:not([class*='size-'])]:size-4";
const bound = () => ({ 'data-slot': 'button-group-text', ...attrs, class: cn(classes, className) });
const children = useChildren();
</script>

<template>
    <slot v-if="$slots.render" name="render" :props="bound()" :children="children" />
    <div v-else v-bind="bound()"><slot /></div>
</template>
