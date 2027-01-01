<script setup lang="ts">
import { isObject, type EntryStates, type RepeatableEntry } from '@halogenhq/core';
import { gridColumns } from '@halogenhq/core/grid';
import { computed } from 'vue';
import RepeatableTable from './repeatable-table.vue';
import type { EntrySchema } from './schema';
import { GridLayout } from '@/components/fields/grid';
import { cn } from '@/lib/cn';

// Each item shows the entry's `children` with its values in `columns` columns: a card of its own, or inside a card
// (`nested`), a row between hairlines, since a card never holds another. The items stack, or lie in a grid of `grid`
// columns, each under a hairline inside a card, and lose their card or hairlines when `contained` is `false`. With
// `table`, the items are the rows of a table whose columns head the children, one cell each. Without an item it shows
// its `placeholder`.
const { component, value, nested } = defineProps<{ component: RepeatableEntry; value: unknown; nested?: boolean }>();
defineSlots<{ schema: (scope: EntrySchema) => unknown }>();

const isEntryStates = (item: unknown): item is EntryStates => isObject(item) && isObject(item.values);

const items = computed(() => (Array.isArray(value) ? value.filter(isEntryStates) : []));
const columns = computed(() => gridColumns(component.columns));
const layout = computed(() => {
    const contained = component.contained !== false;
    // First and last items only mark the outside edges in a single column.
    const grid = Object.values(component.grid ?? {}).some((count) => count > 1);
    const gap = nested && contained && !grid ? 'gap-y-0' : contained ? 'gap-3' : 'gap-6';
    if (!contained) return { gap, frame: undefined };
    if (!nested) return { gap, frame: 'rounded-lg border p-4' };
    return { gap, frame: grid ? 'border-t pt-3' : 'border-b py-3 first:pt-0 last:border-b-0 last:pb-0' };
});
</script>

<template>
    <p v-if="!items.length" class="text-sm text-muted-foreground">{{ component.placeholder ?? '—' }}</p>
    <RepeatableTable v-else-if="component.table?.length" :component="component" :items="items">
        <template #schema="scope"><slot name="schema" v-bind="scope" /></template>
    </RepeatableTable>
    <GridLayout v-else :columns="gridColumns(component.grid ?? {})" :class="layout.gap">
        <div v-for="(item, index) in items" :key="index" :class="cn('min-w-0', layout.frame)">
            <slot name="schema" :components="component.children" :columns="columns" :states="item" :index="index" />
        </div>
    </GridLayout>
</template>
