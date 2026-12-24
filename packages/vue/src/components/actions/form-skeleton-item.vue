<script setup lang="ts">
import {
    isBuiltin,
    isContent,
    isCustomEntry,
    isCustomLayout,
    isEntry,
    isLayout,
    type ColumnSpan,
    type Component,
    type Operation,
} from '@halogenhq/core';
import { gridColumns, type PerSize } from '@halogenhq/core/grid';
import { computed } from 'vue';
import { ENTRY_LABEL } from '@/components/entries/entry-label';
import { FieldDescription } from '@/components/ui/field';
import { Skeleton } from '@/components/ui/skeleton';
import { cn } from '@/lib/cn';
import FormSkeletonControl from './form-skeleton-control.vue';

const { component, operation, columns } = defineProps<{
    component: Component;
    operation: Operation;
    columns: PerSize<number>;
}>();
defineSlots<{
    // A layout's own components.
    fields: (layout: { components: Component[]; columns: PerSize<number>; fallback: ColumnSpan }) => unknown;
}>();

const layout = computed(() => {
    if (!isBuiltin(component) || !isLayout(component)) return undefined;
    // The first tab, or the first step, is the one that opens.
    const pages = component.component === 'Tabs' || component.component === 'Wizard';
    const own = 'columns' in component ? component.columns : undefined;
    return {
        isHeaded: pages || component.component === 'Section',
        components: pages ? component.children.slice(0, 1) : component.children,
        columns: own ? gridColumns(own) : columns,
        fallback: (own ? 1 : 'full') as ColumnSpan,
    };
});
const field = computed(() => component as { label: string; hiddenLabel?: boolean; helperText?: string });
const isOwnEntry = computed(() => isCustomEntry(component) || (isBuiltin(component) && isEntry(component)));
// A read-only form shows each field's value as an entry does, without its helper text.
const isValue = computed(() => operation === 'view' || isOwnEntry.value);
</script>

<template>
    <slot
        v-if="isCustomLayout(component)"
        name="fields"
        :components="component.children"
        :columns="gridColumns({})"
        fallback="full"
    />
    <div v-else-if="layout" class="flex flex-col gap-6">
        <Skeleton v-if="layout.isHeaded" class="h-5 w-1/3" />
        <slot name="fields" :components="layout.components" :columns="layout.columns" :fallback="layout.fallback" />
    </div>
    <Skeleton v-else-if="isBuiltin(component) && isContent(component)" class="h-5 w-3/4" />
    <div
        v-else-if="!isValue && (component.component === 'Checkbox' || component.component === 'Toggle')"
        class="flex min-h-5 items-center gap-2 text-sm font-medium"
    >
        <Skeleton class="size-4" />{{ field.label }}
    </div>
    <div v-else :class="cn('flex flex-col', isValue ? 'gap-1' : 'gap-2')">
        <span v-if="!field.hiddenLabel" :class="isValue ? ENTRY_LABEL : 'min-h-5 text-sm leading-snug font-medium'">{{
            field.label
        }}</span>
        <Skeleton v-if="isValue" class="h-5 w-3/4" />
        <FormSkeletonControl v-else :component="component" />
        <FieldDescription v-if="field.helperText && (isOwnEntry || !isValue)">{{ field.helperText }}</FieldDescription>
    </div>
</template>
