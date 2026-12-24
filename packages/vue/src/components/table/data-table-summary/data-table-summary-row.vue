<script setup lang="ts">
import type { Column, ColumnSummaries } from '@halogenhq/core';
import { summarizers } from '@halogenhq/core/table';
import { computed, useId } from 'vue';
import { CELL } from '@/components/table/data-table-cells';
import { Skeleton } from '@/components/ui/skeleton';
import { TableCell, TableHead, TableRow } from '@/components/ui/table';
import { cn } from '@/lib/cn';
import { useSummaryTexts, type SummaryCell } from './summaries';
import SummaryValue from './summary-value.vue';

// Headed by what it sums up, from the table's first column to the first that summarizes. The cells before the columns,
// such as the selection's, stay empty: a heading in one would widen it on every row.
const { cells, schemaColumns, values } = defineProps<{
    cells: SummaryCell[];
    schemaColumns: Map<string, Column>;
    // What the row sums up: the page's records, all the records, or a group's.
    heading: string;
    values: ColumnSummaries | undefined;
}>();
const textsOf = useSummaryTexts();
const headingId = useId();
const start = computed(() => cells.findIndex((cell) => schemaColumns.has(cell.id)));
const first = computed(() => cells.findIndex((cell) => summarizers(schemaColumns.get(cell.id)).length > 0));
const summed = computed(() =>
    cells.slice(first.value).map(({ id, props }, index) => {
        const column = schemaColumns.get(id);
        // A table whose first column summarizes heads the row in that column's cell.
        const isHead = first.value === start.value && index === 0;
        return { id, props, column, isHead, texts: column ? textsOf(column, values) : [] };
    }),
);
</script>

<template>
    <TableRow :aria-busy="values ? undefined : true" class="hover:bg-transparent">
        <TableCell v-for="{ id, props } in cells.slice(0, start)" :key="id" v-bind="props" />
        <TableHead v-if="first > start" scope="row" :colspan="first - start" :class="cn(CELL, 'text-muted-foreground')">
            {{ heading }}
        </TableHead>
        <component
            :is="isHead ? TableHead : TableCell"
            v-for="{ id, props, column, isHead, texts } in summed"
            :key="id"
            v-bind="
                isHead
                    ? {
                          scope: 'row',
                          'aria-labelledby': headingId,
                          ...props,
                          class: cn(props.class, 'h-auto py-2'),
                      }
                    : props
            "
        >
            <span v-if="isHead" :id="headingId" class="text-muted-foreground">{{ heading }}</span>
            <div v-for="text in texts" :key="text.key" class="whitespace-nowrap">
                <span class="me-1.5 font-normal text-muted-foreground">{{ text.label }}</span
                ><span class="tabular-nums">
                    <SummaryValue v-if="values" :column="column!" :text="text" />
                    <Skeleton v-else aria-hidden="true" class="inline-block h-4 w-16 align-middle" />
                </span>
            </div>
        </component>
    </TableRow>
</template>
