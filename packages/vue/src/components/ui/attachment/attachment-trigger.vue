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

const classes = 'absolute inset-0 z-10 outline-none';
const bound = () => ({
    'data-slot': 'attachment-trigger',
    type: slots.render ? undefined : ('button' as const),
    ...attrs,
    class: cn(classes, className),
});
const children = useChildren();
</script>

<template>
    <slot v-if="$slots.render" name="render" :props="bound()" :children="children" />
    <button v-else v-bind="bound()"><slot /></button>
</template>
