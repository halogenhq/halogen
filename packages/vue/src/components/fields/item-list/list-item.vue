<script setup lang="ts">
import { SortableItem } from '@/components/fields/sortable';
import { useChildren } from '@/lib/use-children';

defineOptions({ inheritAttrs: false });

// A `SortableItem` in a list that reorders, or a plain element, which the `render` slot draws as another.
defineProps<{ value: string; sortable: boolean }>();
defineSlots<{
    default?: () => unknown;
    render?: (scope: { props: Record<string, unknown>; children: unknown }) => unknown;
}>();
const children = useChildren();
</script>

<template>
    <SortableItem v-if="sortable" v-bind="$attrs" :value="value" data-item="">
        <template v-if="$slots.render" #render="scope"><slot name="render" v-bind="scope" /></template>
        <slot />
    </SortableItem>
    <slot v-else-if="$slots.render" name="render" :props="{ ...$attrs, 'data-item': '' }" :children="children" />
    <div v-else v-bind="$attrs" data-item=""><slot /></div>
</template>
